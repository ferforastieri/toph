# Contratos HTTP e WebSocket

JSON em `camelCase` nos dois sentidos. Erros usam `{ "error": "codigo" }`.
Corpo máximo de 32 KB. Mutações com `Origin` de outro site são recusadas e há
rate limit por instância. Tokens de sessão são opacos (`Authorization: Bearer`);
o portal os guarda em cookies `HttpOnly`.

## API HTTP (`toph-api`, porta 8080)

### Saúde

| Método | Rota | Descrição |
|---|---|---|
| GET | `/health/live` | processo vivo |
| GET | `/health/ready` | dependências (SurrealDB) prontas |

### Contas e autenticação

| Método | Rota | Corpo / observação |
|---|---|---|
| POST | `/v1/accounts` | `{ userName, password, turnstileToken? }` → `201` com a conta |
| POST | `/v1/auth/login` | `{ userName, password }` → `{ accessToken, expiresAt, refreshToken, refreshExpiresAt, account }` |
| GET | `/v1/auth/me` | Bearer → conta atual |
| POST | `/v1/auth/refresh` | `{ refreshToken }` → nova sessão |
| POST | `/v1/auth/logout` | `{ refreshToken? }` revoga a sessão |

Conta: `userName` com 3 a 32 letras/números; senha com 10 a 200 caracteres.
`account` = `{ accountId, userName, role, status }`, com `role` `Player` ou
`Administrator` e `status` `Active` ou `Suspended`.

### Personagens (autenticado)

| Método | Rota | Observação |
|---|---|---|
| GET | `/v1/account/characters` | personagens da conta, incluindo exclusão agendada |
| POST | `/v1/account/characters` | `{ name, archetype, gender }` |
| DELETE | `/v1/account/characters/{id}` | agenda exclusão para 7 dias |
| POST | `/v1/account/characters/{id}/restore` | cancela a exclusão |

`name`: 3 a 24 letras/números; `archetype` em `warrior`, `guardian`, `thief`,
`priest`, `wizard`, `archer`, `idoll`, `magician`; `gender` `male`/`female`.
Até 4 personagens por conta.

`CharacterResponse` inclui `hpPercent` e `manaPercent` (inteiros de 0 a 100)
na API e na lista `characters` de `authenticated`. Os registros antigos sem
esses campos retornam 100; zero é válido. Só o servidor fornece os valores.
Os snapshots públicos continuam sem os indicadores privados.

### Servidores e tickets de jogo

| Método | Rota | Observação |
|---|---|---|
| GET | `/v1/game-servers` | catálogo público de reinos |
| POST | `/v1/game-tickets` | Bearer + `{ serverId }` → `{ ticket, expiresAt, server }` |

O ticket é JWT HS256 de 120 segundos, consumido uma única vez no game server.

### Releases e download

| Método | Rota | Observação |
|---|---|---|
| GET | `/v1/client-releases/windows/latest` | `{ version, totalSize, launcherUrl, publishedAt }` |
| POST | `/v1/client-releases/windows/download-session` | Bearer → `{ version, totalSize, manifestUrl, signatureUrl, filesBaseUrl, accessToken, expiresAt }` |

### Notícias públicas

`GET /v1/news?locale=pt&page=1` devolve `{ items, hasMore }`, com até três
notícias por página em ordem decrescente de `publishedAt` e depois `id`.
Idioma obrigatório (`pt`, `en` ou `es`); página começa em 1 e é opcional.
Cada item contém `id`, `publishedAt` em UTC e os campos de publicação:
`locale`, `category` (1–40 caracteres), `title` (1–140), `body` (1–4000,
texto simples) e `scene` (`aurora`, `corsaria`, `serena` ou `solmar`).
Não há notícias semeadas nem tradução automática.

### Administração (Bearer `Administrator`)

