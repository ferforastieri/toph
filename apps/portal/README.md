# Portal do Toph

Portal oficial do Toph em **Rust**: Leptos 0.8 em modo SSR sobre Axum 0.8.
Serve as páginas públicas e do jogo, autenticação, área do jogador e painel
administrativo; pede à API um ticket de uso único e entrega o cliente Bevy Web em
`/game`.

## Requisitos

- Rust 1.100.1;
- cliente Web gerado em `public/game` (`bash ../game/build-web.sh`);
- API Rust acessível em `TOPH_API_INTERNAL_URL` (padrão `http://127.0.0.1:8080`).

## Rodar localmente

```bash
cd apps/portal
cargo run
```

Abra `http://localhost:3000`. Para dados reais, mantenha API, game server e
SurrealDB compartilhado em execução. Siga o [guia de WebTransport](../../infra/README.md#webtransport)
antes de iniciar os processos e use um navegador compatível. Para cadastro local
sem Turnstile, use o ambiente de desenvolvimento com a chave pública do portal e
o segredo da API ausentes.

Ao abrir `/pt/jogar`, o portal recebe da API a URL HTTPS do reino e o ingresso.
A conexão do navegador vai direto para o servidor de jogo por UDP. Em uma
reconexão automática, a página recarrega e solicita outro ingresso. A
[rota pública ainda precisa ser validada](../../README.md#o-que-falta).

## Configuração

| Variável | Padrão | Uso |
|---|---|---|
| `TOPH_BIND_ADDR` | `0.0.0.0:3000` | endereço de escuta |
| `TOPH_API_INTERNAL_URL` | `http://127.0.0.1:8080` | API Rust |
| `TOPH_SITE_URL` | `https://toph.vira.ia.br` | origem canônica e SEO |
| `TOPH_PORTAL_PUBLIC_DIR` | `public` | estáticos (`site.css`, mídia e `game/`) |
| `TOPH_TURNSTILE_SITE_KEY` | — | site key pública do Turnstile (fallback `NEXT_PUBLIC_TURNSTILE_SITE_KEY`) |
| `TOPH_ENVIRONMENT` | `development` | `production` ativa cookies `Secure` e ignora a impressão local |
| `TOPH_SECURE_COOKIES` | `false` | força `Secure` nos cookies |
| `GAME_CERT_DIGEST` | vazio | impressão SHA-256 do certificado local do jogo, somente fora de produção |

## Validar

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

CSS: `public/site.css` é versionado; a fonte é `styles/site.css` e pode ser
regenerada com Tailwind CSS standalone 4:

```bash
tailwindcss -i styles/site.css -o public/site.css --minify
```

Na raiz, com os serviços ativos e o cliente compilado, execute o teste local
em ambiente descartável. Ele cria uma conta e um personagem. Use `TOPH_TEST_URL`
para alterar a origem padrão `http://127.0.0.1:3000`.

```bash
uv run --with playwright python apps/portal/tests/e2e.py --out /tmp/toph-e2e
```

## Estrutura e rotas

Veja [`.claude/docs/frontend-architecture.md`](../../.claude/docs/frontend-architecture.md)
e [`.claude/docs/frontend-stack.md`](../../.claude/docs/frontend-stack.md).
