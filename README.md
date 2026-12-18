# Toph

MMORPG de fantasia em reconstrução com código próprio: mundo persistente,
oito classes, reinos independentes e progressão até o nível 110.

Monorepo com portal Next.js e backend Rust. O backend é um workspace Cargo com
três serviços (`api`, `game`, `download`) e o SurrealDB como único banco
persistente, de coordenação e de memória da IA.

```
toph/
├── apps/
│   ├── portal/web/        portal — Next.js 16 + React 19 + TypeScript + Tailwind v4 (PWA)
│   └── game/              projeto do cliente 3D Godot 4 (em planejamento)
├── backend/
│   ├── crates/            domain, protocol, security, releases, persistence, simulation
│   ├── services/          api, game e download (binários Axum)
│   └── infra/             Compose local, units systemd e scripts de administração
├── .claude/docs/          documentação normativa (jogo, backend, portal, deploy)
├── AGENTS.md · CLAUDE.md  regras do repositório
└── .github/ · .gitea/     CI no GitHub e deploy no Gitea Actions
```

## Requisitos

- Rust 1.100.1 (`rustfmt` e `clippy` incluídos);
- Node.js 24 e npm;
- Docker Engine com Docker Compose v2 (SurrealDB e pilha local);
- Git LFS para os assets versionados.

## Rodar localmente

O caminho recomendado para subir API, game server, download, portal e
SurrealDB juntos é o Compose:

```bash
cp backend/infra/.env.example backend/infra/.env
# preencha senhas e chaves locais; não use credenciais de produção

docker compose \
  --env-file backend/infra/.env \
  -f backend/infra/compose.yml \
  up --build -d

curl --fail http://127.0.0.1:8080/health/ready
curl --fail http://127.0.0.1:8081/health/ready
curl --fail http://127.0.0.1:8082/health/ready
curl --fail http://127.0.0.1:3000/api/health
```

Para desenvolver o portal fora do container:

```bash
cd apps/portal/web
npm ci
# .env.local: TOPH_API_INTERNAL_URL=http://127.0.0.1:8080
npm run dev
```

Para rodar um serviço Rust isolado com SurrealDB em memória (não persiste
entre reinícios):

```bash
cd backend
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

## Comandos

| Comando | O que faz |
|---|---|
| `cargo fmt --all -- --check` | confere formatação Rust (em `backend/`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | lint Rust com warnings como erro |
| `cargo test --workspace --locked` | testes de crates, API, WebSocket e download |
| `npm run lint` · `typecheck` · `build` | checks do portal (em `apps/portal/web/`) |
| `docker compose --env-file backend/infra/.env -f backend/infra/compose.yml up --build -d` | sobe a pilha local completa |
| `backend/infra/provision-administrator.sh NOME` | cria o primeiro administrador (no CT, via CLI) |
| `bash backend/infra/promote-administrator.sh NOME` | promove uma conta existente a administrador |

## Stack

| Área | Tecnologias |
|---|---|
| Backend | Rust 1.100.1, Tokio, Axum, Bevy ECS, Rayon |
| Dados | SurrealDB 4.1.1 (`surrealkv`), bucket privado `toph-releases` no Cloudflare R2 |
| Portal | Next.js 16, React 19, TypeScript, Tailwind CSS 4, TanStack Query, next-intl (pt/en/es) |
| [Cliente 3D](apps/game/README.md) | Godot 4 e GDScript para navegador, Windows e Linux via Steam, Android e iOS. Implementação pendente. |
| Deploy | CT Linux com systemd, Gitea Actions (runner `toph`), GitHub Actions (CI), Cloudflare Tunnel |
| Administração | scripts Bash, CLI `toph-api admin`, Docker para o SurrealDB local |

## Arquitetura

```mermaid
flowchart LR
    Browser[Portal web] --> Web[Portal Next.js + BFF]
    Web --> API[API Rust / Axum]
    Web --> Game[Game server Rust / WebSocket]
    Client[Godot 4 · planejado] --> API
    Client --> Game
    API --> DB[(SurrealDB)]
    Game --> DB
    API --> Download[Download service Rust / Axum]
    Download --> R2[(Cloudflare R2)]
