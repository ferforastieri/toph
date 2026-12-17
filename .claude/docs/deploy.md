# Deploy e operação

O Toph roda em um CT Linux dedicado no host Proxmox, com systemd, SurrealDB em
Docker e um runner do Gitea Actions. O CI oficial fica no GitHub; o deploy é
feito pelo espelho Gitea. Não há Cloudflare Workers nem Lightsail.

## Topologia

| Endereço | Destino no CT | Função |
|---|---|---|
| `https://toph.vira.ia.br` | `127.0.0.1:3000` | portal Next.js standalone + BFF |
| `https://toph-api.vira.ia.br` | `127.0.0.1:8080` | API Rust |
| `wss://toph-game.vira.ia.br/ws` | `127.0.0.1:8081` | game server WebSocket |
| `https://toph-downloads.vira.ia.br` | `127.0.0.1:8082` | download de releases |

A entrada pública usa um túnel Cloudflare (`cloudflared-toph`) com os quatro
hostnames, sem Cloudflare Access (login próprio do portal, como Claudemon e
Mimelie). O bucket R2 privado `toph-releases` guarda os arquivos de release; a
API R2 usa credenciais S3 próprias.

## Componentes no CT

| Componente | Execução | Porta local |
|---|---|---|
| SurrealDB 4.1.1 | Docker (`surrealkv`, volume persistente) | `127.0.0.1:8000` |
| `toph-api` | systemd, `/opt/toph/bin/toph-api` | `127.0.0.1:8080` |
| `toph-game` | systemd, `/opt/toph/bin/toph-game` | `127.0.0.1:8081` |
| `toph-download` | systemd, `/opt/toph/bin/toph-download` | `127.0.0.1:8082` |
| `toph-web` | systemd, Node em `/opt/toph/apps/portal/web/.next/standalone` | `127.0.0.1:3000` |

Arquivos e permissões:

- app: `/opt/toph` (checkout do espelho Gitea + `bin/` + build do portal);
- usuário do app: `toph` (home `/var/lib/toph`);
- ambiente: `/etc/toph/toph.env` (`root:toph`, modo 640);
- build do portal: `/etc/toph/build.env` legível pelo runner com
  `NEXT_PUBLIC_TURNSTILE_SITE_KEY` e `NEXT_PUBLIC_SITE_URL`;
- units systemd de referência em `backend/infra/systemd/`;
- runner `act_runner` com label `toph`, com `sudo` sem senha para
  `systemctl restart toph-api toph-game toph-download toph-web`;
- `cloudflared-toph` apontando os quatro hostnames para as portas locais.

## Variáveis de produção

Modelo comentado em `backend/infra/.env.production.example`. Valores reais só
em `/etc/toph/toph.env` (nunca no repositório, chat ou logs):

- `TOPH_ENVIRONMENT=production`
- `SURREALDB_ENDPOINT=ws://127.0.0.1:8000`, `SURREALDB_NAMESPACE=toph`,
  `SURREALDB_DATABASE=toph`, `SURREALDB_USERNAME`, `SURREALDB_PASSWORD`
- `GAME_TICKET_SIGNING_KEY` (mínimo 32 caracteres), `DOWNLOAD_AUTHORIZATION_SIGNING_KEY`
  (base64 de 32 bytes)
- `TURNSTILE_SECRET_KEY`, `NEXT_PUBLIC_TURNSTILE_SITE_KEY`
- `ALLOWED_ORIGINS=https://toph.vira.ia.br`
- `CLIENT_RELEASE_CHANNEL_URL=http://127.0.0.1:8082/channels/alpha.json`
- `GAME_SERVER_ID=toph-alpha`, `GAME_SERVER_NAME=Toph Alpha`,
  `GAME_SERVER_REGION=BR`,
  `GAME_SERVER_LOGIN_ENDPOINT=wss://toph-game.vira.ia.br/ws`
- `R2_ENDPOINT`, `R2_BUCKET=toph-releases`, `R2_REGION=auto`,
  `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`
- `TOPH_API_INTERNAL_URL=http://127.0.0.1:8080`, `NEXT_PUBLIC_SITE_URL=https://toph.vira.ia.br`

Os binds (`TOPH_BIND_ADDR`) são definidos por unit (`Environment=`), não no
arquivo compartilhado.

## Fluxo de deploy

1. Um push/merge em `main` dispara o CI no GitHub (`.github/workflows/ci.yml`).
2. O espelho Gitea `fernando/toph` sincroniza e dispara
   `.gitea/workflows/deploy.yml` no runner `toph`.
3. O workflow atualiza `/opt/toph`, espera o check-run `validate` do mesmo SHA
   ficar verde, compila os três binários Rust em release, instala em
   `/opt/toph/bin/`, gera o portal standalone, reinicia as quatro units e roda
   health checks locais.
4. Se o health check falhar, o workflow volta ao SHA anterior, recompila e
   reinicia (rollback automático).

Para uma primeira implantação manual no CT (após copiar os arquivos
`backend/infra/systemd/*.service` para `/etc/systemd/system/`):

```bash
systemctl daemon-reload
systemctl enable --now toph-api toph-game toph-download toph-web
curl -fsS http://127.0.0.1:8080/health/ready
curl -fsS http://127.0.0.1:8081/health/ready
curl -fsS http://127.0.0.1:8082/health/ready
curl -fsS http://127.0.0.1:3000/api/health
```

## Operação

```bash
journalctl -u toph-api -u toph-game -u toph-download -u toph-web -f
systemctl status toph-api toph-game toph-download toph-web
docker ps --filter name=surrealdb
```

### Administrador

No CT, via CLI (`backend/infra/provision-administrator.sh` e
`promote-administrator.sh`):

```bash
sudo ./provision-administrator.sh NOME_DA_CONTA
sudo bash ./promote-administrator.sh NOME_DA_CONTA
```

O cadastro público nunca cria administrador.

### Backups

O host faz `vzdump` diário do CT (backup completo do container, incluindo o
volume do SurrealDB e `/etc/toph`). Não há backup separado de banco no CT.

## Observabilidade

Saúde verificável por HTTP:

- `https://toph.vira.ia.br/api/health`
- `https://toph-api.vira.ia.br/health/ready`
- `https://toph-game.vira.ia.br/health/ready`
- `https://toph-downloads.vira.ia.br/health/ready`

Logs dos serviços via `journalctl`; logs do SurrealDB via `docker logs`.
