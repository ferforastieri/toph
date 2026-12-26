# Publicação na Season Cloud

O alvo do piloto é uma [VPS KVM](https://seasoncloud.com.br/vps) dedicada com
Ubuntu 24.04 x86-64, IPv4 público e systemd. Este guia descreve a instalação
prevista. A CI não contrata a VPS, não muda o DNS e não depende do servidor
residencial. O Gitea fica apenas como espelho.

## Topologia

| Nome | Entrada | Destino |
|---|---|---|
| toph.vira.ia.br | HTTPS 443 | Nginx → portal e jogo Web em 127.0.0.1:3000 |
| toph-api.vira.ia.br | HTTPS 443 | Nginx → API em 127.0.0.1:8080 |
| toph-downloads.vira.ia.br | HTTPS 443 | Nginx → download em 127.0.0.1:8082 |
| toph-game.vira.ia.br | WebTransport sobre HTTP/3 | UDP 4433 direto no jogo |
| Somente local | HTTP | jogo em 127.0.0.1:8081 e banco em 127.0.0.1:8000 |

Confirmar os nomes com o responsável pela zona. O launcher já aponta para o
portal desse domínio. Para mudar os nomes, alinhar o launcher, a configuração,
a emissão de certificados, o Nginx, o teste externo e o cadastro no Turnstile.

Criar [registros A](https://seasoncloud.com.br/blog/como-apontar-dominio-para-vps)
sem proxy, sem túnel e sem regras do Worker antigo. Não anunciar AAAA até
validar IPv6. Confirmar a passagem de QUIC com o provedor e liberar UDP 4433
e TCP 443 na borda. A proteção [DDoS da VPS](https://seasoncloud.com.br/vps/servidor-de-jogos)
não comprova que uma sessão WebTransport funciona. Liberar SSH somente para
os IPv4 fixos da administração e do executor. Conferir de fora que as portas
internas continuam fechadas. O Nginx sobrescreve os cabeçalhos de IP usados
pelo limitador de requisições. Esse desenho pressupõe acesso direto à VPS.

## Variáveis de produção

Na VPS limpa, usar uma cópia revisada de `infra/` pertencente a root. Depois
da autorização para preparar a máquina, na raiz dessa cópia do repositório,
inicializar uma única vez como root.

```bash
install -d -m 0711 /etc/toph
python3 -I infra/season/configure.py init
```

O inicializador recusa sobrescrever `/etc/toph/toph.env` e gera valores
aleatórios independentes para banco, ingressos e downloads. Completar os
campos `replace-with-` do [modelo](../../infra/.env.production.example) pelo
cofre. Usar o endereço S3 da conta R2 sem barra final, acesso de leitura ao
bucket privado `toph-releases` e ambas as chaves do Turnstile. Manter
`channels/alpha.json` válido no bucket. Este fluxo lê o canal de distribuição
existente e não publica objetos no R2.

- `/etc/toph/toph.env` e `/etc/toph/cloudflare.ini` pertencem a root, modo 0600.
  Usar o [formato do Certbot](https://certbot-dns-cloudflare.readthedocs.io/en/stable/)
  com token próprio de edição DNS limitado à zona de emissão.
- `/etc/toph/deploy.pub` recebe uma chave pública Ed25519 dedicada, uma linha.
  A privada existe apenas no ambiente protegido de publicação.
- O provisionamento gera arquivos de ambiente por serviço. Somente a API
  precisa do arquivo `api.env` também legível pelo grupo `toph` para os comandos
  administrativos. A chave pública do Turnstile entra no portal em execução.
- `GAME_SERVER_LOGIN_ENDPOINT=https://toph-game.vira.ia.br:4433`,
  `GAME_TRANSPORT_ADDR=0.0.0.0:4433` e `GAME_JOURNAL_DIR=/var/lib/toph-game`.
  A [unit do jogo](../../infra/systemd/toph-game.service) reserva um diário
  privado, modo 0700. Este perfil cobre um processo. Não adicionar rotas
  extras sem adaptar a validação e [isolar os diários](../../infra/README.md#distribuição-de-reinos-e-recuperação).

## Provisionamento

Confirmar acesso ao console de recuperação e SSH por chave na porta 22.
Definir `ADMIN_IP` com o IPv4 de origem da sessão, `RUNNER_IP` com a saída
fixa do executor externo e `ACME_EMAIL` com o contato de operação.
Conferir as regras já existentes do UFW. O script adiciona regras e ativa o
firewall, sem limpar autorizações antigas. Em janela autorizada de manutenção,
como root, executar `bash infra/season/provision.sh`. Não executar no runner.

O [provisionador](../../infra/season/provision.sh) instala as units e os
usuários, Nginx, Certbot DNS-01 e Docker. O SurrealDB 4.1.1 usa imagem fixada
por digest para linux/amd64, usuário sem privilégios, rede do host com bind
exclusivo em loopback e SurrealKV em `/var/lib/toph-db`. Na retomada de um
banco existente, conferir credenciais e integridade em cópia isolada antes
de ativar. Trocar a senha no arquivo não altera a senha já gravada no banco.

O Certbot emite certificados separados para os sites e o jogo. Seu hook
verifica hostname, validade, cadeia e par de chaves, troca o link
`/etc/toph/tls` para o novo conjunto de PEMs e reinicia o jogo ativo. Isso
interrompe sessões. Coordenar renovações com manutenção, monitorar expiração,
testar `certbot renew --dry-run` e refazer a prova externa após a troca.
Verificar `certbot.timer` e `toph-rollback.timer`. Para alterações em units,
scripts instalados e segredos, provisionar novamente em manutenção, reiniciar
os serviços afetados e conferir a configuração antes de liberar a esteira.
A publicação regular só substitui binários e arquivos públicos.

## Fluxo de deploy

1. Em GitHub Actions, configurar [ambiente protegido](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments)
   `season-production` exclusivamente para a branch `main`. Exigir revisão
   por Fernando e bloquear desvios. Se a proteção não estiver disponível,
   deixar as credenciais fora da esteira. Usar executor Linux efêmero externo
   à VPS e à residência, com Python 3.12, venv, dependências do Chromium,
   SSH e saída IPv4 fixa. Restringir o grupo ao workflow confiável na main.
   A etiqueta padrão é `season-egress`, ajustável pela variável de repositório
   `SEASON_RUNNER`.
2. No ambiente, definir `SEASON_IPV4` e os secrets `SEASON_SSH_KEY` e
   `SEASON_KNOWN_HOSTS`. Conferir a chave de host pelo console do provedor e
   usar a linha de known_hosts para o IPv4. O SSH só aceita o receptor
   instalado por root, sem shell livre, redirecionamento ou sudo genérico.
3. Antes de uma atualização, colocar todos os reinos em manutenção, aguardar
   o fim das sessões e das gravações e validar backup externo. O receptor
   recusa reinos ainda disponíveis. A primeira instalação deve ficar em
   acesso controlado até validar o piloto. O arranque da API e do jogo aplica
   o esquema. Avaliar compatibilidade com a versão anterior antes de autorizar.
4. Somente com autorização de publicação, definir no **repositório**
   `SEASON_APPROVED_SHA` com os 40 caracteres do commit atual da main.
   Disparar [CI](../../.github/workflows/ci.yml) em `main` com `production`
   marcado. PR, push e execução comum não publicam. Limpar a variável após
   a execução. Não interpretar um job pulado como publicação bem-sucedida.
5. `validate` empacota os quatro binários, portal, Solmar e launcher aprovados
   na mesma execução. O executor confirma a ponta da main e envia o pacote
   por SSH. A VPS verifica configuração, TLS, espaço, banco, diário, SHA-256,
   caminhos e revisão. Ela para os serviços, troca `/opt/toph` por um link
   para a nova pasta em `/srv/toph` e inicia as quatro units.
6. Verificar `/health/ready` em 8080, 8081 e 8082 e `/api/health` em 3000.
   O [teste externo](../../infra/season/probe.py) confere DNS, HTTPS,
   revisão, WASM, launcher, endpoint da API e canal R2. Abre duas conexões
   WebTransport no Chromium com confiança pública, aguardando
   [ready](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport/ready).
   O executor confere a main novamente e confirma a publicação por SSH.
7. Com conta de teste e acesso controlado, conferir cadastro com Turnstile,
   entrada em Solmar, movimento e reconexão com novo ingresso e mesmo progresso.
   Só então reabrir ao público. Nunca registrar ingressos, cookies ou senhas.

## Falhas e recuperação

Falha local ou externa reverte o link e testa a prontidão anterior. Se o
executor desaparecer, a VPS revê a transação a cada 30 segundos e tenta a
reversão após cinco minutos sem confirmação. Na primeira publicação sem
versão anterior, os serviços ficam parados. Se a reversão falhar, preservar
`/srv/toph/pending` e investigar antes de novas tentativas. Verificar
`journalctl -u toph-rollback -u toph-game -u toph-api -u toph-download -u toph-web -u toph-db`.
Monitorar espaço e conservar a versão anterior até concluir a revisão.

A reversão automática não altera o banco, o diário, a configuração de
produção nem as units. Em mudança incompatível, manter a manutenção e
coordenar restauração autorizada do conjunto compatível. Antes do piloto,
definir retenção, backup cifrado fora da VPS e testar recuperação do banco e
dos diários consistentes. O backup residencial anterior não cobre a VPS.

### Administrador

Usar `sudo bash infra/provision-administrator.sh NOME` ou
`sudo bash infra/promote-administrator.sh NOME` na VPS. O cadastro público
nunca cria administrador.
