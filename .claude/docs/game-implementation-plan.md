# Plano de implementação do novo jogo (Bevy + Lightyear)

Atualizado em: 2026-12-25
Escopo: engenharia do novo jogo em Bevy, servidor de jogo em tempo real e
pipeline de assets. A produção de arte com GPU (TRELLIS.2, ComfyUI, render e
geração em lote) fica para uma etapa separada, feita pelo Fernando no PC dele.

## Resposta curta: um backend só

**Não existirá um segundo backend nem um segundo banco para o cliente.** O
Toph continua com um único backend Rust no workspace `backend/` e um único
SurrealDB (namespace `toph`, database `toph`), acessado pelo crate
`toph-persistence`.

O que muda é o **servidor de jogo em tempo real** (`services/game`). Hoje ele é
um servidor Axum com WebSocket JSON a 20 Hz. No novo jogo ele passa a ser um
servidor Bevy headless + Lightyear, mas continua dentro do mesmo workspace,
usando o mesmo banco, a mesma chave de ticket, os mesmos personagens e a mesma
progressão. Contas, personagens, tickets, reinos, balanceamento, notícias,
administração e download continuam no portal e na API atuais.

```mermaid
flowchart LR
  U[Usuário] --> P[Portal Leptos]
  U --> C[Cliente do jogo<br/>Bevy WASM ou nativo]
  P --> A[API Axum<br/>contas, personagens, tickets, reinos, admin]
  A --> D[(SurrealDB único)]
  C -- ticket de uso único --> A
  C -- Lightyear/WebTransport<br/>ou WebSocket fallback --> G[Servidor de jogo<br/>Bevy headless + Lightyear]
  G --> S[Simulação compartilhada<br/>movimento, colisão, combate]
  G --> D
```

- **Backend** é a plataforma inteira: API, servidor de jogo, portal e banco.
- **Servidor de jogo** é o processo de tempo real. Podem existir várias
  instâncias por região/mundo para escala; todas continuam usando o mesmo
  SurrealDB e o mesmo `server_id`/ticket. Várias instâncias não são vários
  backends.
- **Gateway** só entra depois, se muitas regiões precisarem de roteamento. Ele
  não tem banco próprio nem duplica autenticação; para menor latência, o
  cliente fala direto com o servidor da região indicada pelo ticket.
- **Login e telas de conta** continuam no portal. O jogo em Bevy cuida do HUD,
  menus, configurações, inventário, mapa e chat.

## O que fica igual e o que muda

| Componente | Hoje | No novo jogo |
|---|---|---|
| `services/api` | HTTP Axum; contas, sessões, personagens, tickets, reinos, balanceamento, notícias, admin | Fica; no máximo ajusta o ticket/descoberta de servidor para o novo protocolo |
| `services/game` | Axum + WebSocket JSON em `/ws`, tick padrão de 20 Hz | Bevy headless + Lightyear, mínimo 60 Hz, binário; já autenticava ticket HS256 de uso único e consome `ticket_use` |
| `crates/simulation` | Movimento/colisão de Solmar e combate usando Bevy ECS, com `layout.txt`/`world.txt` antigos | Mesma base de simulação, agora compartilhada entre servidor e predição do cliente, com o novo formato de mundo |
| `crates/persistence` | Repositórios e schema SurrealDB: contas, personagens, posições, snapshots, progresso | Mesmo banco e mesmas tabelas; novas tabelas/campos só quando o jogo novo precisar (inventário, equipamento, etc.) |
| `crates/protocol` | Contratos JSON HTTP e WebSocket | DTOs HTTP continuam; mensagens de tempo real passam para binário (`postcard`) versionado |
| `services/download` | Releases no R2 com Range e token curto | Fica; também entrega os pacotes de assets do jogo quando estiverem no R2/CDN |
| `apps/portal` | Portal Leptos + API | Fica; a página do jogo só aponta para o ticket e o endpoint novo |
| `apps/game/client` | Bevy 0.20.1 com a fatia antiga de Solmar | Cliente novo modular em Bevy, sem os assets antigos do jogo |
| `apps/portal/public` | Branding, classes, HUD, landing, ícones e imagens do site | Fica; não é apagado junto com o jogo |

### O que não fazer

