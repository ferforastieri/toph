# Segurança

## Segredos

- Chaves, senhas e tokens ficam somente em `/etc/toph/` na VPS (originais privados de root) e no ambiente protegido do GitHub; nunca no repositório, em logs, em
  chat ou em variáveis públicas `NEXT_PUBLIC_*`/`TOPH_TURNSTILE_SITE_KEY` (exceto a site key pública do
  Turnstile).
- Em produção, os serviços recusam:
  - `SURREALDB_ENDPOINT=memory`;
  - `GAME_TICKET_SIGNING_KEY` fraca/curta ou igual à de desenvolvimento;
  - `DOWNLOAD_AUTHORIZATION_SIGNING_KEY` de desenvolvimento ou fora do formato
    base64 de 32 bytes;
  - `TURNSTILE_SECRET_KEY` vazio;
  - endpoint de jogo sem HTTPS ou em loopback na API;
  - ausência de certificado, chave PEM ou diário de recuperação no jogo;
  - download sem `R2_ENDPOINT`, `R2_ACCESS_KEY_ID` ou `R2_SECRET_ACCESS_KEY`.
- O bucket R2 `toph-releases` é privado; o bucket não deve ser público nem usar
  `r2.dev`.

## Sessão e autenticação

- Senhas com Argon2.
- Tokens de sessão opacos; o banco guarda só o hash.
- Access token curto + refresh rotativo revogável; sessão de até 30 dias no
  portal, em cookies `HttpOnly`, `SameSite=Lax` e `Secure` em produção.
- O cadastro em produção usa Turnstile. O login da API recebe nome e senha.
- Rate limit por instância na API e por conta/SHA no download; corpo limitado a
  32 KB; mutações com `Origin` de outro site são recusadas.

## Tickets

- **Jogo:** JWT HS256, validade de 120 segundos, uso único registrado em
  `ticket_use`; emitido pela API somente para conta autenticada e servidor
  disponível.
- **Download:** JWT HS256 com chave base64 de 32 bytes, validade curta,
  vinculado à conta e ao SHA da release; a rota de download rejeita tokens
  inválidos e travessia de caminho.

O portal ignora `GAME_CERT_DIGEST` em produção. O navegador deve confiar
na cadeia pública do servidor de jogo. Mantenha a chave TLS e os diários
fora do repositório, com acesso restrito ao serviço. Cada processo precisa de
seu próprio [diretório de recuperação](../../infra/README.md#distribuição-de-reinos-e-recuperação).

## Superfície pública

- Nginx atende HTTPS e substitui os cabeçalhos de IP. O jogo recebe WebTransport diretamente em UDP 4433. [Validar a conexão externa](deploy.md#fluxo-de-deploy) antes do merge.
- O endpoint de saúde do jogo fica em `127.0.0.1:8081`.
- SurrealDB fica preso a `127.0.0.1:8000`.
- O painel administrativo exige conta `Administrator`; a criação de admin é só
  por CLI na VPS.
- Auditoria de ações administrativas fica na tabela `audit`.

## Resposta a incidentes

- Revogue sessões/refresh tokens e rotacione as chaves afetadas em
  `/etc/toph/toph.env` e no ambiente protegido. Gere os arquivos por serviço novamente antes de reiniciar.
- Para credenciais R2, crie um novo token no Cloudflare e remova o antigo.
- Nunca cole segredos em Issues, PRs ou conversas; use os arquivos seguros do
  cofre ou da VPS.
