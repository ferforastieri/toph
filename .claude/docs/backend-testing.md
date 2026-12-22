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
cargo test -p toph-game --test websocket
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
| `toph-simulation` | componentes, tick e visibilidade com Rayon |
| `toph-api` (`tests/api.rs`) | fluxo HTTP completo: cadastro, login/refresh, personagens, exclusão/restauração, servidores, tickets, releases, admin, manutenção, auditoria, memória da IA, autorização, paginação e edição de notícias por idioma |
| `toph-game` (`tests/websocket.rs`) | ticket, entrada, movimento, posição, recarga de atributos, habilidade, coleta, progresso no banco e reentrada |
| `toph-game` (`combat.rs`, `runner.rs`) | alcance, intervalo, mana, queda, recuperação, isolamento de criaturas, coleta única e repetição de gravação com falha |
| `toph-download` | canal, launcher, autenticação, `Range`, `HEAD`, rejeição de travessia e métodos inválidos |

## Regras

- Teste novo para regra nova ou correção; sem teste, o PR não passa.
- Não use rede real nos testes (Turnstile e R2 são substituídos por fakes ou
  upstream local).
- Não dependa de ordem entre testes: cada um cria seu próprio estado/banco em
  memória.
- Ao mexer em contrato HTTP/WS, atualize `api-contracts.md` e os testes de
  `toph-protocol`.
