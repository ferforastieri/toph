# Deploy e operação

O Toph roda no CT **100** (`toph`, `192.168.15.40`) no host Proxmox `vicio`,
com Ubuntu 24.04, 4 vCPU, 4 GB de RAM, 1 GB de swap, 40 GB de disco, IP fixo,
systemd, SurrealDB em Docker e um runner do Gitea Actions (`toph-ct100`, label
`toph`). O CI oficial fica no GitHub; o deploy é feito pelo espelho Gitea. Não
há Cloudflare Workers nem Lightsail, nem Node.js/Next.js ou Godot no build.

## Topologia

| Endereço | Destino no CT | Função |
|---|---|---|
| `https://toph.vira.ia.br` | `127.0.0.1:3000` | portal Rust (Leptos SSR + Axum) + BFF + jogo WASM |
| `https://toph-api.vira.ia.br` | `127.0.0.1:8080` | API Rust |
| `GAME_SERVER_LOGIN_ENDPOINT` (a definir) | UDP 4433 configurável | WebTransport |
| `https://toph-downloads.vira.ia.br` | `127.0.0.1:8082` | download de releases |

A entrada pública usa o túnel Cloudflare `toph`
(`72ddc040-49db-4731-85d7-80c23fc0745e`, unit `cloudflared-toph.service`) com
os hostnames HTTP e login próprio do portal. Os nomes `*.vira.ia.br` passam pelo Worker `toph-proxy`
já existente, que encaminha para os equivalentes `*.fer.tec.br` para tráfego HTTP. A rota de jogo exige validação independente de HTTP/3 sobre UDP antes do merge. O bucket R2 privado `toph-releases` guarda os arquivos de release; a
API R2 usa credenciais S3 próprias.

## Componentes no CT

| Componente | Execução | Porta local |
|---|---|---|
| SurrealDB 4.1.1 | Docker (`surrealkv`, volume persistente) | `127.0.0.1:8000` |
| `toph-api` | systemd, `/opt/toph/bin/toph-api` | `127.0.0.1:8080` |
| `toph-game` | systemd, `/opt/toph/bin/toph-game` | saúde HTTP em `127.0.0.1:8081` e jogo por UDP em `GAME_TRANSPORT_ADDR` |
| `toph-download` | systemd, `/opt/toph/bin/toph-download` | `127.0.0.1:8082` |
| `toph-web` | systemd, `/opt/toph/bin/toph-portal` (portal Rust) | `127.0.0.1:3000` |

Arquivos e permissões:

- app: `/opt/toph` (checkout do espelho Gitea + `bin/` + estáticos do portal em
  `/opt/toph/portal/public`, incluindo `game/` gerado pelo build);
- usuário do app: `toph` (home `/var/lib/toph`, UID 107);
- ambiente: `/etc/toph/toph.env` (`root:toph`, modo 640);
- units systemd de referência em `infra/systemd/` (instaladas no CT
  como `toph-api`, `toph-game`, `toph-download` e `toph-web`);
- a unit `toph-web.service` do portal Rust usa
  `Environment=TOPH_BIND_ADDR=127.0.0.1:3000`,
  `Environment=TOPH_PORTAL_PUBLIC_DIR=/opt/toph/portal/public` e
  `ExecStart=/opt/toph/bin/toph-portal`. **Antes do primeiro deploy da migração
  Rust, instale a nova unit no CT** e rode `systemctl daemon-reload`; o
  workflow tenta sincronizá-la, mas pode não ter permissão de `sudo install`;
- runner `act_runner` (`toph-ct100`) com label `toph`; o usuário `toph` pode
  rodar `/usr/local/sbin/toph-deploy`, que reinicia as quatro units e espera os
  endpoints de saúde, ou reiniciar os serviços via `sudo`;
- `cloudflared-toph` apontando os quatro hostnames para as portas locais;
- SurrealDB no container Docker `toph-surrealdb` com volume
  `toph-surrealdb-data`.

## Variáveis de produção

Modelo comentado em `infra/.env.production.example`. Valores reais só
em `/etc/toph/toph.env` (nunca no repositório, chat ou logs):

- `TOPH_ENVIRONMENT=production`
- `SURREALDB_ENDPOINT=ws://127.0.0.1:8000`, `SURREALDB_NAMESPACE=toph`,
  `SURREALDB_DATABASE=toph`, `SURREALDB_USERNAME`, `SURREALDB_PASSWORD`
- `GAME_TICKET_SIGNING_KEY` (mínimo 32 caracteres), `DOWNLOAD_AUTHORIZATION_SIGNING_KEY`
  (base64 de 32 bytes)
- `TURNSTILE_SECRET_KEY`, `TOPH_TURNSTILE_SITE_KEY` (ou o nome legado
  `NEXT_PUBLIC_TURNSTILE_SITE_KEY`, aceito pelo portal)
