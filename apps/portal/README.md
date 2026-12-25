# Portal do Toph

Portal oficial do Toph em **Rust**: Leptos 0.8 em modo SSR sobre Axum 0.8.
Serve as páginas públicas e do jogo, autenticação, área do jogador e painel
administrativo; emite o ticket de uso único e entrega o cliente Bevy Web em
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
SurrealDB em execução (veja `backend/infra/README.md`). Sem
`TOPH_TURNSTILE_SITE_KEY`, o cadastro local usa o bypass de desenvolvimento.

## Configuração

| Variável | Padrão | Uso |
|---|---|---|
| `TOPH_BIND_ADDR` | `0.0.0.0:3000` | endereço de escuta |
| `TOPH_API_INTERNAL_URL` | `http://127.0.0.1:8080` | API Rust |
| `TOPH_SITE_URL` | `https://toph.vira.ia.br` | origem canônica e SEO |
| `TOPH_PORTAL_PUBLIC_DIR` | `public` | estáticos (`site.css`, mídia e `game/`) |
| `TOPH_TURNSTILE_SITE_KEY` | — | site key pública do Turnstile (fallback `NEXT_PUBLIC_TURNSTILE_SITE_KEY`) |
| `TOPH_ENVIRONMENT` | `development` | `production` ativa cookies `Secure` e exige Turnstile |
| `TOPH_SECURE_COOKIES` | `false` | força `Secure` nos cookies |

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

Teste de ponta a ponta local (Playwright, API/game server/SurrealDB reais e
cliente Web compilado):

```bash
uv run --with playwright python apps/portal/tests/e2e.py --out /tmp/toph-e2e
```

## Estrutura e rotas

Veja [`.claude/docs/frontend-architecture.md`](../../.claude/docs/frontend-architecture.md)
e [`.claude/docs/frontend-stack.md`](../../.claude/docs/frontend-stack.md).
