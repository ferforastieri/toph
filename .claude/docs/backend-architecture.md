# Arquitetura do backend

Workspace Cargo em `backend/` com bibliotecas de domínio e três serviços
binários. O SurrealDB é o único armazenamento persistente.

```
backend/
├── crates/
│   ├── domain/        contas, personagens e regras puras
│   ├── protocol/      contratos JSON (HTTP e WebSocket)
│   ├── security/      Argon2, tokens opacos, JWT HS256, Turnstile, rate limit
│   ├── releases/      canal de release e tokens de download
│   ├── persistence/   schema e repositórios SurrealDB
│   └── simulation/    componentes e sistemas Bevy ECS + Rayon
└── services/
    ├── api/           HTTP: contas, auth, personagens, servidores, tickets, releases e admin
    ├── game/          WebSocket + simulação + persistência de snapshots
    └── download/      entrega de releases no R2 com Range e token curto
```

## Responsabilidades

| Camada | Papel |
|---|---|
| `domain` | entidades e regras sem dependência de rede, banco ou runtime |
| `protocol` | structs `serde` dos contratos HTTP e mensagens WebSocket |
| `security` | hash de senha, tokens opacos, JWT, verificação Turnstile, rate limit |
| `releases` | leitura do canal de release e assinatura/validação de tokens de download |
| `persistence` | schema e repositórios sobre SurrealDB (`surrealkv` em produção, `kv-mem` em testes) |
| `simulation` | mundo ECS: posição, velocidade, tick fixo e visibilidade paralela com Rayon |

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

- WebSocket JSON em `/ws`; handshake autentica com ticket HS256 de uso único
  emitido pela API (`POST /v1/game-tickets`), consumido em `ticket_use`.
- Valida posse do personagem, carrega a posição persistida e cria a entidade no
  mundo Bevy ECS em uma thread dedicada.
- Tick fixo de **20 Hz** (`TICK_RATE_HZ`), com `move` atualizando velocidade.
- O mundo padrão `solmar` incorpora `apps/game/client/assets/solmar/layout.txt` e
  `apps/game/client/atlas/world.txt` em `toph-simulation`. As 15 cidades e
  as estradas usam as mesmas coordenadas persistentes. O servidor indexa
  os obstáculos e trechos em células de 64 m. Posições fora da área jogável,
  de outro mundo ou dentro de obstáculos voltam à origem.
- Visibilidade por sessão calculada em paralelo com Rayon (fora do tick
  crítico e do runtime async).
- Snapshots periódicos no SurrealDB (`world_snapshot` e `character_position`);
  ao entrar, o personagem retoma a última posição salva.
- Saúde em `GET /health/live` e `GET /health/ready`.
- Os reinos criados no painel usam o mesmo processo e endereço de conexão.
  O ticket identifica o reino, que separa visibilidade e posições. O reino da
  configuração conserva as chaves antigas. Conta e personagem são compartilhados.
- `Combat` aplica uma ação por sessão a cada tick. Criaturas pertencem ao
  reino; recompensas no chão pertencem à sessão. Nível, XP, cristais, poções,
  percentuais de vida e mana pertencem ao personagem, em todos os reinos.
  O worker confirma a gravação das alterações. A simulação mantém a última
  versão pendente para repetir falhas e protege a reentrada por 30 s após
  desconectar. Uma interrupção do processo pode perder escritas pendentes.
- `balance` guarda um perfil versionado por classe. Alterações e eventos
  `balance.update` compartilham a transação. O jogo lê os perfis na partida
  do serviço, repete a consulta a cada cinco segundos e mantém os valores
  anteriores em caso de erro. Mudanças de máximos preservam proporcionalmente
  os recursos da sessão, com arredondamento inteiro.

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