- `ALLOWED_ORIGINS=https://toph.vira.ia.br`
- `CLIENT_RELEASE_CHANNEL_URL=http://127.0.0.1:8082/channels/alpha.json`
- `GAME_SERVER_ID=toph-alpha`, `GAME_SERVER_NAME=Toph Alpha`,
  `GAME_SERVER_REGION=BR`,
  `GAME_SERVER_LOGIN_ENDPOINT=https://game.example.invalid` (substituir pelo endereço público)
- `GAME_TRANSPORT_ADDR` para a interface UDP do jogo, `GAME_TLS_CERT` e
  `GAME_TLS_KEY` para a cadeia PEM e a chave privada legíveis pelo serviço.
  Validar entrada e reconexão de fora da rede antes do merge. Na reversão,
  restaurar o endpoint anterior junto com os binários e o portal anteriores.
- `GAME_JOURNAL_DIR=/var/lib/toph-game` por instância. O servidor exige
  diretório persistente em produção. Conferir a [unit do jogo](../../infra/systemd/toph-game.service)
  e as permissões do diretório (0700, usuário do serviço) antes do merge.
  O workflow sincroniza apenas a unit do portal.
- Para separar reinos, configurar `GAME_REALM_ROUTES` na API e nos servidores
  e `GAME_WORKER_URL` por processo conforme o [guia de recuperação](../../infra/README.md#distribuição-de-reinos-e-recuperação).
- `R2_ENDPOINT`, `R2_BUCKET=toph-releases`, `R2_REGION=auto`,
  `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`
- `TOPH_API_INTERNAL_URL=http://127.0.0.1:8080`, `TOPH_SITE_URL=https://toph.vira.ia.br`

Os binds (`TOPH_BIND_ADDR`) são definidos por unit (`Environment=`), não no
arquivo compartilhado.

## Fluxo de deploy

O runner precisa de `cargo`, `rustc`, Python 3.11+, `tar`, `unzip`, `sha512sum` e
`curl` (não há mais Git LFS no jogo). O alvo `wasm32-unknown-unknown` e o Trunk 0.22.3 são
verificados ou instalados no próprio workflow quando ausentes. `apps/game/build-web.sh`
compila o cliente Bevy e copia o pacote Web para `apps/portal/public/game/`
(fora do Git); `apps/launcher/build.sh` gera o `TophLauncher.exe` no mesmo
destino. O portal Rust é compilado em release (`toph-portal`) e publicado em
`/opt/toph/bin/`, com os estáticos em `/opt/toph/portal/public/`.

Use `WORLD_ID=solmar` ou omita a variável para aplicar o padrão. O mundo piloto
é definido em `shared/simulation/assets/worlds/solmar.json` e
compartilhado pelo servidor e pelo cliente; publique jogo e portal com a mesma
versão do mundo.

1. Um push/merge em `main` dispara o CI no GitHub (`.github/workflows/ci.yml`).
2. O espelho Gitea `fernando/toph` sincroniza e dispara
   `.gitea/workflows/deploy.yml` no runner `toph`.
3. O workflow atualiza `/opt/toph`, espera o check-run `validate` do mesmo SHA
   ficar verde, compila `toph-api`, `toph-game`, `toph-download` e
   `toph-portal` em release, instala os binários em `/opt/toph/bin/`, gera o
   pacote Web do jogo e o launcher, troca `/opt/toph/portal` (diretório com
   `public/`), sincroniza `toph-web.service`, chama `/usr/local/sbin/toph-deploy`
   e confere os health checks locais.
4. Em caso de falha após o início da atualização, se havia uma instalação
   ativa e um SHA anterior distinto, o workflow tenta recompilar e restaurar
   a versão anterior. A reversão automática não restaura a configuração externa,
   o banco ou os diários.

Para reverter uma mudança de protocolo, suspenda entradas e aguarde a conclusão
das gravações. Preserve o banco e os diários. Restaure em conjunto a configuração,
as units e versões compatíveis da API, portal, cliente e jogo. Confira as sessões,
os saldos, a entrada e a reconexão antes de liberar os reinos.

O deploy usa `CARGO_PROFILE_RELEASE_DEBUG=0` e `CARGO_BUILD_JOBS=2` por padrão
para limitar memória no CT. O espelho Gitea `fernando/toph` é sincronizado a
partir de `ferforastieri/toph` no GitHub.

Para uma primeira implantação manual no CT (após copiar os arquivos
`infra/systemd/*.service` para `/etc/systemd/system/`):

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

No CT, via CLI (`infra/provision-administrator.sh` e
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
- `http://127.0.0.1:8081/health/ready` no CT para o jogo
- `https://toph-downloads.vira.ia.br/health/ready`

A prontidão local verifica o banco e a abertura do transporte. Para validar a
rota pública, entre em Solmar por um navegador externo, interrompa a conexão e
confirme a volta com um novo ingresso e o mesmo progresso. Não registre ingressos,
cookies nem o objeto de entrada da página.

Logs dos serviços via `journalctl`; logs do SurrealDB via `docker logs`.
