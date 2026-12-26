# Stack do portal

O portal em `apps/portal/` é uma aplicação **Rust 1.100.1** compilada para um
binário único (`toph-portal`). Não há Node.js, Next.js, React ou TypeScript no
runtime nem no build.

| Pacote | Versão | Papel |
|---|---|---|
| Rust | 1.100.1 | linguagem e build |
| Leptos | 0.8.23 (`ssr`) | componentes e renderização HTML no servidor |
| Axum | 0.8.9 | servidor HTTP, rotas, formulários e estáticos |
| Tokio | 1.54.2 | runtime assíncrono |
| reqwest | 0.13.5 (`rustls`) | cliente HTTP para a API Rust |
| Serde / serde_json | 1 | contratos `camelCase` e catálogos de mensagens |
| Chrono | 0.4 | datas localizadas e expiração de cookies |
| tower-http | 0.6 (`fs`) | arquivos estáticos (`public/`) |
| Catálogos pt/en/es | `messages/*.json` | textos reaproveitados do portal anterior |

O CSS é gerado localmente com o Tailwind CSS standalone 4 a partir de
`styles/site.css` e o resultado (`public/site.css`) é versionado; o build do
portal não depende de Node.

## Comandos

| Comando | O que faz |
|---|---|
| `cargo run` | sobe o portal em `TOPH_BIND_ADDR` (padrão `0.0.0.0:3000`) |
| `cargo fmt --all -- --check` | confere formatação |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | lint |
| `cargo test --workspace --locked` | testes unitários do portal |
| `cargo build --release --locked` | build de produção (`target/release/toph-portal`) |
| `tailwindcss -i styles/site.css -o public/site.css --minify` | regenera o CSS versionado |

## Decisões

- **SSR sem hidratação.** As telas são HTML renderizado por Leptos e formulários
  HTML nativos; o script geral é `public/site.js` (menu mobile, cursor jade,
  Turnstile, auto-submit do slider e confirmações). A entrada do jogo usa
  também `src/view/play.js` para selecionar e iniciar o cliente WASM.
- **Sem armazenamento de sessão no cliente.** Cookies `HttpOnly` definidos pelo
  portal; `localStorage` nunca guarda sessão.
- **Sem Cloudflare Workers/OpenNext.** O binário roda por systemd na VPS na
  porta `127.0.0.1:3000`.
- **Fontes e marca locais.** Cinzel e Crimson Pro em `public/fonts/`; assets em
  `public/media/` e `public/icons/`.
- **Dependências travadas em `Cargo.lock`.** Use `--locked` no CI/deploy.
- **Identidade visual preservada.** Tokens, classes visuais e componentes
  (brasões, prestígio, HUD, cartões jade) seguem `design-tokens.md` e a base
  CSS portada do portal anterior (`styles/site.css`).
