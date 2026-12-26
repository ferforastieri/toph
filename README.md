# Toph

MMORPG de fantasia em reconstrução com código próprio: mundo persistente,
nove classes, reinos independentes e progressão até o nível 110.

Monorepo com portal, cliente 3D e backend em Rust. O portal é uma aplicação
Leptos SSR servida por Axum; o cliente é um app Bevy compilado para WebAssembly;
o backend é um workspace Cargo com três serviços (`api`, `game`, `download`) e
o SurrealDB como único banco persistente, de coordenação e de memória da IA.

```
toph/
├── Cargo.toml             workspace dos serviços e das bibliotecas compartilhadas
├── apps/
│   ├── portal/            portal Leptos SSR + Axum
│   ├── game/client/       cliente Bevy para WASM/WebGL2
│   └── launcher/          inicializador Windows
├── backend/
│   ├── crates/            domain, security, releases, persistence
│   └── services/          api, game, download
├── shared/                api-contracts, game-data, simulation, game-protocol
├── infra/                 Compose, systemd e administração
├── tools/                 verificação da arquitetura
├── .claude/docs/          documentação normativa (jogo, backend, portal, deploy)
├── AGENTS.md · CLAUDE.md  regras do repositório
└── .github/ · .gitea/     CI no GitHub e deploy no Gitea Actions
```

Consulte o [mapa de módulos e dependências](.claude/docs/architecture.md) antes de alterar contratos, simulação ou infraestrutura.

## Requisitos

- Rust 1.100.1 (`rustfmt`, `clippy` e alvo `wasm32-unknown-unknown`);
- Trunk 0.22.3 para gerar o pacote Web do cliente;
- Docker Engine com Docker Compose v2 (SurrealDB e pilha local);
- Nenhum Git LFS: os assets atuais do jogo são leves (GLB/fontes/áudio) e
  versionados direto no Git.

## Rodar localmente

O caminho recomendado para subir API, game server, download, portal e
SurrealDB juntos é o Compose:

```bash
cp infra/.env.example infra/.env
# preencha senhas e chaves locais; não use credenciais de produção

docker compose \
  --env-file infra/.env \
  -f infra/compose.yml \
  up --build -d

curl --fail http://127.0.0.1:8080/health/ready
curl --fail http://127.0.0.1:8081/health/ready
curl --fail http://127.0.0.1:8082/health/ready
curl --fail http://127.0.0.1:3000/api/health
```

Para gerar o cliente Web e abrir o portal fora do container:

```bash
# gera apps/portal/public/game (ignorado pelo Git)
bash apps/game/build-web.sh

# portal em http://127.0.0.1:3000 (TOPH_API_INTERNAL_URL padrão: http://127.0.0.1:8080)
cd apps/portal
cargo run
```

Para rodar um serviço Rust isolado com SurrealDB em memória (não persiste
entre reinícios; para partilhar dados entre API e jogo use um SurrealDB real):

```bash
cd backend
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

## Comandos

| Comando | O que faz |
|---|---|
| `cargo fmt --all -- --check` | confere formatação Rust (backend, portal ou cliente) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | lint Rust com warnings como erro |
| `cargo test --workspace --locked` | testes de crates, API, jogo multiplayer, download |
| `cargo test -p toph-game-core --locked` · `cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings` | testes e lint do cliente Bevy |
| `cargo build --release --locked` | gera o binário `toph-portal` |
| `bash apps/game/build-web.sh` | compila o cliente Bevy para WebGL2/WASM em `apps/portal/public/game` |
| `docker compose --env-file infra/.env -f infra/compose.yml up --build -d` | sobe a pilha local completa |
| `infra/provision-administrator.sh NOME` | cria o primeiro administrador (no CT, via CLI) |
| `bash infra/promote-administrator.sh NOME` | promove uma conta existente a administrador |

## Stack

| Área | Tecnologias |
|---|---|
| Backend | Rust 1.100.1, Tokio, Axum, Bevy 0.20.1, Lightyear 0.31, SurrealDB 4.1.1 |
| Dados | SurrealDB 4.1.1 (`surrealkv`), bucket privado `toph-releases` no Cloudflare R2 |
| Portal | Rust 1.100.1, Leptos 0.8 (SSR), Axum 0.8, HTML/CSS server-side, catálogos pt/en/es |
| [Cliente 3D](apps/game/README.md) | Rust 1.100.1, Bevy 0.20.1, Lightyear 0.31, Avian 0.8, WebAssembly/WebGL 2, glTF (GLB), Bevy UI, Kira |
| Deploy | CT Linux com systemd, Gitea Actions (runner `toph`), GitHub Actions (CI), Cloudflare Tunnel |
| Administração | scripts Bash, CLI `toph-api admin`, Docker para o SurrealDB local |

## Arquitetura

```mermaid
flowchart LR
    Browser[Portal web em Rust] --> Web[Leptos SSR + Axum + BFF]
    Browser --> GameClient[Cliente Bevy WASM no navegador]
    Web --> API[API Rust / Axum]
    GameClient -->|WebTransport| Game[Game server Rust]
    API --> DB[(SurrealDB)]
    Game --> DB
    API --> Download[Download service Rust / Axum]
    Download --> R2[(Cloudflare R2)]
```

- **Portal:** páginas server-side com formulários nativos, autenticação em
  cookies `HttpOnly`, área do jogador, painel administrativo e rotas BFF. Tokens
  ficam em cookies `HttpOnly`; o jogo recebe um ticket de uso único.
- **Cliente 3D:** Bevy WASM com cena de Solmar, personagem animado, câmera
  orbital/primeira pessoa, HUD/menus em Bevy UI, áudio e Lightyear a 60 Hz com
  predição/reconciliação sobre WebTransport.
- **API:** autoridade de escrita para contas, sessões, personagens, tickets de
  jogo, releases, administração, auditoria e memória da IA.
- **Game server:** Bevy headless + Lightyear em tick fixo de 60 Hz, com
  autoridade sobre movimento/combate/coleta, simulação compartilhada e
  persistência em lote no mesmo SurrealDB.
- **Download:** entrega de releases pelo R2 privado com SigV4, token curto,
  `Range`, cache e proteção de caminho.

Endereços de produção: `https://toph.vira.ia.br` (portal),
`https://toph-api.vira.ia.br` (API), `GAME_SERVER_LOGIN_ENDPOINT` (jogo, rota pública a definir) e
`https://toph-downloads.vira.ia.br` (downloads).

Para separar reinos entre processos e proteger as gravações pendentes em disco,
consulte [Distribuição de reinos e recuperação](infra/README.md#distribuição-de-reinos-e-recuperação).
