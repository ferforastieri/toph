# Arquitetura do backend

Workspace Cargo em `backend/` com bibliotecas de domínio e três serviços
binários. O SurrealDB é o único armazenamento persistente.

```
backend/
├── crates/
│   ├── domain/          contas, personagens e regras puras
│   ├── protocol/        contratos JSON (HTTP e DTOs do portal)
│   ├── security/        Argon2, tokens opacos, JWT HS256, Turnstile, rate limit
│   ├── releases/        canal de release e tokens de download
│   ├── persistence/     schema e repositórios SurrealDB
│   ├── simulation/      mundo, colisão, movimento e tipos do jogo (compartilhado com o cliente)
│   └── game-protocol/   protocolo Lightyear compartilhado entre servidor e cliente
└── services/
    ├── api/             HTTP: contas, auth, personagens, servidores, tickets, releases e admin
    ├── game/            Bevy headless + Lightyear a 60 Hz, persistência de snapshots
    └── download/        entrega de releases no R2 com Range e token curto
```

## Responsabilidades

| Camada | Papel |
|---|---|
| `domain` | entidades e regras sem dependência de rede, banco ou runtime |
| `protocol` | structs `serde` dos contratos HTTP e DTOs de personagem/ticket/reino |
| `security` | hash de senha, tokens opacos, JWT, verificação Turnstile, rate limit |
| `releases` | leitura do canal de release e assinatura/validação de tokens de download |
| `persistence` | schema e repositórios sobre SurrealDB (`surrealkv` em produção, `kv-mem` em testes) |
| `simulation` | `WorldMap` (JSON versionado), colisão, movimento determinístico a 60 Hz e tipos de protocolo |
| `game-protocol` | registro único de mensagens, canal confiável, input e componentes replicados do Lightyear |

## Serviço `api`

- Axum + Tokio; bind `TOPH_BIND_ADDR` (padrão `0.0.0.0:8080`; no CT
  `127.0.0.1:8080` pela unit systemd).
- Autoridade de escrita para contas, sessões, personagens, tickets de jogo,
  releases, administração, auditoria e memória da IA.
- Saúde em `GET /health/live` e `GET /health/ready`; rotas de negócio em
  `/v1/**` (ver `api-contracts.md`).
- Middlewares: limite de corpo 32 KB, verificação de `Origin` em mutações,
  rate limit por instância e tratamento de erros em `{ "error": "codigo" }`.
- CLI administrativa: `toph-api admin provision <conta>` e
  `toph-api admin promote <conta>` (o cadastro público nunca cria admin).
- Worker de exclusão de personagens: aplica a remoção após a carência de 7
  dias.

## Serviço `game`

- Binário Bevy headless + Lightyear 0.31, tick fixo de **60 Hz** (`TICK_RATE_HZ`,
  aceita 60 a 120).
- Expõe `TOPH_BIND_ADDR` (padrão `0.0.0.0:8081`) com `GET /health/live`,
  `GET /health/ready` e `GET /ws`. O `/ws` é um proxy WebSocket para o servidor
  Lightyear interno em `GAME_WS_BIND_ADDR` (padrão `127.0.0.1:8085`), mantendo o
  mesmo endpoint público e o mesmo caminho no Caddy/túnel.
- Autenticação: o cliente abre o WebSocket e envia `AuthRequest { ticket,
  character_id }` pelo canal confiável. O servidor valida o ticket HS256 de uso
  único emitido pela API (`POST /v1/game-tickets`), reino, manutenção, conta
  ativa, posse do personagem e consome o ticket em `ticket_use`. Em sucesso
  carrega posição e progresso do SurrealDB e responde `AuthResult::Ok`; em erro
  responde `AuthResult::Error { code }` e encerra a conexão.
