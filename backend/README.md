# Backend Toph

Os serviços e as bibliotecas do backend usam o `Cargo.toml` e o `Cargo.lock`
da raiz. O SurrealDB é o único banco persistente.

## Estrutura

- `backend/services/` reúne a API HTTP, o servidor de jogo e o serviço de download.
- `backend/crates/` concentra domínio, segurança, persistência e distribuição de versões.
- `shared/` contém os contratos HTTP, os dados de classes, a simulação e o protocolo de jogo.

Consulte o [mapa de responsabilidades](../.claude/docs/architecture.md)
para localizar cada módulo e conferir suas dependências.

## Requisitos

- Rust 1.100.1 com `rustfmt` e `clippy`;
- SurrealDB 4.1.1 (o Compose usa `surrealdb/surrealdb:v4.1.1`);
- Docker Compose para a pilha local completa.

## Rodar localmente

O caminho recomendado é o Compose em [`infra/README.md`](../infra/README.md). Para
um serviço isolado com SurrealDB em memória:

```bash
cd backend
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

## Validar

```bash
python3 tools/check-architecture.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Os testes cobrem domínio, contratos, segurança, persistência em memória,
fluxo HTTP, autenticação e movimento multiplayer, privacidade do progresso
e download com `Range`.

## Documentação normativa

- [Arquitetura do backend](../.claude/docs/backend-architecture.md)
- [Stack do backend](../.claude/docs/backend-stack.md)
- [Testes do backend](../.claude/docs/backend-testing.md)
- [Contratos HTTP e WebTransport](../.claude/docs/api-contracts.md)
- [Deploy e operação](../.claude/docs/deploy.md)
- [Segurança](../.claude/docs/security.md)

## Integração com o cliente 3D

O [cliente Bevy/WASM](../apps/game/README.md) usa o mesmo protocolo Lightyear
descrito em [api-contracts.md](../.claude/docs/api-contracts.md). O portal emite
o ticket HS256 de uso único; o servidor autentica via `AuthRequest`, simula o
mundo a 60 Hz e replica jogadores, criaturas, nós de coleta e loot com
`toph-simulation` + `toph-game-protocol`. A saúde usa HTTP na porta 8081. O jogo exige [WebTransport](../infra/README.md#webtransport) sobre UDP e certificado TLS.
