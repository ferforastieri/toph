# Deploy e operação

O Toph roda no CT **100** (`toph`, `192.168.15.40`) no host Proxmox `vicio`,
com Ubuntu 24.04, 4 vCPU, 4 GB de RAM, 1 GB de swap, 40 GB de disco, IP fixo,
systemd, SurrealDB em Docker e um runner do Gitea Actions (`toph-ct100`, label
`toph`). O CI oficial fica no GitHub; o deploy é feito pelo espelho Gitea. Não
há Cloudflare Workers nem Lightsail.

## Topologia

| Endereço | Destino no CT | Função |
|---|---|---|
| `https://toph.vira.ia.br` | `127.0.0.1:3000` | portal Next.js standalone + BFF |
| `https://toph-api.vira.ia.br` | `127.0.0.1:8080` | API Rust |
| `wss://toph-game.vira.ia.br/ws` | `127.0.0.1:8081` | game server WebSocket |
| `https://toph-downloads.vira.ia.br` | `127.0.0.1:8082` | download de releases |

A entrada pública usa o túnel Cloudflare `toph`
(`72ddc040-49db-4731-85d7-80c23fc0745e`, unit `cloudflared-toph.service`) com
os quatro hostnames, sem Cloudflare Access (login próprio do portal, como
Claudemon e Mimelie). Os nomes `*.vira.ia.br` passam pelo Worker `toph-proxy`
já existente, que encaminha para os equivalentes `*.fer.tec.br` com suporte a
WebSocket. O bucket R2 privado `toph-releases` guarda os arquivos de release; a
API R2 usa credenciais S3 próprias.

## Componentes no CT

| Componente | Execução | Porta local |
|---|---|---|
| SurrealDB 4.1.1 | Docker (`surrealkv`, volume persistente) | `127.0.0.1:8000` |
| `toph-api` | systemd, `/opt/toph/bin/toph-api` | `127.0.0.1:8080` |
| `toph-game` | systemd, `/opt/toph/bin/toph-game` | `127.0.0.1:8081` |
| `toph-download` | systemd, `/opt/toph/bin/toph-download` | `127.0.0.1:8082` |
| `toph-web` | systemd, Node em `/opt/toph/portal/server.js` (`HOSTNAME=localhost` + `NODE_OPTIONS=--dns-result-order=ipv4first`) | `127.0.0.1:3000` |

Arquivos e permissões:

- app: `/opt/toph` (checkout do espelho Gitea + `bin/` + build do portal em
  `/opt/toph/portal`);
- usuário do app: `toph` (home `/var/lib/toph`, UID 107);
- ambiente: `/etc/toph/toph.env` (`root:toph`, modo 640);
- build do portal: `/etc/toph/build.env` legível pelo runner com
  `NEXT_PUBLIC_TURNSTILE_SITE_KEY`, `NEXT_PUBLIC_SITE_URL` e
  `TOPH_STANDALONE_BUILD=true`;
- `toph-web` usa `HOSTNAME=localhost` e `NODE_OPTIONS=--dns-result-order=ipv4first`:
  o Next standalone usa `HOSTNAME` como origem das rewrites internas e
  `localhost` no `request.url`; com `HOSTNAME=127.0.0.1` as rotas localizadas
  (`/en/sign-in`, `/es/iniciar-sesion`, `/pt/sem-conexao`) viram rewrite
  externa para `https://localhost:3000` e retornam 500. O `NODE_OPTIONS`
  mantém o bind em `127.0.0.1` para o túnel e o health check;
- units systemd de referência em `backend/infra/systemd/` (instaladas no CT
  como `toph-api`, `toph-game`, `toph-download` e `toph-web`);
- runner `act_runner` (`toph-ct100`) com label `toph`; o usuário `toph` pode
  rodar `/usr/local/sbin/toph-deploy`, que reinicia as quatro units e espera os
  endpoints de saúde, ou reiniciar os serviços via `sudo`;
- `cloudflared-toph` apontando os quatro hostnames para as portas locais;
- SurrealDB no container Docker `toph-surrealdb` com volume
  `toph-surrealdb-data`.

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

O runner precisa de `git-lfs`, `sha512sum` e `unzip` para exportar Solmar.
O espelho deve servir os objetos LFS em `apps/game/client/`. O script
`apps/game/install-web-tools.sh` baixa Godot 4.5.1 e os templates Web para o
usuário do runner, com verificação de SHA-512. `npm run game:export` gera a
distribuição em `public/game/` antes de empacotar o portal. A primeira execução
precisa de acesso às releases do Godot no GitHub. Use `WORLD_ID=solmar` ou
omita a variável para aplicar o novo padrão. Antes de migrar de outro mundo,
faça backup das posições: ao entrar em Solmar a posição anterior é substituída
no próximo snapshot do personagem. Remova limites antigos de 128 m:
os padrões `WORLD_HALF_WIDTH=5400` e `WORLD_HALF_HEIGHT=3000` cobrem as
15 cidades. Publique jogo e portal com a mesma versão das duas plantas.

1. Um push/merge em `main` dispara o CI no GitHub (`.github/workflows/ci.yml`).
2. O espelho Gitea `fernando/toph` sincroniza e dispara
   `.gitea/workflows/deploy.yml` no runner `toph`.
3. O workflow atualiza `/opt/toph`, espera o check-run `validate` do mesmo SHA
   ficar verde, compila os três binários Rust em release, instala em
   `/opt/toph/bin/`, gera o portal standalone, publica em `/opt/toph/portal`
   (troca atômica de diretório), chama `/usr/local/sbin/toph-deploy` para
   reiniciar as quatro units e confere os health checks locais.
4. Se o health check falhar, o workflow volta ao SHA anterior, recompila,
   reinstala binários e portal e reinicia (rollback automático).

O deploy usa `CARGO_PROFILE_RELEASE_DEBUG=0` e `CARGO_BUILD_JOBS=2` por padrão
para limitar memória no CT. O espelho Gitea `fernando/toph` é sincronizado a
partir de `ferforastieri/toph` no GitHub.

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

O host faz `vzdump` diário às 04:30 do CT 100 (backup completo do container,
incluindo o volume do SurrealDB e `/etc/toph`). Não há backup separado de banco
no CT.

## Observabilidade

Saúde verificável por HTTP:

- `https://toph.vira.ia.br/api/health`
- `https://toph-api.vira.ia.br/health/ready`
- `https://toph-game.vira.ia.br/health/ready`
- `https://toph-downloads.vira.ia.br/health/ready`

Logs dos serviços via `journalctl`; logs do SurrealDB via `docker logs`.
