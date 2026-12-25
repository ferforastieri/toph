# Cliente e servidor de jogo do Toph

O jogo é um app **Rust + Bevy 0.20.1** em `apps/game/client/`, compilado para
**WebAssembly/WebGL 2** e servido pelo portal em `/{locale}/jogar`
(`/pt/jogar`, `/en/play`, `/es/jugar`). O tempo real usa **Lightyear 0.31**
sobre WebSocket a **60 Hz** contra o servidor headless em `backend/services/game`,
com o mesmo SurrealDB e o mesmo ticket HS256 de uso único da API.

O plano completo, a stack, o objetivo e a separação da produção de arte/GPU
estão em [`.claude/docs/game-implementation-plan.md`](../../.claude/docs/game-implementation-plan.md).

## O que o primeiro marco cobre

- Região piloto **Solmar** definida em
  `backend/crates/simulation/assets/worlds/solmar.json`: terreno, praça, água,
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

# portal em http://127.0.0.1:3000 (precisa da API em :8080 e do jogo em :8081)
cd apps/portal && cargo run
```

O servidor de jogo fica em `backend/services/game`:

```bash
cd backend
cargo run -p toph-game
```

Variáveis principais do servidor: `TOPH_BIND_ADDR` (HTTP health + proxy `/ws`,
padrão `0.0.0.0:8081`), `GAME_WS_BIND_ADDR` (Lightyear interno, padrão
`127.0.0.1:8085`), `SURREALDB_*`, `GAME_TICKET_SIGNING_KEY`,
`GAME_SERVER_ID`, `WORLD_ID` (`solmar`) e `TICK_RATE_HZ` (60 a 120, padrão 60).

## Controles

- **WASD/setas**: mover; **Shift**: correr.
- **Espaço**: atacar; **F**: habilidade; **E**: coletar/pegar loot; **R**: poção.
- **Q/E**: girar câmera; **-/+**: zoom; **V**: alternar primeira pessoa.
- **M**: mapa; **Esc**: menu/configurações.
- No celular: D-pad, correr, atacar, habilidade, coletar, poção, câmera e menu
  aparecem como botões em Bevy UI.

## Estrutura

```text
apps/game/client/
├── Cargo.toml · Cargo.lock · Trunk.toml · index.html
├── src/main.rs                     monta o App Bevy e os plugins
├── crates/
│   ├── game-core/                  recursos do cliente + reexporta simulação/protocolo
│   ├── game-assets/                boot, DOM, fontes e cena GLB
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
registro único fica em `backend/crates/game-protocol`.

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
