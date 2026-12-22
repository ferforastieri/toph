# Cliente 3D do Toph

O projeto [Godot 4.5.1 com GDScript](client/project.godot) compartilha cenas,
conta e personagens. Solmar é a entrada de um mundo contínuo com 15 cidades.
Veja a [praça](art/review/praca.jpg), a [vista panorâmica](art/review/panorama.jpg),
as [arcadas](art/review/casas.jpg), a [feira](art/review/feira.jpg), a
[orla](art/review/orla.jpg) e o [catálogo com fontes e direitos](art/README.md).

## Exploração no navegador

1. Faça `git lfs pull`. Instale Godot 4.5.1 e os templates Web. No Linux x86_64,
   `bash apps/game/install-web-tools.sh` baixa os arquivos oficiais, confere
   SHA-512 e instala no cache do usuário. Nesse caso, defina
   `export GODOT_BIN="${XDG_CACHE_HOME:-$HOME/.cache}/toph/godot-4.5.1/godot"`.
2. Execute `bash apps/game/export-web.sh` na raiz antes de iniciar o Next
   e depois de cada alteração no cliente. A saída em `apps/portal/web/public/game`
   fica fora do Git. O portal serve o canvas, os arquivos WebAssembly e o pacote.
3. Inicie [API e jogo](../../backend/README.md) com **o mesmo SurrealDB**,
   `WORLD_ID=solmar`, o mesmo identificador de servidor e a mesma chave de
   tickets. Duas instâncias independentes em memória não compartilham contas.
   O endereço de login do reino é WSS ou WS em localhost.
4. No [portal](../portal/web/README.md), entre na conta, crie ou selecione
   um personagem ativo, escolha o reino e clique em **Jogar**. WASD ou setas
   controlam o movimento; arraste ou use Q/E para girar. A câmera começa a 12 m.
   A roda permite ajustar a distância de 2,6 a 25 m quando o caminho está livre.
   No toque, arraste à esquerda para andar e à direita para orientar a câmera.
   **M** ou um toque no minimapa abre o [mapa das estradas](art/review/mapa.jpg).
   Pressione **M**, **Esc** ou toque de novo para fechar. Os pontos em jade
   indicam saídas; na estrada, o minimapa informa os metros até as duas cidades.
   A página emite o ticket quando o Godot está pronto. Se a emissão falhar
   antes de abrir o WebSocket, **Tentar novamente** mantém o jogo carregado
   e solicita outro ticket. Após uma desconexão, a tentativa reinicia o cliente.

## Combate em Solmar

Na praça, olhe para a criatura e use **Espaço** para atacar ou **F** para a
habilidade. Mantenha o alvo dentro do alcance da classe e sem obstáculos.
Com o Soldado, **V** alterna a câmera; em primeira pessoa, arraste com o
botão direito para mirar e clique com o esquerdo para disparar. A barra
inferior também oferece as ações por toque.

Ao derrotar uma criatura, aproxime-se do cristal e use **R** em até 90 s.
A coleta exige distância de até 3 m e concede itens e XP. **H** usa uma
poção. O jogo salva o progresso coletado por personagem. Recompensas
pendentes desaparecem ao sair do reino.

**Esc** abre as configurações. Escolha resolução 3D, qualidade das sombras,
volume, sensibilidade, inversão vertical, tamanho das barras e visibilidade
de minimapa e barras. O navegador guarda as preferências em `toph.settings.v1`.
O menu mostra controles, atributos, mochila e a opção de sair do reino.
Enquanto o menu está aberto, o mundo continua rodando.

Para revisar a arte no editor, abra `client/project.godot` e execute a cena.
Esse modo local é exclusivo do editor, sem conta, persistência ou simulação
de colisões do servidor. A exportação Web exige o fluxo de conta.

A [planta](client/solmar/layout.txt) usa metros. Cada linha registra módulo,
X, Z, rotação em graus, meias extensões globais X e Z e altura. Profundidade
zero indica círculo. A linha `quay` define a área navegável. O eixo Y do
servidor corresponde a Z no Godot. O servidor incorpora o arquivo na compilação:
recompile os dois lados ao alterar a planta. Os pontos de colisão no cliente
protegem a câmera; o servidor decide onde os personagens podem andar.

O cais mede 144 × 160 m, com 50 casas, 12 barracas, 31 árvores e uma avenida
que passa sob as arcadas. Ao norte o caminho termina no parapeito. A oeste
fica a ponte para Aurora, a leste a de Sapientia e ao sul a de Maréa. Os bairros
em terraços, a cúpula, as ilhas e a serra além do canal compõem o horizonte.
As fachadas não têm interiores acessíveis.

## Atlas e navegação

[Cidades vistas do alto](art/review/aereo.jpg) · [Ponte sul](art/review/ponte.jpg) ·
[Estrada](art/review/estrada.jpg) · [Referências e capturas de cada região](art/README.md).

