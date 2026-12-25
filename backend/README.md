# Backend Toph

Workspace Cargo do backend do Toph: serviços `api` (Axum), `game` (Bevy headless + Lightyear) e `download` (Axum), bibliotecas de domínio e SurrealDB como único banco persistente.
Substitui a base anterior em .NET e o Worker Node de download sem camada de
compatibilidade.

## Estrutura

```text
backend/
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── domain/          contas, personagens e regras puras
│   ├── protocol/        contratos HTTP e DTOs do portal
│   ├── security/        Argon2, tokens opacos, JWT HS256, Turnstile e rate limit
│   ├── releases/        canal de release e tokens de download
│   ├── persistence/     schema e repositórios SurrealDB
│   ├── simulation/      mundo JSON, colisão e movimento determinístico (compartilhado com o cliente)
│   └── game-protocol/   mensagens, input e componentes Lightyear compartilhados
└── services/
    ├── api/             HTTP: contas, auth, personagens, servidores, tickets, releases e admin
    ├── game/            Bevy headless + Lightyear 60 Hz, health/proxy /ws e persistência
    └── download/        Axum para releases no R2 com Range e token curto
```

## Requisitos

- Rust 1.100.1 com `rustfmt` e `clippy`;
- SurrealDB 4.1.1 (o Compose usa `surrealdb/surrealdb:v4.1.1`);
- Docker Compose para a pilha local completa.

## Rodar localmente

O caminho recomendado é o Compose em [`infra/README.md`](infra/README.md). Para
um serviço isolado com SurrealDB em memória:

```bash
cd backend
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

## Validar

```bash
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Hoje são **32 testes** cobrindo domínio, contratos, segurança, persistência em
memória, tick/visibilidade, fluxo HTTP completo, WebSocket com persistência de
posição e proxy de download com `Range`.

## Documentação normativa

- [Arquitetura do backend](../.claude/docs/backend-architecture.md)
- [Stack do backend](../.claude/docs/backend-stack.md)
- [Testes do backend](../.claude/docs/backend-testing.md)
- [Contratos HTTP e WebSocket](../.claude/docs/api-contracts.md)
- [Deploy e operação](../.claude/docs/deploy.md)
- [Segurança](../.claude/docs/security.md)

## Integração com o cliente 3D

O [cliente Bevy/WASM](../apps/game/README.md) usa o mesmo protocolo Lightyear
descrito em [api-contracts.md](../.claude/docs/api-contracts.md). O portal emite
o ticket HS256 de uso único; o servidor autentica via `AuthRequest`, simula o
mundo a 60 Hz e replica jogadores, criaturas, nós de coleta e loot com
`toph-simulation` + `toph-game-protocol`. HTTP health e `/ws` continuam na porta
8081; o WebSocket Lightyear fica interno em `GAME_WS_BIND_ADDR` (8085).
