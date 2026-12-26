# Plano de implementação do novo jogo Toph (Bevy + Lightyear)

Atualizado em: 2026-12-25
Escopo: engenharia do jogo em Bevy, servidor de jogo em tempo real e pipeline
de assets. A produção de arte com GPU (TRELLIS.2, ComfyUI, render em lote e
assets finais) fica para uma etapa separada, feita pelo Fernando no PC dele.

## Objetivo

Refazer o Toph como um MMORPG 3D estilizado, jogável no navegador em desktop e
celular e depois nativo, com multiplayer autoritativo a 60 Hz, mantendo um
único backend e um único SurrealDB. O jogador entra com a conta do portal,
escolhe o personagem, cai na região, explora, luta PvE, coleta, ganha XP,
itens e poções, equipa e vê outros jogadores em tempo real, com tudo validado
pelo servidor e persistido no mesmo banco.

**Nenhum scaffold ou protótipo.** O que entra é código de produção: sem telas
falsas, botões mortos, cubos de teste como personagem ou modo demo. Cada
sistema precisa estar ligado ao servidor, ao banco e à interface final, com
testes, build e pipeline verdes. Assets livres de teste (CC0 e equivalentes)
podem existir como stand-in temporário desde que passem pelo pipeline real,
com licença registrada, e sejam substituídos pelos assets finais sem
reescrever código.

## Stack consolidada de longo prazo

Versões travadas no `Cargo.lock` de cada workspace. Todas as licenças são
permissivas (MIT e/ou Apache-2.0), sem dependência de runtime paga.

| Camada | Tecnologia | Versão travada | Papel |
|---|---|---|---|
| Linguagem | Rust | 1.100.1, edition 2024 | cliente, backend e portal na mesma linguagem |
| Motor do jogo | Bevy | 0.20.1 | render, ECS, UI, animação, áudio, input e assets |
| Rede em tempo real | Lightyear + `postcard` | 0.31.0 + 1.1 | servidor autoritativo, predição, reconciliação, interpolação, replicação e mensagens |
| Física e colisão | Avian | 0.8.0 | colisão e personagem no cliente e no servidor, integrada ao Lightyear |
| UI do jogo | Bevy UI | 0.20.1 | HUD, menus, inventário, mapa, configurações e toque |
| Animação | Bevy `AnimationGraph` | 0.20.1 | blend, máscaras, crossfade e eventos de animação |
| Áudio | `bevy_kira_audio` + Kira | 0.27.1 + 0.12 | música, camadas, efeitos e volumes |
| Input | Bevy input + `leafwing-input-manager` | 0.20.1 + 0.22 | teclado, mouse, toque, gamepad e remapeamento |
| Portal | Leptos SSR + Axum | 0.8 + 0.8 | login, cadastro, conta, personagens, admin e download |
| API | Axum + Tokio + SurrealDB | 0.8.9 + 1.54 + 4.1.1 | contas, tickets, reinos, balanceamento, notícias e administração |
| Servidor de jogo | Bevy headless + Lightyear | 0.20.1 + 0.31.0 | tick fixo de 60 Hz, estado autoritativo, mesmo SurrealDB |
| Assets | Blender LTS → glTF 2.0/GLB, KTX2/Basis, OGG Vorbis, WAV | pipeline padrão | glTF-Transform, meshoptimizer e `asset_processor` do Bevy |
| Testes | Rust + Playwright/Chromium + GitHub Actions + Gitea Actions | atuais | protocolo, dois clientes headless, navegador real desktop/celular |

### Por que essa stack é consolidada

- **Bevy 0.20.1** (outubro de 2026): 6 anos de projeto, fundação 501(c)(3)
  desde 2024, cerca de 50,8 mil estrelas no GitHub, 10,3 milhões de downloads
  no crates.io (2,79 milhões recentes), 438 contribuidores com conta GitHub e
  227 contribuidores/817 PRs só na release 0.20. Jogos comerciais lançados
  usam Bevy (Tiny Glade, Molecoole, Tunnet, entre outros).
