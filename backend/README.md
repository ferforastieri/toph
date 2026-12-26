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
# Na raiz, um processo por terminal. Para o jogo, exporte antes
# GAME_TLS_CERT e GAME_TLS_KEY conforme o guia de infraestrutura.
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

Para jogar com a API, configure o **mesmo SurrealDB externo** nos dois serviços.
O banco em memória é privado de cada processo. A [configuração de reinos e
recuperação](../infra/README.md#distribuição-de-reinos-e-recuperação) descreve
as rotas por processo e o diário obrigatório em produção ou com rotas específicas.

## Validar

```bash
python3 tools/check-architecture.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Os testes cobrem domínio, contratos, segurança, persistência em memória,
fluxo HTTP, autenticação e movimento multiplayer, privacidade do progresso
entre reinos, reserva de sessão, recuperação do diário, PvP aéreo, clãs,
mercado e download com `Range`. Veja os [limites da validação](../README.md#o-que-falta).

## Documentação normativa

- [Arquitetura do backend](../.claude/docs/backend-architecture.md)
- [Stack do backend](../.claude/docs/backend-stack.md)
- [Testes do backend](../.claude/docs/backend-testing.md)
- [Contratos HTTP e WebTransport](../.claude/docs/api-contracts.md)
- [Deploy e operação](../.claude/docs/deploy.md)
- [Segurança](../.claude/docs/security.md)

## Integração com o cliente 3D

O [cliente Bevy/WASM](../apps/game/README.md) usa o mesmo protocolo Lightyear
descrito em [api-contracts.md](../.claude/docs/api-contracts.md). A API emite o ticket
HS256 de uso único a pedido do portal; o servidor autentica via `AuthRequest`, simula o
mundo a 60 Hz e replica jogadores, criaturas, nós de coleta e loot com
`toph-simulation` + `toph-game-protocol`. A saúde usa HTTP na porta 8081. O jogo exige [WebTransport](../infra/README.md#webtransport) sobre UDP e certificado TLS.
