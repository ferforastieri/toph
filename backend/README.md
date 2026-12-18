# Backend Toph

Workspace Cargo do backend do Toph: três serviços Axum (`api`, `game` e
`download`), bibliotecas de domínio e SurrealDB como único banco persistente.
Substitui a base anterior em .NET e o Worker Node de download sem camada de
compatibilidade.

## Estrutura

```text
backend/
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── domain/          contas, personagens e regras puras
│   ├── protocol/        contratos HTTP e mensagens WebSocket
│   ├── security/        Argon2, tokens opacos, JWT HS256, Turnstile e rate limit
│   ├── releases/        canal de release e tokens de download
│   ├── persistence/     schema e repositórios SurrealDB
│   └── simulation/      componentes, sistemas e tick do Bevy ECS + Rayon
└── services/
    ├── api/             HTTP: contas, auth, personagens, servidores, tickets, releases e admin
    ├── game/            WebSocket + simulação Bevy ECS + persistência de snapshots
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

Todas as exportações do [cliente Godot 4](../apps/game/README.md) usarão os
[mesmos contratos](../.claude/docs/api-contracts.md). A API emite o ticket
de uso único. O servidor Rust autentica a conexão WebSocket e simula o mundo
a 20 Hz por padrão. Hoje o movimento usa dois eixos. Para voo livre, versionar
mensagens e persistência, validar altitude e colisões no servidor e testar
reconexão e compatibilidade antes de habilitar a mecânica.