| Método | Rota | Observação |
|---|---|---|
| GET | `/v1/admin/overview` | contagens e release atual |
| POST | `/v1/admin/game-servers` | `{ name, region }` → `201` reino lógico no mesmo serviço WebSocket. Nome único, 2–40 caracteres; região 2–12. |
| GET | `/v1/admin/balance` | `{ min, max, classes }` com `initial`, `stats` e `revision` por classe. |
| PUT | `/v1/admin/balance/{class}` | `{ revision, stats, reason }` → `204`; motivo de 3 a 160 caracteres, todos os 26 inteiros nos limites, custo ≤ mana máxima; conflito de revisão → `409`. |
| POST | `/v1/admin/news` | campos de publicação → `201` com a notícia publicada |
| PUT | `/v1/admin/news/{id}` | substitui os campos, preserva data e ID → `204` ou `404` |
| DELETE | `/v1/admin/news/{id}` | exclusão definitiva → `204` ou `404` |
| GET | `/v1/admin/accounts` | lista paginada de contas |
| GET | `/v1/admin/accounts/{id}/characters` | personagens da conta |
| POST | `/v1/admin/accounts/{id}/suspend` | `{ reason }` |
| POST | `/v1/admin/accounts/{id}/restore` | reativa conta suspensa |
| DELETE | `/v1/admin/accounts/{id}/characters/{charId}` | exclusão administrativa |
| POST | `/v1/admin/accounts/{id}/characters/{charId}/restore` | restaura personagem |
| PUT | `/v1/admin/game-servers/{serverId}/maintenance` | `{ enabled, message? }` |
| GET | `/v1/admin/audit` | trilha de auditoria |
| GET | `/v1/admin/ai-memories` | lista memórias da IA |
| POST | `/v1/admin/ai-memories` | `{ entityId, content, importance?, tags? }` |

## Game server WebSocket (`toph-game`, porta 8081)

Endpoint: `ws://host:8081/ws` (produção: `wss://toph-game.vira.ia.br/ws`).
Mensagens são JSON com `type` em `snake_case` e campos em `camelCase`.

### Cliente → servidor

| `type` | Campos | Efeito |
|---|---|---|
| `authenticate` | `ticket` | valida o ticket e responde com conta e personagens |
| `enter_world` | `characterId` | valida posse, carrega posição e cria a entidade no ECS |
| `move` | `dx`, `dy` | atualiza a velocidade do personagem |
| `attack` | `target` (ID numérico), `skill` (booleano) | valida criatura do reino, alcance, obstáculos, intervalo e mana |
| `collect` | `dropId` (UUID) | coleta uma recompensa privada a até 3 m |
| `drink` | — | usa uma poção se houver vida a recuperar |
| `leave_world` | — | remove o personagem do mundo |
| `ping` | — | solicita `pong` |

### Servidor → cliente

| `type` | Campos |
|---|---|
| `authenticated` | `accountId`, `userName`, `characters` |
| `entered_world` | `serverId`, `worldId`, `characterId`, `tickRateHz`, `position`, `players` |
| `snapshot` | `tick`, `players` (cada jogador com `characterId`, `name`, `archetype`, `level`, `x`, `y`, `action`, `actionTick`) e `combat` privado |
| `pong` | `serverTime` |
| `error` | `code` |

O tick roda a 20 Hz por padrão (`TICK_RATE_HZ`). Posições e snapshots são
gravados periodicamente no SurrealDB (`PERSIST_EVERY_TICKS`).
`combat` inclui `hp`, `mana`, `stats`, `level`, `xp`, `nextXp`, `crystals`,
`potions`, `feedback`, `feedbackTick`, `mobs` e `drops`. Criaturas usam
`id`, `x`, `y`, `hp`, `maxHp`, `casting`, `strikeTick`; recompensas usam
`id`, `x`, `y`, `xp`, `crystals`, `potions`. O cliente envia só a intenção.
Uma segunda entrada simultânea do personagem retorna `already_playing`.

## Download (`toph-download`, porta 8082)

| Método | Rota | Autenticação |
|---|---|---|
| GET/HEAD | `/channels/alpha.json` | pública, cache curto |
| GET/HEAD | `/releases/{sha}/launcher/...` | pública |
| GET/HEAD | `/releases/{sha}/client/{caminho}` | Bearer emitido pela API |
| GET | `/health/live`, `/health/ready` | pública |

O proxy repassa `Range`, `Content-Range`, `ETag` e `Content-Length` do R2,
aplica cache imutável em objetos versionados e rejeita travessia de caminho e
métodos diferentes de `GET`/`HEAD`.