- **Lightyear 0.31.0** (outubro de 2026): biblioteca de rede de referência do
  ecossistema Bevy, 59 releases desde 2023, 236 mil downloads no crates.io
  (106 mil recentes), tabela oficial de compatibilidade (0.31 para Bevy 0.20).
  É menor que a Bevy, então fica isolada atrás dos crates `game-net` e de
  protocolo; o resto do jogo não depende da API dela diretamente.
- **Avian 0.8.0**: física ECS do ecossistema Bevy, 670 mil downloads, com
  integração oficial no Lightyear.
- **Rust, Axum, Leptos, Tokio, SurrealDB, Blender/glTF, Playwright e Docker**
  são stack madura e já usada no restante do Toph.

### Política de versões

- Bevy, Lightyear e Avian são **0.x em número de versão, não experimentais**.
  O único efeito prático é que cada versão menor pode mudar APIs.
- A Bevy segue trem de releases a cada 3 a 4 meses, com guia de migração; a
  Lightyear acompanha a versão da Bevy; a Avian acompanha a Bevy.
- Versões exatas ficam travadas (`Cargo.lock`). Atualização é uma task
  planejada, com migração guiada, testes, build e QA; nunca "latest" solto.
- Biblioteca nova só entra se resolver problema real, tiver licença
  permissiva, suporte a Bevy 0.20 e uso comprovado. Registrar aqui antes.
- **Pin de compatibilidade web:** o cliente fixa `wasm-bindgen = 0.2.130` e
  `js-sys`/`web-sys = 0.3.107`. O `governor 0.10.4`, dependência do
  `lightyear_transport`, não compila com `wasm-bindgen 0.2.131` (ambiguidade
  em `Nanos::into()` por causa do `SafeInteger`). Remover o pin quando
  governor/Lightyear corrigirem isso.

### MCPs e ferramentas de apoio

MCP é uma integração do agente com uma ferramenta externa; não entra no
runtime do jogo.

- **GitHub MCP**: issues, PRs, revisão, checks e conteúdo do repositório.
- **Terminal + Cargo**: build, clippy, testes, Trunk e validações locais.
- **Playwright + Chromium**: testes reais no navegador em desktop e celular,
  screenshots e fluxo portal → jogo.
- **Etapa de arte no PC do Fernando (fora deste servidor)**: Blender MCP,
  ComfyUI MCP e TRELLIS.2 local para modelagem, concept e geração 3D. O
  servidor atual não tem GPU nem Blender.
- **Infraestrutura**: Cloudflare para DNS/túnel atual do portal. O túnel não
  suporta WebTransport; WebSocket é o transporte validado agora.

## Backend único

**Não existe segundo backend nem segundo banco.** O Toph tem um único backend
Rust no workspace `backend/` e um único SurrealDB (namespace `toph`, database
`toph`), acessado por `toph-persistence`.

O que muda é só o **servidor de jogo em tempo real** (`services/game`): deixa
de ser Axum + WebSocket JSON a 20 Hz e passa a ser Bevy headless + Lightyear a
60 Hz, dentro do mesmo workspace, usando o mesmo banco, a mesma chave de
ticket, as mesmas contas, personagens, progressão e reinos. Várias instâncias
de região continuam sendo o mesmo backend.

```mermaid
flowchart LR
  U[Usuário] --> P[Portal Leptos]
  U --> C[Cliente do jogo<br/>Bevy WASM ou nativo]
  P --> A[API Axum<br/>contas, personagens, tickets, reinos, admin]
  A --> D[(SurrealDB único)]
  C -- ticket de uso único --> A
  C -- Lightyear/WebSocket<br/>WebTransport depois --> G[Servidor de jogo<br/>Bevy headless + Lightyear 60 Hz]
  G --> S[Simulação compartilhada<br/>toph-simulation]
  G --> D
```

