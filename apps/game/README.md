# Cliente e servidor de jogo do Toph

O jogo é um app **Rust + Bevy 0.20.1** em `apps/game/client/`, compilado para
**WebAssembly/WebGL 2** e servido pelo portal em `/{locale}/jogar`
(`/pt/jogar`, `/en/play`, `/es/jugar`). O tempo real usa **Lightyear 0.31**
sobre WebTransport a **60 Hz** contra o servidor headless em `backend/services/game`,
com o mesmo SurrealDB e o mesmo ticket HS256 de uso único da API.

O plano completo, a stack, o objetivo e a separação da produção de arte/GPU
estão em [`.claude/docs/game-implementation-plan.md`](../../.claude/docs/game-implementation-plan.md).

## O que o primeiro marco cobre

- Região piloto **Solmar** definida em
  `shared/simulation/assets/worlds/solmar.json`: terreno, praça, água,
  props, colisão, criaturas e nós de coleta.
- Classe heroína **guerreira** com `Knight.glb` (KayKit, CC0) e animações de
  Idle, Walk, Run, ataque, habilidade, dano, morte, coleta, poção e nível.
- Movimento a 60 Hz com predição/reconciliação no cliente e autoridade no
  servidor; outros jogadores interpolados; Lightyear replicando entidades.
- Combate PvE (criaturas `Sombra`), coleta de cristal/erva, loot no chão,
  poções, XP, níveis e persistência no SurrealDB.
- HUD em **Bevy UI**: painel de vida/mana/XP/cristais/poções, barra de ações,
  minimapa, mapa expandido, menu/configurações (volumes, qualidade, sair),
  avisos, tela de conexão/erro e controles de toque (D-pad e botões de ação).
- Áudio com `bevy_kira_audio` + Kira (música ambiente e efeitos) no build web.
- HUD e menus não usam mais HTML; o portal só entrega canvas, `window.__TOPH_BOOT__`
  e o overlay de carregamento até o WASM assumir.

## Requisitos

- Rust 1.100.1 com o alvo `wasm32-unknown-unknown` e `wasm-bindgen` 0.2.130
  (fixado no `Cargo.lock` por compatibilidade com o web-sys/wasm-bindgen atual);
- Trunk 0.22.3;
- Node não é necessário no build.

```bash
rustup target add wasm32-unknown-unknown
curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.22.3/trunk-x86_64-unknown-linux-gnu.tar.gz \
  | tar -xz -C "$HOME/.cargo/bin" trunk
```

## Build e execução

```bash
# na raiz do repo: gera apps/portal/public/game (fora do Git)
bash apps/game/build-web.sh

# portal em http://127.0.0.1:3000 (precisa da API em :8080 e do jogo em UDP :4433)
cd apps/portal && cargo run
```

O servidor de jogo fica em `backend/services/game`:

```bash
cd backend
cargo run -p toph-game
```

