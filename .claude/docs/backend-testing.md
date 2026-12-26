# Testes do backend

Os testes rodam sem banco externo: `toph-persistence` usa o motor em memória do
SurrealDB (`kv-mem`) nas dependências de desenvolvimento.

## Comandos

```bash
python3 tools/check-architecture.py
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
| `toph-protocol` | contratos HTTP em `camelCase` e dados de entrada compartilhados pelo portal e pelo cliente |
| `toph-security` | Argon2, tokens opacos, JWT HS256, tickets, rate limit |
| `toph-releases` | leitura de canal e tokens de download |
| `toph-persistence` | schema e repositórios no SurrealDB em memória, sessões, lotes atômicos, compras concorrentes, reenvios, faixa de preços, cargos e permissões de clã, reversão de publicação, edição e exclusão de notícias se a auditoria falhar |
| `toph-simulation` | mundo `solmar`, colisão, movimento determinístico a 60 Hz e terreno |
| `toph-api` (`tests/api.rs`) | fluxo HTTP completo: cadastro, login/refresh, personagens, exclusão/restauração, servidores, tickets, releases, admin, manutenção, auditoria, memória da IA, autorização, paginação e edição de notícias por idioma |
| `toph-game` (`tests/multiplayer.rs`) | WebTransport real com certificado local + Lightyear: ticket inválido e reutilizado, movimento predito/replicado, dois clientes se vendo com progresso privado, coleta de cristal, combate PvE, loot, persistência, recusa de certificado inválido, sessões simultâneas, reinos distintos, disputa pela coleta, grupo, clã, amuleto e PvP aéreo |
| `toph-download` | canal, launcher, autenticação, `Range`, `HEAD`, rejeição de travessia e métodos inválidos |

## Cenários separados

Os [testes de carga](../../apps/game/README.md#renderização-e-carga) usam
`--ignored` e não entram na contagem da suíte regular. O teste de simulação
mede ciclos sem conexão. O de rede inclui clientes WebTransport locais e
SurrealDB em memória. Consulte os [resultados e limites](../../README.md#o-que-falta).

## Regras

- Teste novo para regra nova ou correção; sem teste, o PR não passa.
- Não use serviços externos nos testes (Turnstile e R2 são substituídos por
  fakes; o jogo usa loopback local com portas efêmeras e SurrealDB em memória).
- Não dependa de ordem entre testes: cada um cria seu próprio estado/banco em
  memória.
- Ao mexer em contrato HTTP/WebTransport, atualize `api-contracts.md` e os testes de
  `toph-protocol`.