As 21 estradas somam 51,23 km entre saídas. Os trechos medem de 2,215 a
2,750 km (6 min 09 s a 7 min 38 s de caminhada contínua a 6 m/s). Há três
travessias de madeira por rota e placas nas duas direções. O cliente monta
cidades a até 475 m do centro e trechos de estrada a até 380 m do viajante.
O download Web ainda é um pacote único. As encostas externas e os elementos
do horizonte são cenográficos. Maréa e Astralis mantêm a caminhada em solo.

O servidor compila [world.txt](client/atlas/world.txt) junto com a planta de
Solmar. Cada `city` define centro, meias extensões e vegetação. As posições
dos módulos e das áreas bloqueadas (`cut`) são relativas ao centro. As
dimensões de colisão já incluem escala. `road` registra origem, destino,
meia largura e 41 pontos absolutos do traçado. O servidor calcula as colisões
em X/Z, e o cliente aplica o relevo também aos demais jogadores. Mantenha
`WORLD_HALF_WIDTH=5400` e `WORLD_HALF_HEIGHT=3000` ou omita essas variáveis.
Recompile servidor e cliente juntos ao mudar qualquer planta.

## Plataformas

| Destino | Distribuição prevista | Validação específica |
|---|---|---|
| Navegador | WebAssembly, WebGL 2 e Compatibility, inicialmente sem múltiplas threads | Download inicial, memória, início do áudio após interação e retorno à aba |
| Windows e Linux | Executáveis nativos em [pacotes da Steam](https://partner.steamgames.com/doc/store/application/depots) separados por sistema, dados comuns quando compatíveis | Instalação, atualização, teclado, mouse e controle em ambos |
| Android | Aplicativo nativo com controles por toque | Áreas seguras, calor, bateria e reconexão |
| iOS e iPadOS | [Exportação nativa](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_ios.html) em macOS com Xcode | Assinatura, toque e suspensão em dispositivo físico |

A [exportação web](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html)
do Godot 4 exige Compatibility e não suporta C#. Por isso adotamos GDScript
e um perfil visual comum leve. Ampliar sombras, partículas e distância de visão
nos executáveis conforme as medições.

## Conta, mundo e conteúdo

1. Manter o [portal](../portal/web/README.md) separado. Obter da API um ticket
   de uso único e mantê-lo em memória. Usar a mesma identidade em todas as plataformas.
   Manter credenciais em memória ou no armazenamento seguro da plataforma.
   Toda escrita passa pelos serviços Rust. Nunca acessar o SurrealDB pelo cliente.
2. Conectar por WSS ao [servidor Rust](../../backend/README.md) com JSON conforme
   os [contratos](../../.claude/docs/api-contracts.md). Enviar `authenticate`,
   `enter_world` e `move`. Interpolar os estados recebidos em `snapshot` entre
   atualizações do servidor, que roda a 20 Hz por padrão.
3. Mapear os dois eixos atuais ao chão da cena. Para voo livre, o servidor precisará
   validar altitude e colisões e persistir a posição tridimensional.
4. Iniciar com recursos comuns e a região inicial. Planejar [pacotes por região](https://docs.godotengine.org/en/stable/tutorials/export/exporting_pcks.html)
   com cache por versão. Carregar apenas pacotes oficiais verificados e compatíveis.
   A [infraestrutura](../../backend/infra/README.md) ainda precisa dessa extensão no R2.

## Arte e interface

- Fantasia estilizada em jade, dourado e azul-petróleo. A conta usa
  [CharacterHud](../portal/web/src/components/game/CharacterHud.tsx). O jogo Web
  tem [medalhão e barras próprios](../portal/web/src/app/%5Blocale%5D/jogar/PlayerHud.tsx)
  e controles de mapa, combate e configurações. Só a identidade de classe, a tipografia,
  a paleta e os dados são comuns à ficha. Godot desenha o mapa e
  comunica ao portal a seleção recebida em `authenticated` após `entered_world`.
  O servidor atualiza os indicadores durante a sessão via `snapshot.combat`.
  A prévia no editor exibe apenas a parte Godot.
- Produzir um módulo por vez no Blender. Guardar fonte .blend, escala, pivô,
  encaixes e variantes. Criar materiais no Krita ou Material Maker. Exportar
  [glTF/GLB](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/available_formats.html)
  com normais e animações. Versionar binários via Git LFS.
- Compartilhar um esqueleto humanoide entre classes e equipamentos intercambiáveis.
  Criar esqueletos próprios para montarias e criaturas. Avaliar [Quaternius](https://quaternius.com/packs/universalanimationlibrary.html)
  e [Mixamo](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) em protótipos.
- Apresentar capturas reais, fonte editável, GLB e créditos. Aguardar aprovação
  visual explícita do Fernando antes de testes técnicos, otimização, commit ou PR
  de arte exploratória. Depois medir níveis de detalhe por distância, instâncias
  repetidas, iluminação pré-calculada e compactação de texturas.

## Música, efeitos e direitos

Compor temas regionais. Em Aurora, experimentar harpa e flauta na praça,
cordas na exploração e percussão em combate. Guardar o projeto e as faixas.
Preparar pontos de repetição e transições para AudioStreamInteractive.
Exportar efeitos curtos em WAV e músicas e ambientes longos em Ogg Vorbis.
No navegador, comparar o modo Sample, que limita efeitos, com Stream,
que pode aumentar a latência.

| Fonte | Critério |
|---|---|
| [Spitfire Audio](https://support.spitfireaudio.com/en/articles/11815239-are-spitfire-audio-sample-libraries-royalty-free-and-can-i-use-them-on-commercial-recordings) | Distribuir a composição renderizada. Manter a biblioteca de instrumentos fora do pacote. |
| [Sonniss GDC](https://sonniss.com/gdc-bundle-license/) e [Kenney](https://kenney.nl/assets/interface-sounds) | Usar efeitos conforme os termos específicos do pacote. |
| [CC0](https://creativecommons.org/publicdomain/zero/1.0/) e [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | Preferir CC0. Em CC BY, creditar autor, origem, licença, avisos exigidos e alterações. |

Registrar por arquivo autor, URL, data, cópia dos termos, modificações, uso
de IA e destinos autorizados. Excluir material sem autorização comercial.
Conferir direitos sobre composição e gravação para jogo, trailers e venda
separada da trilha. Revisar a [declaração da Steam](https://partner.steamgames.com/doc/gettingstarted/contentsurvey)
para conteúdo com IA antes da publicação.

## Validação visual e de rede

O exportador executa [o teste de montagem](tests/solmar.gd) em modo headless.
Ele carrega a cena, verifica o ponto de entrada local e testa a presença de
malhas em 192 combinações de fachada, telhado, toldo, sacada e lado da chaminé.
Verifica também os mapas, o relevo, a montagem das cidades e o descarte dos
trechos de estrada. No Rust, `every_route_is_walkable_in_both_directions`
busca uma passagem do centro a cada saída e percorre as estradas nos dois sentidos. Compare as
capturas com o [guia visual](art/direcao.md) para verificar cores e encaixes.

O [teste de navegador](tests/browser.py) cria uma conta e dois personagens
descartáveis. Confere a criação, a troca de personagem e a restauração após
agendar exclusão a 320 px. Use apenas com portal, API, jogo e banco locais de desenvolvimento,
com o bypass local do Turnstile habilitado. Com Python e Playwright 1.66.1 em
um ambiente virtual, execute na raiz:

```sh
python -m playwright install chromium
python apps/game/tests/browser.py --port 3000
```

Use `--chromium /caminho/do/chromium` para um navegador já instalado e
`--screenshot /caminho/praca.png` para capturar a chegada, a conta (`praca.conta.jpg`), a ficha
(`praca.ficha.png`) e o mapa (`praca.mapa.jpg`). O teste usa SwiftShader
por padrão. Use `--archetype warrior` para percorrer o mesmo fluxo com o
[Guerreiro ilustrado](art/README.md#guerreiro-ilustrado) em vez do Arqueiro.
No Linux com Mesa e Xvfb, também é possível usar
`LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a python apps/game/tests/browser.py --system-gl`.
O teste verifica a posição pelo WebSocket, simula uma falha HTTP 503
no próximo ticket e confere a reentrada no mesmo canvas, a travessia da
ponte sul para além de 135 m e a volta à conta.

Para validar pelo portal em desenvolvimento, use `localhost` no servidor e
na URL do navegador. Com API e jogo ligados ao mesmo SurrealDB temporário:

1. Entre em `/pt/entrar`, crie um personagem na conta, selecione o reino e
   pressione **Jogar**. Confirme a carga de `toph.wasm` e `toph.pck` antes
   da emissão do ticket. A URL da página deve conter só personagem e reino.
2. Em outra sessão de navegador, entre com uma segunda conta e outro
   personagem. Verifique que os dois aparecem no mesmo mapa. A partir da
   origem, mantenha W até a fonte: o eixo Y do servidor deve parar perto de
   −17,9 m. Contorne a fonte e atravesse o arco central até o cais.
3. Solte a tecla e aguarde um ciclo de persistência. Recarregue a página:
   confira o novo ticket e a posição recuperada. Encerre a conexão e confira
   a opção de nova tentativa. Teste o retorno à conta e a sessão expirada.

Repetir em plataformas diferentes. Medir tempo até jogar, download, memória, fluidez e bateria.
Metas iniciais de 60 FPS no computador e 30 FPS em celular intermediário,
ainda sem resultados.