- `toph-simulation` define o mundo `solmar` em
  `backend/crates/simulation/assets/worlds/solmar.json` (praça, obstáculos,
  criaturas, nós de coleta e props). A mesma colisão e `apply_player_input`
  rodam no servidor e na predição do cliente. Não existe mais `layout.txt`,
  `world.txt` nem índice Rayon.
- Movimento e estado do jogador são replicados com Lightyear: o jogador local é
  predito/reconciliado e os demais são interpolados. Criaturas, nós de coleta e
  recompensas são entidades replicadas.
- Combate PvE, coleta, loot, poções, XP/nível, mana e vida rodam no
  `FixedUpdate` a 60 Hz. O cliente envia somente `PlayerInput` (direção em 8
  eixos, sprint, atacar, habilidade, coletar, poção); o servidor valida alcance,
  cooldown, mana, morte e recompensas.
- Persistência: worker assíncrono grava mudanças de progresso e posições
  (`character_position` e `world_snapshot`) fora do tick crítico. A cada
  `PERSIST_EVERY_TICKS` (padrão 60 ticks, 1 s) as posições são enviadas; o
  progresso só é enviado quando muda. Ao desconectar, o servidor envia o estado
  final do personagem. A tabela existente usa `x` e `y`; no novo mundo `y`
  guarda a coordenada Z e `world_snapshot` registra `x` e `z`.
- Reinos criados no painel continuam usando o mesmo processo e banco. O reino
  da configuração usa as chaves antigas; outros reinos usam `realm:chave`.
- `balance` é lido do SurrealDB no momento da entrada do personagem; mudanças
  de balanceamento valem para novas entradas e o perfil inválido cai em
  `Stats::initial(classe)`.
- Uma segunda entrada simultânea do mesmo personagem retorna
  `already_playing`. Tickets inválidos, expirados, reutilizados ou de outro
  reino/servidor são rejeitados antes de criar qualquer entidade no mundo.

## Serviço `download`

- Axum; bind `TOPH_BIND_ADDR` (padrão `0.0.0.0:8082`; no CT
  `127.0.0.1:8082`).
- Rotas: `GET/HEAD /channels/alpha.json`, `GET/HEAD /releases/{sha}/launcher/...`
  (público) e `GET/HEAD /releases/{sha}/client/{caminho}` (exige
  `Authorization: Bearer` emitido pela API, vinculado à conta e ao SHA).
- Assina requisições ao R2 privado com SigV4 e repassa `Range`,
  `Content-Range`, `ETag` e `Content-Length`.
- Cache imutável para objetos versionados, rate limit por conta/SHA e bloqueio
  de travessia de caminho e métodos diferentes de `GET`/`HEAD`.

## Persistência (SurrealDB)

Tabelas principais: `account`, `session`, `character`, `ticket_use`, `realm`,
`balance`, `server_state`, `world_snapshot`, `character_position`, `ai_memory`, `news` e `audit`.
IDs de negócio são campos explícitos para evitar acoplamento à sintaxe de
record ID do SurrealDB.

- Produção: `ws://127.0.0.1:8000` no CT, banco `toph`, namespace `toph`
  (`surrealkv`).
- Testes: `kv-mem` em memória.
- `news` guarda notícias do portal por idioma. Cada publicação, edição ou
  exclusão e o respectivo evento de auditoria usam a mesma transação.
- A `ai_memory` guarda `entity_id`, `content`, `importance`, `tags` e
  `created_at`; os administradores criam e listam memórias por
  `/v1/admin/ai-memories`, e o mesmo repositório atende futuros NPCs.

## Configuração e limites

- Toda configuração vem de variáveis de ambiente; os binds ficam nas units
  systemd no CT.
- Em `TOPH_ENVIRONMENT=production` os serviços recusam chaves de
  desenvolvimento, endpoint `memory`, Turnstile vazio, endpoint de jogo sem
  `wss://` fora de localhost e download sem R2 configurado.
- Sem dependência de PostgreSQL, Redis, .NET ou Node no backend.
