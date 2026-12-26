# Contratos HTTP e WebTransport

Nas rotas HTTP, JSON em `camelCase` nos dois sentidos. Erros usam `{ "error": "codigo" }`.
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
`priest`, `wizard`, `archer`, `idoll`, `magician`, `soldier`; `gender` `male`/`female`.
Até 4 personagens por conta.

A API devolve `hpPercent` e `manaPercent` em `CharacterResponse` (0 a 100).
O portal repassa os percentuais no objeto de entrada. No jogo, `AuthSuccess`
e `PlayerVitals` trazem os valores atuais e máximos. XP, cristais e poções
chegam somente ao dono em `GameEvent::Progress`.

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
| POST | `/v1/admin/game-servers` | `{ name, region }` → `201` reino lógico com rota WebTransport configurável. Nome único, 2–40 caracteres; região 2–12. |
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

## Game server

`GAME_SERVER_LOGIN_ENDPOINT` é a URL HTTPS padrão do WebTransport. A API usa a rota específica de `GAME_REALM_ROUTES` quando configurada. O processo de destino confere o reino antes de consumir o ingresso. O cliente envia o ingresso somente depois de estabelecer a sessão. O canal HTTP em 8081 serve apenas `GET /health/live` e `GET /health/ready`. A prontidão exige transporte aberto e banco acessível. A entrada em jogo requer um navegador com WebTransport em contexto seguro. O portal em desenvolvimento pode fornecer `certificateDigest` com a impressão SHA-256 do certificado local. Em produção a confiança é do navegador.

O tempo real usa **Lightyear 0.31** com serialização binária `postcard` em
canais confiáveis/ordenados e inputs nativos preditos. Não há JSON no tráfego de
jogo. O tick é fixo em **60 Hz** (`TICK_RATE_HZ` deve ser 60).

### Mensagens da aplicação (canal confiável `GameChannel`)

| Direção | Mensagem | Campos | Efeito |
|---|---|---|---|
| cliente → servidor | `AuthRequest` | `ticket`, `character_id` | valida ticket HS256 de uso único, reino, manutenção e personagem |
| servidor → cliente | `AuthResult::Ok(AuthSuccess)` | `character_id`, `name`, `archetype`, `world_id`, `world_name`, `server_time_tick`, `tick_rate_hz`, `position { x, z, altitude, mounted }`, `level`, `hp`, `max_hp`, `mana`, `max_mana` | entrada no mundo |
| servidor → cliente | `AuthResult::Error { code }` | `invalid_game_ticket`, `ticket_already_used`, `account_unavailable`, `character_not_found`, `character_pending_deletion`, `server_unavailable`, `already_playing`, `invalid_class`, `internal_error` | rejeita e encerra |
| cliente → servidor | `TownRequest` | `Browse`, `List`, `Buy`, `Cancel`, `Collect`, `ToggleCharm`, `FoundClan`, `LeaveClan`, `Invite`, `Accept`, `LeaveParty`, `ClanPage`, `ManageClan` | solicita operações de mercado, equipamento, clã e grupo |
| servidor → cliente | `GameEvent::Town` | `sheet`, `message`, `offers`, `band`, `clan`, `rank`, `peers`, `roster_page`, `charm`, `earned` | ficha e ofertas permitidas para o solicitante |
| servidor → cliente | `GameEvent::Party` | `members`, `invitation` | atualiza os nomes do grupo e o convite de cada destinatário |
| servidor → cliente | `GameEvent::Timing` | `hz`, `peak_us` | frequência medida e maior tempo de simulação na janela de um segundo |
| servidor → cliente | `GameEvent::Progress` | `character_id`, `progress { xp, xp_next, crystals, potions }` | somente o dono, na entrada e em mudanças |
| servidor → cliente | `GameEvent::Notice { text, tone }` | `tone`: `info`, `loot`, `combat`, `error` | avisos e feedback de combate/coleta |

A definição binária fica em [messages.rs](../../shared/game-protocol/src/messages.rs).
A ficha inclui o efeito da habilidade, cura por poção e defesa concedida pelo
amuleto. `ClanPage` usa páginas a partir de zero com até cinco outros membros.
`ManageClan` identifica o clã, o personagem e a ação. O banco verifica o
cargo atual até no aceite do convite. Promoção, rebaixamento e transferência
são exclusivos da liderança. A remoção por oficial só vale para membros
comuns. O servidor responde apenas à conexão solicitante. Distribua cliente e
servidor juntos, com a versão 5 nas URLs do JavaScript e do WASM.

Em `List`, o preço é em cristais por poção. Se houver destinatário, o servidor
confere o clã e a faixa na oferta e na compra. Consulte as
[regras de Solmar](game-design.md).

### Input (`PlayerInput`, nativo do Lightyear)

| Campo | Tipo | Uso |
|---|---|---|
| `x`, `z` | `i8` em {-1, 0, 1} | direção em espaço de mundo, quantizada em 8 eixos a partir da câmera |
| `sprint` | `bool` | correr |
| `mount` | `bool` | solicitar montaria a partir do nível 10 |
| `climb` | `i8` limitado a −1, 0 ou 1 | descer, manter altitude ou subir em montaria a partir do nível 20 |
| `pvp`, `hostile` | `bool` | atacar jogador e indicar modo hostil. O servidor valida a área protegida e o direito de revidar |
| `attack`, `skill`, `interact`, `drink` | `bool` | ações de um tick, validadas no servidor |

### Componentes replicados

| Componente | Campos principais | Replicação |
|---|---|---|
| `Position` | `x`, `z`, `altitude`, `mounted` | predito para o jogador local, interpolado para os demais |
| `PlayerIdentity` | `character_id`, `name`, `archetype` | jogadores na área de interesse do mesmo reino |
| `PlayerVitals` | `level`, `hp`, `max_hp`, `mana`, `max_mana`, `alive` | jogadores na área de interesse do mesmo reino |
| `PlayerAction` | `kind` (`None`, `Attack`, `Skill`, `Hit`, `Die`, `Collect`, `Drink`, `LevelUp`), `seq` | jogadores na área de interesse do mesmo reino |
| `MobInfo` / `MobHealth` | tipo (`Sombra`), nível, `hp`, `max_hp`, `alive` | criaturas da região |
| `NodeInfo` / `NodeReady` | índice, tipo (`Crystal`, `Herb`), disponível | nós de coleta |
| `LootInfo` | `xp`, `crystals`, `potions` | apenas o dono da recompensa |

O servidor enfileira posição e progresso a cada `PERSIST_EVERY_TICKS`
(padrão 60 ciclos, intervalo de 1 a 180). A gravação é assíncrona e só é
confirmada após a resposta do banco. Veja [recuperação](architecture.md#rede-e-persistência). O servidor é autoritativo para movimento, combate, coleta e
recompensas; o cliente só envia intenção.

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