- Não criar um segundo SurrealDB, um segundo cadastro de contas ou uma cópia de
  personagens/economia.
- Não duplicar autenticação: o servidor de jogo só aceita ticket HS256 emitido
  pela API, de uso único, consumido em `ticket_use`.
- Não deixar o cliente como autoridade de posição, dano ou recompensa.
- Não manter WebSocket JSON a 20 Hz como caminho principal.

## Decisões já tomadas

- **Cliente:** Bevy 0.20.1 em Rust, compilado para WASM/WebGL2 (WebGPU opcional
  depois) e com alvo nativo futuro.
- **Rede:** Lightyear 0.31 nos dois lados, cliente e servidor de jogo. É
  MIT/Apache, compatível com Bevy 0.20 e com WASM via WebTransport.
- **Frequência:** tick fixo de 60 Hz como piso, com envio de entradas e
  snapshots nessa taxa. Acima de 60 Hz (por exemplo 120 Hz) só depois de medir
  ganho real, perda de pacote, jitter e custo de CPU.
- **Transporte:** WebTransport (QUIC/UDP, com datagramas não confiáveis) no
  navegador; WebSocket como fallback; UDP no nativo. Steam Transport fica como
  opção futura se houver distribuição na Steam.
- **Física:** Avian 0.8 (MIT/Apache, compatível com Bevy 0.20) no cliente para
  colisão e predição local; o servidor continua autoritativo.
- **APIs e plugins:** só entra crate com versão compatível com Bevy 0.20 e
  licença permissiva. Exemplos verificados: `bevy_hanabi` 0.20 (partículas via
  compute shader, só WebGPU na web), `bevy_kira_audio` 0.27 (áudio) e
  `bevy_audio` nativo. No fallback WebGL2, VFX usam materiais e flipbooks
  próprios.
- **Mundo:** refeito do zero. As 15 cidades, o atlas de 69 MB, os shaders Godot
  e a UI antiga não são portados. Os assets antigos do jogo (GLBs, `.blend`,
  atlas e mapas) serão removidos junto com a nova estrutura de mundo e os
  ajustes de backend/CI. `propostas/` não é tocado.
- **Visual:** 3D estilizado com shaders WESL/WGSL, texturas pintadas, cel
  shading, iluminação assada, LOD, GPU instancing, streaming por proximidade e
  resolução adaptativa. A direção visual é inspirada em Ni no Kuni: Cross
  Worlds com o detalhismo de armaduras e criaturas de Riders of Icarus.
- **Interface:** HUD, menus, inventário, mapa e configurações em Bevy UI
  (`bevy_ui`). Login, cadastro e administração continuam no portal.

## Arquitetura do cliente novo

Workspace modular em `apps/game/client`, sem concentrar tudo em um único crate:

- `game-core`: componentes, regras puras e simulação compartilhável com o
  servidor.
- `game-net`: cliente Lightyear, predição, reconciliação, interpolação e
  telemetria de rede.
- `game-world`: dados de região, chunks, colisão, câmera e clima.
- `game-render`: materiais, shaders WESL/WGSL, LOD, particulados e pós.
- `game-character`: personagem, rig, animação, equipamentos visíveis e
  criaturas.
- `game-ui`: HUD, menus, configurações, inventário e mapa em Bevy UI.
- `game-audio`: música, ambiente, efeitos e volumes.
- `game-assets`: catálogo, manifestos, pré-carregamento por região e validação.

O cliente carrega o ticket e o personagem vindos do portal/API, conecta no
servidor de jogo, recebe o mundo por pacotes de assets e mantém apenas o que
está perto do jogador.

## Arquitetura do servidor de jogo

- Um binário Bevy headless + Lightyear em `backend/services/game`, com tick
  fixo de 60 Hz (configurável) e estado autoritativo.
- Autenticação: ticket HS256 de uso único, mesma chave e `ticket_use` no
  SurrealDB; valida posse do personagem, reino, manutenção e carrega posição e
  progresso.
- Simulação compartilhada: movimento, colisão, combate PvE, coleta, poções,
  XP e nível saem de `crates/simulation` para a mesma base que o cliente
  prediz. O servidor corrige divergências e aplica dano/recompensa.
- Persistência: worker assíncrono grava progresso, posição e snapshots no mesmo
  SurrealDB, em lote, fora do tick crítico. Nenhuma escrita de banco por tick
  por jogador.