| Componente | Hoje | No novo jogo |
|---|---|---|
| `services/api` | HTTP Axum; contas, sessões, personagens, tickets, reinos, balanceamento, notícias, admin | fica; ajusta apenas o necessário para endpoint/descoberta do novo transporte |
| `services/game` | Axum + WebSocket JSON em `/ws`, 20 Hz | Bevy headless + Lightyear, mínimo 60 Hz, binário; mesmo ticket HS256 de uso único e `ticket_use` |
| `shared/simulation` | Movimento/colisão 2D de Solmar com `layout.txt`/`world.txt` antigos | base compartilhada entre servidor e cliente, com novo formato de mundo, colisão, movimento e regras determinísticas |
| `crates/persistence` | contas, personagens, posições, snapshots, progresso | mesmo banco e tabelas; novas tabelas/campos só quando o jogo exigir |
| `services/download` | releases no R2 com Range e token curto | fica; também entrega pacotes de assets do jogo no R2/CDN depois |
| `apps/portal` | portal Leptos + API | fica; página do jogo só entrega ticket, endpoint e canvas |
| `apps/game/client` | cliente Bevy antigo com Solmar e HUD HTML | workspace modular novo, sem assets antigos, com HUD e menus em Bevy UI |
| `apps/portal/public` | branding, classes, HUD, landing, ícones do site | fica; não é apagado junto com o jogo |

Regras que não mudam:

- Não criar segundo SurrealDB, segundo cadastro ou cópia de personagens.
- Não duplicar autenticação: o servidor de jogo só aceita ticket HS256 emitido
  pela API, de uso único, consumido em `ticket_use`.
- O cliente nunca é autoridade de posição, dano ou recompensa.
- Nada de WebSocket JSON a 20 Hz como caminho principal.

## Arquitetura

### Simulação compartilhada (`shared/simulation`)

- `WorldMap` carrega os dados da região (novo formato em JSON versionado) e
  resolve colisão: raio do mundo, praça, obstáculos, água e props sólidos.
- `apply_player_input` move o jogador com velocidade constante, sprint e
  direção em 8 eixos quantizada, função determinística usada na predição do
  cliente e na autoridade do servidor.
- Regras de combate PvE, coleta e progressão ficam em módulos testáveis,
  reutilizados pelo servidor e pelos testes headless.
- Sem `rayon` nem código não portável: compila para WASM e nativo.

### Servidor de jogo (`backend/services/game`)

- Binário Bevy headless + Lightyear com `ServerPlugins`, tick fixo de 60 Hz.
- WebSocket em `TOPH_BIND_ADDR` (8081) como transporte inicial; endpoints
  HTTP `/health/live` e `/health/ready` continuam respondendo na mesma porta.
- Autenticação em duas etapas: conexão Lightyear aberta e mensagem
  `AuthRequest { ticket, character_id }`; o servidor valida assinatura HS256,
  servidor/reino, manutenção, posse do personagem, consome o ticket uma única
  vez em `ticket_use`, carrega posição/progresso e cria a entidade replicada.
  Ticket inválido, usado ou personagem inválido recebe `AuthResult::Error` e é
  desconectado.
- Movimento e estado do jogador replicados com Lightyear: entidade do jogador
  controlada pelo cliente, predita localmente e interpolada para os demais.
- Simulação em `FixedUpdate` a 60 Hz; persistência em lote fora do tick
  crítico no mesmo SurrealDB, com a mesma chave `realm:character_id` e o mesmo
  `world_id`.
- Interesse por distância para jogadores e entidades próximas; métricas de
  tick, conexão e persistência no log.

### Cliente do jogo (`apps/game/client`)

Workspace modular, sem concentrar tudo em um crate:

- `game-core`: componentes de protocolo, componentes compartilhados e regras
  puras.
- `game-net`: plugins Lightyear, conexão WebSocket, predição, reconciliação,
  interpolação e telemetria de rede.
- `game-world`: cena da região, chunks, terreno, colisão visual, câmera e
  iluminação.
- `game-render`: materiais, shaders WESL/WGSL, LOD, partículas e pós-processo.
- `game-character`: personagem, rig, máquina de animação, equipamentos
  visíveis, criaturas e eventos de animação.
