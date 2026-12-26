# Stack do backend

Versões declaradas em `Cargo.toml` e travadas em `Cargo.lock`.

| Componente | Versão | Papel |
|---|---|---|
| Rust | 1.100.1 (toolchain do CI) | linguagem e edição 2024 |
| Tokio | 1.54.2 (`full`) | runtime assíncrono, rede e tarefas de fundo |
| Axum | 0.8.9 (`macros`) | API HTTP e health do jogo |
| SurrealDB | 4.1.1 (`protocol-ws`, `protocol-http`, `rustls`) | persistência única |
| Bevy | 0.20.1 (`std`, `bevy_curve`, `bevy_state`) | ECS do servidor de jogo headless e tipos compartilhados |
| Lightyear | 0.31.0 (`server`, `client`, `replication`, `prediction`, `interpolation`, `raw_connection`, `webtransport`) | rede autoritativa a 60 Hz, ticket e replicação |
| Avian 3D | 0.8 (`3d`, `parry-f32`) | colisão compartilhada entre a simulação e o cliente |
| postcard | 1.x | serialização binária do protocolo de jogo |
| Serde / serde_json | 1.x | contratos JSON `camelCase` |
| jsonwebtoken | 12.0.0 (`rust_crypto`) | tickets HS256 de jogo e download |
| argon2 | 0.6.0 | hash de senha |
| reqwest | 0.13.5 (`rustls`, `json`, `form`, `stream`) | webhooks Turnstile e proxy R2 |
| base64 / sha2 / hmac / hex | 0.22 / 0.10 / 0.12 / 0.4 | tokens e SigV4 |
| chrono / uuid | 0.4 / 1.x | timestamps e IDs |
| tracing / tracing-subscriber | 0.1 / 0.3 | logs estruturados |

## Decisões

- **SurrealDB como banco único, de coordenação e de memória da IA.** Não há
  PostgreSQL nem Redis.
- **Bevy headless + Lightyear no servidor de jogo.** O tick fixo de 60 Hz roda
  na thread principal do app Bevy; o runtime Tokio cuida do HTTP de saúde,
  da autenticação assíncrona no SurrealDB e do worker de persistência.
- **Simulação compartilhada sem Rayon.** `toph-simulation` é determinística e
  compila para WASM; o cliente prediz o movimento com a mesma colisão do
  servidor.
- **Tickets de jogo de uso único.** JWT HS256 com validade de 120 segundos e
  registro `ticket_use` no SurrealDB para impedir replay.
- **Tickets de download.** Chave base64 de 32 bytes; validade curta e vínculo
  com conta e SHA da release.
- **R2 privado com SigV4 próprio.** Sem SDK pesado; o proxy cobre `Range`,
  `HEAD` e cache.
- **Produção validada na inicialização.** Configuração fraca derruba o serviço
  ao subir, em vez de falhar silenciosamente.

## Como adicionar dependência

1. Edite o `Cargo.toml` do crate ou a seção `[workspace.dependencies]`.
2. Rode `cargo check --workspace` para atualizar `Cargo.lock` (nunca edite o
   lock à mão).
3. Rode `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` e
   `cargo test --workspace --locked`.