- Interesse e visibilidade: grade espacial por região; cada sessão recebe só
  entidades próximas, com interesse atualizado fora do tick crítico.
- Várias instâncias de região podem rodar em paralelo, cada uma com
  `GAME_SERVER_ID`, `WORLD_ID` e endpoint próprios. O ticket emitido pela API
  indica o servidor/região correto.

### Netcode de baixa latência

| Ponto | Decisão |
|---|---|
| Tick | 60 Hz (16,67 ms) no cliente e no servidor; 120 Hz só com medição |
| Entrada | buffer por tick, enviada todo tick com redundância dos últimos frames contra perda de pacote |
| Jogador local | predição no cliente; reconciliação e rollback quando o servidor corrige |
| Outros jogadores | interpolação dos snapshots do servidor |
| Serialização | binária com `postcard` e quantização; sem JSON no tempo real |
| Canais | confiáveis para eventos raros; não confiáveis para posição/entrada |
| Segurança | servidor autoritativo, ticket de uso único, rate limit e validação de alcance/cooldown |
| Métricas | RTT, jitter, perda, correções por segundo, tick time do servidor, FPS e memória |

60 Hz reduz latência de entrada e trancos; **não** torna o ping menor sozinho.
Distância física, rota até o servidor e qualidade da rede continuam contando.

### Infraestrutura de transporte

O servidor atual `toph.fer.tec.br` fica atrás do Cloudflare Tunnel
(`cloudflared-toph`). O túnel não suporta WebTransport (relatos de 2024 a 2026
confirmam que conexões WebTransport não passam por ele).

- **Caminho principal desejado:** WebTransport em um endpoint com porta UDP/HTTP3
  pública direta, ou um VPS/relay stateless na frente do CT.
- **Enquanto isso:** o fallback WebSocket continua funcionando pelo túnel atual,
  mantendo 60 Hz de simulação, porém sem o ganho de latência do QUIC/UDP.
- **Decisão pendente:** expor UDP direto no servidor/roteador ou usar VPS/relay.
  O Sérgio pode verificar a viabilidade de rede.

## Assets e animação

O pipeline entra desde o início, mas os assets de teste e a arte de produção são
coisas separadas:

1. **Fonte:** Blender exporta GLB com malha, rig, animações nomeadas, materiais
   PBR e LODs. Texturas em KTX2; áudio em OGG Vorbis (música/ambiente) e WAV
   (efeitos); shaders em WESL/WGSL.
2. **Processamento:** `glTF Transform`/`meshoptimizer` para geometria; Bevy
   `asset_processor` com `compressed_image_saver_universal` (UASTC/Basis) para
   web e BCn/ASTC para nativo/celular; mipmaps automáticos.
3. **Validação:** orçamento de triângulos, tamanho de textura, materiais, clipes
   de animação, colisores e LOD verificados em ferramenta/CI; arquivo fora do
   padrão não entra no pacote.
4. **Entrega:** pacote núcleo pequeno (UI, personagem inicial, primeira região)
   e pacotes de região versionados em HTTP/HTTPS com cache e, depois, R2/CDN. O
   cliente baixa por proximidade; Bevy não tem streaming automático de mundo,
   então o loader por chunks é nosso.
5. **Animação:** Bevy 0.20 já tem `AnimationGraph` com blend, blend aditivo,
   máscaras de ossos, crossfade (`AnimationTransitions`) e eventos de animação
   (dano, som e efeito no frame certo). Em cima disso entra a máquina de estados
   do personagem (parado, andar, correr, combo, habilidade, dano, morte,
   coletar, beber), root motion, IK de pés/olhar e LOD de animação.
6. **Fontes gratuitas de teste:** CC0/Mesh2Motion (humanos e criaturas),
   Mixamo para humanoides (gratuito para uso comercial dentro do jogo final,
   sem redistribuir arquivos brutos nem usar para treinar IA) e animações
   próprias no Blender. Todo asset de terceiro tem licença registrada.

### Parte da GPU fica para depois, no PC do Fernando

Este plano **não depende** de GPU para começar. Geração de modelos com
TRELLIS.2, ComfyUI, Hunyuan3D, concept art e render em lote ficam para a etapa
do Fernando no PC dele.