- `game-ui`: HUD, menus, configurações, inventário, mapa e controles de toque
  em Bevy UI.
- `game-audio`: música, ambiente, efeitos e volumes com Kira.
- `game-assets`: catálogo, manifestos, validação, pacotes e streaming.

O cliente lê `window.__TOPH_BOOT__` (endpoint, ticket, personagem, servidor,
locale e URL de saída), conecta no servidor de jogo, autentica e só então
mostra o mundo. Login e administração continuam no portal.

### Netcode de baixa latência

| Ponto | Decisão |
|---|---|
| Tick | fixo de 60 Hz (16,67 ms) no cliente e no servidor; acima disso só com medição |
| Entrada | buffer por tick, enviada todo tick com redundância contra perda |
| Jogador local | predição no cliente; reconciliação e rollback com correção suave |
| Outros jogadores | interpolação dos snapshots do servidor |
| Serialização | binária com `postcard`; sem JSON no tempo real |
| Canais | confiáveis para eventos raros; não confiáveis para posição/entrada |
| Segurança | servidor autoritativo, ticket de uso único, validação de alcance, cooldown e rate limit |
| Métricas | RTT, jitter, perda, correções por segundo, tick time, FPS e memória |

60 Hz reduz latência de entrada e trancos; não torna o ping menor sozinho.
Distância física, rota até o servidor e qualidade da rede continuam contando.

### Transporte e infraestrutura

O endpoint atual `toph.fer.tec.br` passa pelo Cloudflare Tunnel
(`cloudflared-toph`), que não suporta WebTransport.

