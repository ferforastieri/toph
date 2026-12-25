# Cliente 3D do Toph

O cliente é um app **Rust + Bevy 0.20** em `apps/game/client/`, compilado para
**WebAssembly/WebGL 2** e servido pelo portal do Toph na rota
`/{locale}/jogar` (`/pt/jogar`, `/en/play`, `/es/jugar`).

## O que a fatia atual cobre

- Montagem da praça de **Solmar** a partir de `assets/solmar/layout.txt` e dos
  módulos GLB (fonte `solmar/*.glb`, casas com fachada, telhado, toldo, sacada,
  portal e chaminé), com piso, água ao redor e iluminação direcional.
- Personagem do jogador em GLB (`assets/characters/*.glb`) com animações
  esqueléticas **Idle/Walk**, câmera orbital e movimentação **WASD/setas**.
- Conexão WebSocket com o game server Rust usando o ticket emitido pelo portal:
  `authenticate` → `enter_world` → snapshots a 20 Hz → `move` enviado só quando
  a direção muda (validação de movimento e colisão continuam no servidor).
- HUD HTML atualizado pelo cliente (status de conexão e posição vinda dos
  snapshots), overlay de carregamento/erro e botão de retorno à conta.

Ainda não portados (próximas tasks): combate PvE/coleta, equipamentos visuais
além do GLB da classe, as outras 14 regiões/estradas, minimapa, configurações
de áudio/gráficos, controles por toque e alvos nativos (Windows/Linux/Steam,
Android, iOS). As fontes de arte continuam em `apps/game/art/`; o atlas das
regiões em `apps/game/client/atlas/` fica fora do pacote Web por enquanto.

## Requisitos

- Rust 1.100.1 com o alvo `wasm32-unknown-unknown`;
- Trunk 0.22.3;
- Git LFS (`git lfs pull`) para os GLBs e texturas.

```bash
rustup target add wasm32-unknown-unknown
curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.22.3/trunk-x86_64-unknown-linux-gnu.tar.gz \
  | tar -xz -C "$HOME/.cargo/bin" trunk
```

## Build e execução

```bash
# na raiz do repo: gera apps/portal/public/game (fora do Git)
bash apps/game/build-web.sh

# portal em http://127.0.0.1:3000
cd apps/portal && cargo run
```

O portal emite o ticket e serve a página do jogo; o cliente carrega
`/game/toph-game.js` e `/game/toph-game_bg.wasm` (nomes estáveis,
`filehash = false`) e os assets em `/game/assets/` (`AssetPlugin.file_path`).
O pacote deve ser recompilado após qualquer mudança no cliente.

Controles: **WASD/setas** movem; **Q/E** ou arrastar com o botão esquerdo giram
a câmera; a roda ajusta a distância; **Esc** sai do reino pelo link de retorno
à conta. No toque, apenas o carregamento e o HUD foram verificados nesta
entrega; controles de toque ficam para a próxima task.

## Validar

```bash
cd apps/game/client
cargo fmt --all -- --check
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
cargo test --locked
bash ../build-web.sh
```

O `wasm-opt` do Trunk precisa das opções
`--enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int`
(configuradas em `index.html` via `data-wasm-opt-params`) com o Rust 1.100.1;
o WASM otimizado fica em torno de 23 MB.

## Estrutura

```text
apps/game/client/
├── Cargo.toml · Cargo.lock · Trunk.toml · index.html
├── src/
│   ├── main.rs     plugins, janela/canvas e AssetPlugin
│   ├── boot.rs     leitura de window.__TOPH_BOOT__ e parser de layout.txt
│   ├── game.rs     cena de Solmar, personagens, animações, câmera, input e protocolo
│   ├── net.rs      WebSocket via web_sys (wasm) + stub nativo
│   └── dom.rs      overlay e HUD HTML (wasm) + stub nativo
└── assets/
    ├── characters/ GLBs das classes e texturas do cliente
    └── solmar/     módulos da praça, materiais e layout.txt
```

O protocolo segue [`.claude/docs/api-contracts.md`](../../.claude/docs/api-contracts.md):
mensagens JSON com `type` em `snake_case` e campos em `camelCase`. O ticket de
120 s nunca é gravado em armazenamento do navegador; vive só em memória na
página e no `window.__TOPH_BOOT__` do carregamento.