Consulte a [configuração WebTransport](../../infra/README.md#webtransport).
`TOPH_BIND_ADDR` serve a saúde do serviço em 8081. Para jogar use
`GAME_TRANSPORT_ADDR` (UDP), `GAME_TLS_CERT`, `GAME_TLS_KEY`,
`SURREALDB_*`, `GAME_TICKET_SIGNING_KEY`,
`GAME_SERVER_ID`, `WORLD_ID` (`solmar`) e `TICK_RATE_HZ` (fixo em 60).

## Controles

- **WASD/setas**: mover; **Shift**: correr.
- **Espaço**: atacar; **F**: habilidade; **E**: coletar/pegar loot; **R**: poção.
- **Q/T** ou arrastar com botão direito: girar câmera; **-/+**: zoom; **V**: alternar primeira pessoa.
- **M**: mapa; **Esc**: menu/configurações.
- No celular: D-pad, correr, atacar, habilidade, coletar, poção, câmera e menu
  aparecem como botões em Bevy UI.

- **G** alterna a montaria no nível 10. **Page Up / Page Down** controlam o voo a partir do nível 20.
- **H** alterna pacífico e hostil. **X** ataca um jogador permitido. **X + F** usa a habilidade ofensiva em PvP.
- **Menu > Bolsa e mercado** mostra a ficha, efeito da habilidade, amuleto, poções, anúncios e vendas.
  Em **Grupo**, selecione uma pessoa próxima para enviar convites ou oferecer uma poção
  pelo preço definido no mercado. A aba **Clã** mostra os integrantes e seus cargos e permite
  navegar com as setas. Use **Atualizar** para ver mudanças feitas por outra pessoa.
  Remoção e transferência exigem um segundo toque no mesmo botão para o mesmo alvo.
- No controle, use o analógico esquerdo para andar e o gatilho esquerdo para correr.
  Os botões inferior, esquerdo, direito e superior atacam, usam a habilidade, interagem e bebem poção.
  O gatilho direito ataca em PvP. No direcional, direita monta, esquerda alterna o modo e cima/baixo mudam a altura.

## Renderização e carga

O pacote padrão usa WebGL 2. Para incluir também o WebGPU, execute
`TOPH_BUILD_WEBGPU=1 bash apps/game/build-web.sh` na raiz. O portal escolhe
essa versão apenas quando o manifesto e o navegador indicam suporte.
 Para verificar a variante WebGPU, em `apps/game/client`,
execute `cargo check --target wasm32-unknown-unknown --no-default-features --features webgpu --locked`.
O cenário carrega no máximo oito objetos por quadro e simplifica malhas
distantes. O conjunto de colisões permanece completo em todas as qualidades.

Na raiz, execute os cenários abaixo separadamente, sem outra compilação concorrente.
O teste cria o banco em memória, servidor e clientes locais com certificado de teste.
Metade dos clientes simula atraso, variação e perda na recepção. A taxa em bytes
mede a carga recebida pela aplicação, sem o cabeçalho IP ou o custo do QUIC.

```bash
TOPH_BOTS=8 TOPH_SECONDS=60 cargo test --locked -p toph-game --test multiplayer -- --ignored --nocapture load_solmar
TOPH_SPREAD=1 TOPH_BOTS=8 TOPH_SECONDS=60 cargo test --locked -p toph-game --test multiplayer -- --ignored --nocapture load_solmar
```

Para isolar o custo da simulação do custo dos clientes, rode na raiz

```bash
cargo test --locked -p toph-game --lib fixed_step_load -- --ignored --nocapture
```

Com `TOPH_LOAD_REALMS` de 1 a 10, cada processo mede somente o número indicado de reinos.
O teste executa 300 ciclos do `FixedUpdate` do servidor com 500 personagens em
um reino e depois 5.000 em dez reinos no mesmo processo. Inclui movimento, voo,
ataques, mudança de célula e geração de lotes de gravação. A confirmação dos lotes
é local ao teste. Não mede custo de rede, banco, disco ou renderização. `late`
conta ciclos acima de 16,67 ms. Use o perfil de compilação e o hardware do
destino para decisões de capacidade. O teste de rede acima usa de 2 a 64
clientes completos locais. Não extrapole os resultados para conexões públicas.

## Estrutura

```text
apps/game/client/
├── Cargo.toml · Cargo.lock · Trunk.toml · index.html
├── src/main.rs                     monta o App Bevy e os plugins
├── crates/
│   ├── game-core/                  boot, DOM, sessão, câmera, tema e contratos
│   ├── game-assets/                fontes, catálogo e cena GLB
│   ├── game-net/                   Lightyear, auth, input, predição e métricas
│   ├── game-world/                 terreno, praça, props e câmera
│   ├── game-render/                água, luz, partículas e qualidade
│   ├── game-character/             personagem, animações, criaturas, nós e loot
│   ├── game-ui/                    HUD, minimapa, mapa, menu, toque e overlays
│   └── game-audio/                 música e efeitos com Kira (build web)
└── assets/
    ├── characters/knight.glb       asset de teste (KayKit Adventurers, CC0)
    ├── fonts/                      DejaVu Sans/Serif (licença permissiva)
    ├── audio/                      música/efeitos procedurais (CC0)
    └── LICENSES/                   licenças e origem dos assets
```

O protocolo está documentado em
[`.claude/docs/api-contracts.md`](../../.claude/docs/api-contracts.md) e o
registro único fica em `shared/game-protocol`.

## Validar

```bash
cd apps/game/client
cargo fmt --all -- --check
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
cargo test -p toph-game-core --locked
bash ../build-web.sh
```

Teste real no navegador (portal + API + jogo + SurrealDB): veja
`apps/portal/tests/e2e.py`.

## Assets de teste

- `knight.glb`: Character Pack Adventures 1.0, Kay Lousberg, CC0 1.0
  (`assets/LICENSES/KayKit-Adventurers-CC0.txt`).
- Fontes DejaVu Sans/Serif: licença Bitstream Vera/DejaVu
  (`assets/LICENSES/DejaVu.txt`).
- `assets/audio/*.wav`: síntese procedural própria, CC0
  (`assets/LICENSES/generated-audio-CC0.txt`).

Esses assets são temporários até a arte de produção gerada no PC do Fernando
entrar pelo pipeline real (GLB/KTX2/OGG), sem mudança de código.