```

- **Portal:** PWA com landing, conteúdo do jogo, autenticação, área do jogador,
  painel administrativo e BFF. Tokens ficam em cookies `HttpOnly`; o navegador
  fala com as rotas `/api/**` do próprio portal.
- **API:** autoridade de escrita para contas, sessões, personagens, tickets de
  jogo, releases, administração, auditoria e memória da IA.
- **Game server:** WebSocket JSON em tick fixo de 20 Hz, entidades no Bevy ECS,
  cálculo de visibilidade com Rayon e snapshots periódicos no SurrealDB.
- **Download:** entrega de releases pelo R2 privado com SigV4, token curto,
  `Range`, cache e proteção de caminho.

Endereços de produção: `https://toph.vira.ia.br` (portal),
`https://toph-api.vira.ia.br` (API), `wss://toph-game.vira.ia.br/ws` (jogo) e
`https://toph-downloads.vira.ia.br` (downloads).

## Como contribuir

Toda mudança começa numa **Issue** (Correção, Melhoria ou Nova função) e entra
no `main` por **Pull Request** com o template do repositório. Detalhes em
[`.claude/docs/workflow.md`](.claude/docs/workflow.md).

### Commits

Conventional Commits, header com até 72 caracteres, em inglês:

```
<tipo>(<escopo opcional>): <descrição>
```

Tipos: `feat`, `fix`, `refactor`, `perf`, `docs`, `test`, `chore`, `build`,
`ci`, `revert`. Regras completas em
[`.claude/docs/git-conventions.md`](.claude/docs/git-conventions.md).

## Deploy

O `main` passa pelo CI no GitHub e é implantado pelo Gitea Actions no CT do
Toph (`/opt/toph`), com systemd, health check e rollback automático. O
SurrealDB roda no próprio CT; o portal é servido pelo Next.js standalone e não
há mais Cloudflare Workers nem Lightsail.

O fluxo completo, variáveis, permissões do runner e operação do dia a dia estão
em [`.claude/docs/deploy.md`](.claude/docs/deploy.md).

## Documentação

As docs em [`.claude/docs/`](.claude/docs/) são **normativas**: leia antes de
mexer no código correspondente.

| Arquivo | Assunto |
|---|---|
| [`game-design.md`](.claude/docs/game-design.md) | visão do jogo, mundo, classes, progressão, reinos e lacunas |
| [`backend-architecture.md`](.claude/docs/backend-architecture.md) | crates, serviços, fluxos, persistência e limites |
| [`backend-stack.md`](.claude/docs/backend-stack.md) | versões travadas e decisões do backend |
| [`backend-testing.md`](.claude/docs/backend-testing.md) | o que testar e como |
| [`api-contracts.md`](.claude/docs/api-contracts.md) | contratos HTTP e protocolo WebSocket |
| [`frontend-architecture.md`](.claude/docs/frontend-architecture.md) | camadas, rotas, BFF e regras de dependência |
| [`frontend-stack.md`](.claude/docs/frontend-stack.md) | versões e decisões do portal |
| [`design-tokens.md`](.claude/docs/design-tokens.md) | tokens visuais, tipografia e classes |
| [`accessibility.md`](.claude/docs/accessibility.md) | requisitos de acessibilidade |
| [`motion.md`](.claude/docs/motion.md) | animações, carregamento e feedback |
| [`workflow.md`](.claude/docs/workflow.md) | Issue → branch → PR, obrigatório |
| [`git-conventions.md`](.claude/docs/git-conventions.md) | Conventional Commits, branches e PR |
| [`quality-pipeline.md`](.claude/docs/quality-pipeline.md) | CI, runner e portão local |
| [`deploy.md`](.claude/docs/deploy.md) | CT, Gitea + GitHub, R2, variáveis e rollback |
| [`security.md`](.claude/docs/security.md) | segredos, sessão, tickets e superfície pública |