- **Antes da migração** o servidor atende por WebSocket em `/ws`.
- **Destino aprovado na [#40](https://github.com/ferforastieri/toph/issues/40)**
  é WebTransport exclusivo. Remover o proxy e a rota do jogo na mesma entrega
  em que o cliente mudar. Nenhum fallback para WebSocket. Configurar o endpoint
  HTTPS e testar HTTP/3 com certificado válido e UDP antes do merge da migração.
  A hospedagem pública ainda precisa ser definida.
- O transporte interno do SurrealDB é independente dessa escolha.

## Assets e animação

Pipeline desde o início, separado da arte de produção:

1. **Fonte:** Blender LTS exporta GLB com malha, rig, animações nomeadas,
   materiais PBR e LODs. Texturas em KTX2; áudio em OGG Vorbis (música e
   ambiente) e WAV (efeitos); shaders em WESL/WGSL.
2. **Processamento:** glTF-Transform/meshoptimizer e `asset_processor` do
   Bevy com `compressed_image_saver_universal` (UASTC/Basis na web, BCn/ASTC
   no nativo/celular), mipmaps automáticos.
3. **Validação:** orçamento de triângulos, textura, materiais, clipes de
   animação, colisores e LODs verificados em ferramenta/CI; asset fora do
   padrão não entra no pacote.
4. **Entrega:** pacote núcleo pequeno (UI, personagem inicial, região piloto)
   e pacotes de região versionados em HTTP/R2/CDN. Streaming por proximidade
   por chunks, com cache local.
5. **Animação:** `AnimationGraph` do Bevy com máquina de estados do
   personagem (parado, andar, correr, ataque, habilidade, dano, morte,
   coletar, beber), root motion, IK de pés/olhar e LOD de animação.
6. **Assets de teste atuais:** personagem `Knight.glb` do KayKit Adventurers
   (CC0, Kay Lousberg), com licença registrada no repositório. É stand-in
   temporário pelo pipeline real, não a meta visual final.

### Arte final e GPU: etapa separada no PC do Fernando

- Geração com TRELLIS.2, ComfyUI, Hunyuan3D, concept art e render em lote
  ficam para a etapa do Fernando no PC dele; este servidor não tem GPU.
- TRELLIS.2 é MIT, pede NVIDIA com 24 GB de VRAM; o export padrão usa
  `nvdiffrast` com cláusula não comercial e precisa de checagem antes de
  publicar.
- Trocar asset de teste por asset final não pode exigir reescrever código.

## Primeiro marco de produção

- **Mundo:** região piloto `Solmar` nova, com dados próprios, colisão, chunks,
  câmera orbital e primeira pessoa, iluminação, água e vegetação com os assets
  de teste.
- **Personagem:** classe heroína guerreira completa com rig e animações
  (parado, andar, correr, ataque, habilidade, dano, morte, coletar, beber),
  equipamento visível e eventos de dano/som/efeito.
- **Loop:** combate PvE com criaturas, coleta, drops, poções, XP, nível,
  inventário, equipamento e persistência no mesmo SurrealDB.
- **Interface em Bevy UI:** HUD com vida/mana/XP/cristais/poções, barra de
  ações, inventário, ficha, mapa, configurações de áudio, controles e
  qualidade, além de controles de toque.
- **Multiplayer real:** dois clientes (navegador ou nativo + navegador) se
  veem e se movem a 60 Hz com predição/reconciliação, servidor autoritativo,
  teste com perda e latência simuladas sobre WebTransport exclusivo.
- **Áudio:** música ambiente, efeitos de combate/coleta e volumes nas
  configurações.
- **Qualidade:** builds WASM e nativa verdes, testes de protocolo/simulação,
  teste de integração headless com dois clientes, teste real no navegador em
  desktop e celular, screenshots e medições de FPS/memória/tamanho do pacote.
- **Legado:** assets antigos do jogo removidos; nenhuma referência a
  `layout.txt`, `world.txt`, `.blend` ou arte antiga; assets do site
  preservados; deploy e Docker sem validação de `Cleric.glb` ou LFS do jogo.

## Fases

### Fase 0: fundação e limpeza do legado

- Remover todos os assets antigos do jogo (`apps/game/art`,
  `apps/game/client/assets`, `apps/game/client/atlas`), o cliente Bevy antigo e
  a HUD HTML antiga do jogo. Preservar `apps/portal/public`, portal, backend e
  `propostas/`.
- Simplificar `.gitattributes`, Dockerfile do jogo, deploy Gitea (sai o helper
  LFS e a exigência de `Cleric.glb`), CI e docs.
- Novo formato de mundo em `toph-simulation`; travar Bevy 0.20.1, Lightyear
  0.31 e Avian 0.8 no backend único.
- Aceite: `main` continua verde; nenhum arquivo antigo do jogo é referenciado
  por código, Docker ou CI; site e backend continuam funcionando.

### Fase 1: rede autoritativa a 60 Hz ponta a ponta

- `services/game` vira Bevy headless + Lightyear, mantendo ticket HS256,
  `ticket_use`, reino e o mesmo SurrealDB; health endpoints preservados.
- Cliente novo modular com Lightyear: conexão WebSocket, entrada por tick,
  predição/reconciliação/rollback, interpolação, entrada redundante e canais
  confiáveis/não confiáveis.
- Testes de integração com dois clientes headless, latência/perda simuladas e
  rejeição de ticket reutilizado/inválido.
- Aceite: dois clientes se movem a 60 Hz com correção suave; servidor é a
  autoridade; posição/progresso persistem no mesmo banco; o navegador usa somente WebTransport.

### Fase 2: primeiro marco de produção

- Região piloto, personagem com animações e equipamento, criaturas, coleta,
  combate PvE, poções, drops, XP/nível, inventário, equipamento e persistência
  no SurrealDB.
- HUD, menus, configurações, mapa e áudio em Bevy UI/Kira; controles de toque;
  fluxo portal → ticket → jogo → volta ao portal sem recarregar o WASM.
- Testes automatizados, screenshots desktop/celular e teste com dois jogadores.
- Aceite: todos os critérios do primeiro marco acima, CI verde e evidências
  anexadas.

### Fase 3: pipeline de assets, streaming e desempenho

- Ferramenta de validação de assets e convenção Blender → GLB/KTX2/OGG.
- Manifesto e pacotes núcleo/região, streaming por proximidade, cache, LOD,
  instancing, LOD de animação e resolução adaptativa.
- Shaders WESL/WGSL para cel shading, água, vegetação e efeitos; fallback
  WebGL2 e build WebGPU opcional.
- Integração dos assets de produção gerados no PC do Fernando sem mudança de
  código; medições reais em navegador e celular.
- Metas a validar (não garantidas antes de medir): pacote núcleo ≤ 50 MB,
  30 FPS em celular de entrada, 60 FPS em PC intermediário, sem travamentos em
  sessão longa.

### Fase 4: conteúdo e escala

- Novas regiões, classes, criaturas e montarias pelo mesmo pipeline.
- Múltiplas instâncias do servidor de jogo, gateway stateless se necessário,
  observabilidade, limites de taxa e proteção contra abuso.
- Conteúdo posterior: PvP, guildas, territórios, loja, trocas, crafting,
  missões e montarias. Nada disso bloqueia o primeiro marco.

## Fora do escopo desta fase

- Geração de assets por GPU e arte final no PC do Fernando.
- Recriar as 15 cidades antigas, o atlas de 69 MB, shaders Godot ou UI Godot.
- PvP, guildas, guerras, territórios, loja, trocas, crafting, montarias e
  missões no primeiro marco.
- App nativo Windows/Linux/Steam, Android/iOS e launcher próprio antes de o
  cliente web estar sólido.

## Riscos e mitigação

| Risco | Mitigação |
|---|---|
| WebTransport não passa pelo Cloudflare Tunnel atual | Validar UDP direto ou relay antes de migrar |
| Acoplamento à API da Lightyear (projeto menor que Bevy) | Isolar em `game-net` e protocolo; travar versão; atualizar com Bevy de forma planejada |
| Arte final depende da GPU/PC do Fernando | Engenharia usa assets de teste pelo pipeline real; troca não mexe no código |
| Licenças de asset/IA (TRELLIS.2, Mixamo, Mesh2Motion) | Registrar origem e licença de cada asset; conferir `nvdiffrast` antes de publicar |
| Pacote inicial > 50 MB (Bevy + áudio + texturas) | Medir cedo; features mínimas, `wasm-opt`, KTX2, pacotes por região |
| SurrealDB sobrecarregado por writes do jogo | Worker de persistência em lote fora do tick; testar carga antes de escalar |
| Latência/jitter em celular e redes ruins | Simulação de perda/latência, predição/rollback, interpolação e medição real |
| WebGL2 sem compute shader para partículas | VFX por shaders e flipbooks no WebGL2; Hanabi só no build WebGPU |

## Validação e evidências

- **Backend:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked`.
- **Portal:** checks atuais sem regressão.
- **Cliente:** fmt, clippy wasm/nativo, testes, build web com Trunk e checagem
  de tamanho do pacote.
- **Integração:** dois clientes headless + SurrealDB em memória para protocolo,
  predição, ticket de uso único e persistência; Playwright para o fluxo real no
  navegador em desktop e celular, com screenshots.
- **Pipeline:** reproduzir localmente os passos de `.github/workflows/ci.yml` e
  `.gitea/workflows/deploy.yml` antes de cada PR; deploy manual nunca.

## Instruções para agentes

1. Leia este documento, `ESTADO.md`, `AGENTS.md`/`CLAUDE.md` e a linha do repo
   na tabela `projetos` antes de mexer em arquivo.
2. Trabalhe em branch própria a partir da `main` atualizada; commits em inglês
   no padrão Conventional Commits com a chave da task; PR em PT-BR.
3. Não adicione dependência nova sem checar versão compatível com Bevy 0.20,
   licença permissiva e necessidade real; registre a decisão aqui.
4. Não crie second backend, segundo banco, segundo cadastro ou scaffold.
5. Remova o que deixou de ser usado na mesma task; não deixe asset antigo,
   código morto ou referência quebrada em Docker, CI ou docs.
6. Toda entrega precisa de testes reais, build verde, pipeline reproduzida e
   QA antes de pedir autorização para abrir ou atualizar o PR.
