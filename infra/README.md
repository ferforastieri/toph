# Infraestrutura

Execução local e operação do backend do Toph. Não há mais PostgreSQL, Redis,
Login/Lobby separados, Worker Node de download, Cloudflare Workers nem
Lightsail.

## Topologia de produção

| Endereço | Destino | Função |
|---|---|---|
| `https://toph.vira.ia.br` | `127.0.0.1:3000` | portal Rust (Leptos SSR + Axum) + BFF |
| `https://toph-api.vira.ia.br` | `127.0.0.1:8080` | API HTTP |
| `https://toph-game.vira.ia.br:4433` | UDP 4433 | WebTransport |
| `https://toph-downloads.vira.ia.br` | `127.0.0.1:8082` | entrega de releases pelo R2 privado |
| SurrealDB | Docker em `127.0.0.1:8000` | persistência única |

Destino previsto na Season Cloud. A [esteira](../.claude/docs/deploy.md) usa uma VPS Ubuntu com systemd, Nginx e um executor externo. O Gitea permanece como espelho.

## Arquivos

- `compose.yml`: pilha local (SurrealDB, api, game, download e portal);
- `systemd/`: units do banco, API, jogo, download, portal e reversão automática;
- `.env.example`: configuração do Compose local;
- `.env.production.example`: modelo do `/etc/toph/toph.env` na VPS;
- `provision-administrator.sh`: cria o primeiro administrador via CLI;
- `promote-administrator.sh`: promove uma conta existente.

## WebTransport

O registro A do jogo aponta diretamente para o IPv4 da VPS. Use certificado público, cadeia e chave PEM em `/etc/toph/tls`. Antes do merge, teste entrada e reconexão em navegador de outra rede. O listener HTTP 8081 verifica a prontidão local e não aceita sessões de jogo.

Em desenvolvimento, gere uma identidade temporária fora do repositório. No Compose, o usuário 65532 do contêiner deve conseguir ler os arquivos montados em modo somente leitura. Conceda acesso apenas à identidade do serviço. Para os processos locais, use as mesmas variáveis no terminal que inicia os serviços.

```bash
tls_dir=$(mktemp -d)
export GAME_TLS_CERT="$tls_dir/cert.pem" GAME_TLS_KEY="$tls_dir/key.pem"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes \
  -keyout "$GAME_TLS_KEY" -out "$GAME_TLS_CERT" -days 10 -subj '/CN=localhost' \
  -addext 'subjectAltName=IP:127.0.0.1,DNS:localhost'
export GAME_CERT_DIGEST=$(openssl x509 -in "$GAME_TLS_CERT" -outform DER | sha256sum | cut -d ' ' -f1)
export GAME_SERVER_LOGIN_ENDPOINT=https://127.0.0.1:4433
export GAME_TRANSPORT_ADDR=127.0.0.1:4433
```

No Compose, `TOPH_PUBLIC_GAME_URL` define o endereço do **jogo** anunciado
pela API. O contêiner já escuta em `0.0.0.0:4433` por UDP. As variáveis exportadas
acima prevalecem sobre os exemplos do arquivo de ambiente. Ao renovar o certificado,
atualize a impressão no portal e reinicie os serviços afetados.

Em produção use uma cadeia de certificados pública e configure o endereço UDP da interface apropriada. O portal ignora `GAME_CERT_DIGEST` em produção.

## Executar localmente

Após a [preparação do certificado](#webtransport), execute os comandos na raiz e no mesmo terminal.

```bash
test -f infra/.env || cp infra/.env.example infra/.env
# preencha os valores marcados como replace-with-*

docker compose \
  --env-file infra/.env \
  -f infra/compose.yml \
  up --build -d
```

Depois da inicialização, confira os serviços. Para validar o transporte, abra
`http://localhost:3000`, entre em Solmar, interrompa a conexão de teste e confira
a reconexão com o mesmo personagem. Os testes HTTP abaixo só verificam saúde.

```bash
docker compose --env-file infra/.env -f infra/compose.yml ps
curl --fail http://127.0.0.1:8080/health/ready
curl --fail http://127.0.0.1:8081/health/ready
curl --fail http://127.0.0.1:8082/health/ready
curl --fail http://127.0.0.1:3000/api/health
```

Logs e encerramento:

```bash
docker compose --env-file infra/.env -f infra/compose.yml logs -f
docker compose --env-file infra/.env -f infra/compose.yml down
```

Não use `down -v` sem intenção explícita: ele remove o volume local do
SurrealDB.

## Produção na Season Cloud

Consulte o [guia operacional](../.claude/docs/deploy.md) para provisionamento, certificados, arquivos de ambiente, aprovação por SHA, testes externos e reversão. O diretório `season/` contém os scripts de infraestrutura e os testes locais.

## Distribuição do cliente

O deploy publica os serviços Rust, o portal e o pacote Web do
[cliente Bevy/WASM](../apps/game/README.md) em `/opt/toph/portal/public/game/`.
O R2 privado atende releases. O pacote local já contém `region.json` com
tamanhos, créditos e SHA-256 dos assets. Para servir regiões pelo R2, faltam
versionamento, validação no cliente, cache por versão, acesso
temporário e recuperação de downloads interrompidos. Separar os executáveis
Windows e Linux na Steam e manter credenciais de assinatura e publicação fora
dos pacotes e do repositório.

## Distribuição de reinos e recuperação

Cada reino tem um único processo responsável. API e jogo usam o mesmo SurrealDB,
a mesma chave de ingressos, o mesmo `GAME_SERVER_ID` original e o mesmo mapa
`GAME_REALM_ROUTES`. Exemplo com IDs de reinos já cadastrados no painel

```dotenv
GAME_SERVER_LOGIN_ENDPOINT=https://principal.example.invalid
GAME_REALM_ROUTES="beta=https://oeste.example.invalid;gama=https://leste.example.invalid"
GAME_WORKER_URL=https://oeste.example.invalid
GAME_JOURNAL_DIR=/var/lib/toph-game
```

Defina `GAME_WORKER_URL` por processo. Sem essa variável, o processo atende
os reinos da URL principal, inclusive os sem rota específica. Compose usa
`TOPH_PUBLIC_GAME_URL` como URL principal. Cada endereço deve aceitar
WebTransport com certificado válido sobre HTTP/3 e UDP. Não distribua
conexões de um mesmo reino entre instâncias independentes.

Use um diretório privado persistente por processo, com permissão 0700.
O serviço systemd cria o diretório e o Compose reserva o volume game-progress.
O diário é obrigatório em produção e ao distribuir reinos. O jogo recusa
iniciar com arquivo ilegível, corrompido ou aberto por outra instância.
Preserve o volume e recupere o banco antes de reiniciar o processo original.
A recuperação aplica apenas registros da sessão proprietária que ainda
não foram superados no banco. Um novo login em outro servidor após a
expiração pode impedir recuperar o último progresso pendente no anterior.

Para mudar rotas ou reverter, coloque os reinos em manutenção, aguarde as
gravações, encerre os processos antigos, alinhe a configuração de todos e
confira a prontidão antes de reabrir. Nunca misture versões com e sem
controle de sessão. O Compose fornecido inicia uma única instância.