- TRELLIS.2 é MIT, mas pede GPU NVIDIA com pelo menos 24 GB de VRAM; o pipeline
  padrão de exportação usa `nvdiffrast`, que tem cláusula não comercial, então
  a licença precisa ser conferida antes de publicar.
- Enquanto a arte de produção não chega, a engenharia usa assets livres de
  teste (CC0/Mixamo/Mesh2Motion) e geometria de teste passando pelo pipeline
  real. Eles são temporários e não são a meta visual.
- A meta visual só é aceita depois da etapa de arte (modelagem, textura, rig,
  animação e shaders aplicados). Trocar asset de teste por asset final não pode
  exigir reescrever código.

## Objetivo do primeiro marco: nível alto, sem scaffold

O primeiro marco é uma fatia vertical com padrão de produção no escopo, não uma
demonstração com caixas e botões falsos. Ela não inclui as 15 cidades nem todo
o conteúdo do MMORPG.

Critérios de aceite do marco:

- **Mundo:** uma região piloto nova com dados próprios, colisão, câmera orbital
  e em primeira pessoa, iluminação, água/vegetação quando houver asset e
  carregamento por chunks.
- **Personagem:** uma classe heroína completa com rig e conjunto de animações
  (parado, andar, correr, ataque, habilidade, dano, morte, coletar, beber),
  equipamento visível e animações conectadas a eventos de dano/som/efeito.
- **Loop de jogo:** combate PvE com criaturas, coleta, drops, poções, XP, nível,
  inventário, equipamento e persistência no mesmo SurrealDB.
- **Interface em Bevy UI:** HUD com vida/mana/XP/cristais/poções, barra de
  ações, inventário, ficha do personagem, mapa, configurações de áudio, controles
  e qualidade, além de controles de toque no celular.
- **Multiplayer real:** dois clientes em navegadores (ou nativo + navegador) se
  veem, movem a 60 Hz com predição/reconciliação, servidor autoritativo, teste
  com latência e perda de pacote simuladas e fallback WebSocket funcionando.
- **Áudio:** música ambiente, efeitos de combate/coleta e volumes nas
  configurações.
- **Qualidade:** builds WASM e nativa verdes, testes de protocolo/simulação,
  teste de integração headless com dois clientes, teste real no navegador em
  desktop e celular, screenshots e medições de FPS/memória/tamanho do pacote.
- **Legado:** assets antigos do jogo removidos, referências a
  `layout.txt`/`world.txt` antigos, Dockerfile e validação LFS do deploy
  atualizados; assets do site preservados.

## Fases

### Fase 0: fundação e limpeza do legado

- Remover o cliente/ativos antigos do jogo e migrar os dados de mundo para o
  novo formato em `backend`/`apps/game`.
- Atualizar `crates/simulation`, `services/game/Dockerfile`, `.gitea/workflows/deploy.yml`
  (a validação que exige `Cleric.glb` sai) e a documentação de arquitetura e
  protocolo.
- Travar versões (Bevy 0.20.1, Lightyear 0.31, Avian 0.8) e ajustar CI para
  testar o servidor headless e o cliente WASM/nativo.
- Definir o caminho de hospedagem do WebTransport (UDP direto ou relay).

Aceite: `main` continua verde; nenhum arquivo antigo do jogo é referenciado por
código, Docker ou CI; o site e o backend continuam funcionando.

### Fase 1: rede autoritativa a 60 Hz ponta a ponta

- Transformar `backend/services/game` em Bevy headless + Lightyear, mantendo
  ticket HS256, `ticket_use`, reino e SurrealDB.
- Criar o workspace do cliente e o `game-net` com Lightyear: entrar no mundo,
  movimentar, ver outros jogadores, reconectar e medir.
- Implementar predição/rollback/reconciliação, interpolação, entradas
  redundantes e canais confiáveis/não confiáveis.
- Testes de integração com dois clientes headless, latência/perda simuladas e
  rejeição de ticket reutilizado; teste manual no navegador e no celular.

Aceite: dois clientes se movem a 60 Hz com correção suave; servidor é a
autoridade; progresso e posição persistem no mesmo banco; fallback WebSocket
funciona e WebTransport funciona onde houver endpoint público.

### Fase 2: fatia vertical jogável

