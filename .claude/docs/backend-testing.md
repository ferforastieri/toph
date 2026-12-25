# Testes do backend

Os testes rodam sem banco externo: `toph-persistence` usa o motor em memória do
SurrealDB (`kv-mem`) nas dependências de desenvolvimento.

## Comandos

```bash
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Para rodar um recorte:

```bash
cargo test -p toph-api
cargo test -p toph-game --test multiplayer
cargo test -p toph-download
```

## O que é coberto hoje

| Área | Testes |
|---|---|
| `toph-domain` | regras de conta e personagem, slots, nome, carência de exclusão |
| `toph-protocol` | contratos JSON em `camelCase` e mensagens WebSocket |
| `toph-security` | Argon2, tokens opacos, JWT HS256, tickets, rate limit |
| `toph-releases` | leitura de canal e tokens de download |
| `toph-persistence` | schema e repositórios no SurrealDB em memória, reversão de publicação, edição e exclusão de notícias se a auditoria falhar |
| `toph-simulation` | mundo `solmar`, colisão, movimento determinístico a 60 Hz e terreno |
| `toph-api` (`tests/api.rs`) | fluxo HTTP completo: cadastro, login/refresh, personagens, exclusão/restauração, servidores, tickets, releases, admin, manutenção, auditoria, memória da IA, autorização, paginação e edição de notícias por idioma |
| `toph-game` (`tests/multiplayer.rs`) | WebSocket real via proxy 8081 + Lightyear: ticket inválido e reutilizado, movimento predito/replicado, dois clientes se vendo, coleta de cristal, combate PvE, loot e persistência no SurrealDB em memória |
| `toph-download` | canal, launcher, autenticação, `Range`, `HEAD`, rejeição de travessia e métodos inválidos |

## Regras

- Teste novo para regra nova ou correção; sem teste, o PR não passa.
- Não use serviços externos nos testes (Turnstile e R2 são substituídos por
  fakes; o jogo usa loopback local com portas efêmeras e SurrealDB em memória).
- Não dependa de ordem entre testes: cada um cria seu próprio estado/banco em
  memória.
- Ao mexer em contrato HTTP/WS, atualize `api-contracts.md` e os testes de
  `toph-protocol`.