- Região piloto com colisão e câmera; controles teclado/mouse, toque e gamepad.
- Máquina de animação, personagem com equipamento visível, criaturas e NPCs
  com assets de teste pelo pipeline real.
- Combate PvE, coleta, poções, drops, XP/nível, inventário e equipamento usando
  a base compartilhada e persistindo no SurrealDB.
- HUD, menus, configurações, mapa e áudio em Bevy UI/áudio; fluxo
  portal → ticket → jogo → volta ao portal sem recarregar o WASM.
- Testes automatizados, screenshots desktop/celular e teste com dois jogadores.

Aceite: todos os critérios do primeiro marco acima, com CI verde e evidências
anexadas.

### Fase 3: pipeline de assets, streaming e desempenho

- Ferramenta de validação de assets e convenção Blender → GLB/KTX2/OGG.
- Manifesto e pacotes núcleo/região, carregamento por proximidade, cache,
  LOD, instancing, animation LOD e resolução adaptativa.
- Shaders WESL/WGSL para cel shading, água, vegetação e efeitos; fallback
  WebGL2 e build WebGPU opcional.
- Integração dos assets de produção gerados no PC do Fernando, sem mudança de
  código; medições reais em navegador e celular.

Metas a validar (não garantidas antes de medir): pacote núcleo ≤ 50 MB,
30 FPS em celular de entrada, 60 FPS em PC intermediário, sem travamentos em
sessão longa.

### Fase 4: conteúdo e escala

- Novas regiões, classes, criaturas e montarias pelo mesmo pipeline.
- Múltiplas instâncias do servidor de jogo, gateway stateless se necessário,
  observabilidade, limites de taxa e proteção contra abuso.
- Conteúdo de produto posterior: PvP, guildas, territórios, loja, trocas,
  crafting, missões e montarias. Nada disso bloqueia o primeiro marco.

## O que fica fora deste plano

- Geração de assets por GPU e produção de arte final no PC do Fernando
  (TRELLIS.2, ComfyUI, Hunyuan3D, concept art, música/voz/efeitos finais).
- Recriar as 15 cidades antigas, o atlas de 69 MB, os shaders Godot e a UI
  Godot.
- PvP, guildas, guerras, territórios, loja, trocas, crafting, montarias e
  missões no primeiro marco.
- App nativo Windows/Linux/Steam, Android/iOS e launcher próprio, que ficam
  para depois do cliente web estar sólido.

## Riscos e pontos de atenção

| Risco | Mitigação |
|---|---|
| WebTransport não passa pelo Cloudflare Tunnel atual | Fallback WebSocket mantém o 60 Hz; decidir cedo UDP direto ou VPS/relay |
| Arte final depende da GPU/PC do Fernando | Engenharia usa assets de teste pelo pipeline real; troca de asset não mexe no código |
| Licenças de asset/IA (TRELLIS.2, Mixamo, Mesh2Motion) | Registrar origem e licença de cada asset; conferir `nvdiffrast` antes de publicar |
| Quebras de API do Bevy/plugins | Travar Bevy 0.20.1 e versões compatíveis; atualizar de forma planejada |
| Pacote inicial > 50 MB (Bevy + áudio + texturas) | Medir cedo; features mínimas, `wasm-opt`, KTX2, pacotes por região |
| SurrealDB sobrecarregado por writes do jogo | Worker de persistência em lote fora do tick; testar carga antes de escalar |
| Latência/jitter em celular e redes ruins | Simulação de perda/latência, predição/rollback, interpolação e medição real |
| WebGL2 sem compute shader para partículas | VFX por shaders e flipbooks no WebGL2; Hanabi só no build WebGPU |

## Validação e evidências

- **Backend:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked` e testes novos do servidor Lightyear.
- **Portal:** checks atuais sem regressão.
- **Cliente:** fmt, clippy wasm/nativo, testes, build web com Trunk e checagem
  de tamanho do pacote.
- **Integração:** dois clientes headless + SurrealDB em memória para protocolo,
  predição, ticket de uso único e persistência; Playwright para o fluxo real no
  navegador em desktop e celular, com screenshots.
- **Pipeline:** reproduzir localmente os passos de `.github/workflows/ci.yml` e
  `.gitea/workflows/deploy.yml` antes de cada PR; deploy manual nunca.
