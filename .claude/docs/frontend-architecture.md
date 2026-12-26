# Arquitetura do portal

Portal em **Rust** com **Leptos 0.8 em modo SSR** e **Axum 0.8** em
`apps/portal/`. Sem hidratação, sem JavaScript de framework e sem Node no
runtime ou no build: as páginas são HTML server-side com formulários nativos e
um script de melhorias progressivas (`public/site.js`). A página do jogo
também carrega um módulo de inicialização (`src/view/play.js`). O locale faz parte
de toda URL pública (`/{locale}/...`, locales `pt`, `en`, `es`, padrão `pt`).

## Estrutura

```text
apps/portal/
├── Cargo.toml · Cargo.lock
├── src/
│   ├── main.rs           entrada do binário toph-portal (porta 3000)
│   ├── lib.rs            composição do roteador e testes
│   ├── pages.rs          seleção das páginas por idioma e sessão
│   ├── metadata.rs       metadados, manifesto e sitemap
│   ├── auth.rs           cadastro e acesso
│   ├── account.rs        conta e personagens
│   ├── play.rs           autorização e entrada no jogo
│   ├── admin*.rs         painel, notícias e reinos
│   ├── balance.rs        atributos das classes
│   ├── moderation.rs     ações de moderação
│   ├── proxies.rs        rotas de compatibilidade
│   ├── state.rs          configuração por ambiente e cliente do backend
│   ├── api/              chamadas por domínio usando shared/api-contracts
│   ├── session.rs        cookies HttpOnly toph_access/toph_refresh, refresh e redirects
│   ├── i18n.rs           locales, rotas localizadas, catálogos pt/en/es e datas
│   └── view/             componentes Leptos: shell, home, páginas, auth, conta, jogo, admin
├── messages/             catálogos pt.json, en.json e es.json (reaproveitados do portal anterior)
├── styles/               fonte do CSS (base + conta + complementos do portal)
├── public/               assets estáticos servidos na raiz (/site.css, /media, /icons, /fonts)
└── tests/                testes de ponta a ponta locais (Playwright)
```

## Fronteira de dados

- Componentes de view renderizam HTML no servidor a partir de dados carregados
  pelo handler; não chamam a API diretamente.
- Os handlers do portal chamam a API Rust em `TOPH_API_INTERNAL_URL` (padrão
  `http://127.0.0.1:8080`). O jogo recebe um ticket de uso único via
  `POST /v1/game-tickets` no próprio handler da página `/jogar`.
- Tokens de acesso e refresh ficam em cookies `HttpOnly`, `SameSite=Lax`,
  `Secure` em produção: `toph_access` e `toph_refresh`. O refresh é renovado de
  forma automática quando a API responde `401`.
- O locale fica no cookie `TOPH_LOCALE` (gravado em toda navegação de página).
- Formulários usam POST + redirect (PRG) para `/actions/**`; validação de
  `Origin`/`Sec-Fetch-Site` igual ao host. A API continua checando origem,
  Turnstile e rate limit.
- Rotas JSON de compatibilidade: `GET /api/health`, `GET /api/game-servers`,
  `POST /api/game-tickets`, `GET /api/account`, `GET /api/news`,
  `GET /api/releases/latest`.

## Rotas do produto

| Caminho (pt) | Conteúdo |
|---|---|
| `/` | redireciona para o locale preferido (`TOPH_LOCALE` ou `Accept-Language`) |
| `/pt` | landing com herói, escolha de classe/prestígio e notícias do backend |
| `/o-jogo` | proposta do jogo e reconstrução |
| `/personagens` · `/skills` | classes e comparação de estilos |
| `/classes/[slug]` | detalhe da classe e evolução do brasão (slugs localizados) |
| `/reinos` | reinos disponíveis (via `/v1/game-servers`) |
| `/download` | launcher Web para Windows x64 e canal de release quando disponível |
| `/comunidade` | futuro fórum |
| `/entrar` · `/criar-conta` | autenticação (Turnstile no cadastro) |
| `/conta` | área do jogador: criar, escolher, excluir e restaurar personagens |
| `/jogar` | página do cliente Bevy Web (solicita o ticket à API e carrega `/game/toph-game.js`) |
| `/administracao` | painel admin: visão geral, notícias, contas, reinos, balanceamento e auditoria |
| `/loja` · `/trocas` | destinos em preparação |
| `/sem-conexao` | página offline do service worker |

As rotas em inglês e espanhol usam os mesmos slugs localizados do portal
anterior (`/en/account`, `/es/jugar`, `/es/clases/guerrero` etc.);
`i18n.rs::parse_page` e `localized_path` são a fonte única.

## Página de jogo e cliente Bevy

`/jogar?character=...&server=...` exige sessão, valida o personagem e solicita o
ticket à API. A página entrega:

- `<canvas id="toph-game">` e overlay HTML de carregamento/erro (fallback até o
  WASM carregar; o cliente esconde o overlay via DOM ao autenticar ou falhar);
- `window.__TOPH_BOOT__` com endpoint, ticket, personagem, idioma, URL de saída
  e textos de erro;
- o módulo `/game/toph-game.js` + `/game/toph-game_bg.wasm` (gerados por
  `bash apps/game/build-web.sh` em `public/game`, fora do Git).

O módulo de entrada exige contexto seguro e WebTransport. Quando o navegador
oferece um adaptador GPU e `/game/region.json` indica a variante opcional,
carrega JS e WASM de `/game/webgpu/`. Nos demais casos usa WebGL 2. As duas
variantes exigem o mesmo transporte. Em caso de desconexão ou sessão ainda
reservada, o cliente tenta recarregar a página até duas vezes com novo ingresso.
O contador em `sessionStorage` é reiniciado após um minuto de jogo estável.

O cliente é um workspace modular em `apps/game/client` (`game-core`,
`game-assets`, `game-net`, `game-world`, `game-render`, `game-character`,
`game-ui`, `game-audio`). Ele lê `window.__TOPH_BOOT__`, conecta no servidor de
jogo via Lightyear/WebTransport, autentica e desenha Solmar com HUD, minimapa,
menu, configurações e controles de toque em **Bevy UI**. Não existe mais HUD
HTML do jogo; login, conta e administração continuam no portal. Veja
`apps/game/README.md`.

## SEO, PWA e estáticos

- `render_document` gera título, descrição, canonical, hreflang, Open Graph,
  Twitter Card e JSON-LD no servidor.
- `manifest.webmanifest`, `robots.txt` e `sitemap.xml` são gerados por rotas
  Axum; `public/sw.js` mantém o cache offline (`/pt/sem-conexao` etc.).
- `public/site.css` é o CSS compilado e versionado; a fonte fica em
  `styles/site.css` (base visual + conta + complementos). Para regenerar com o
  Tailwind CSS standalone 4:

```bash
cd apps/portal
tailwindcss -i styles/site.css -o public/site.css --minify
```

## Configuração por ambiente

| Variável | Padrão | Uso |
|---|---|---|
| `TOPH_BIND_ADDR` | `0.0.0.0:3000` | endereço do portal |
| `TOPH_API_INTERNAL_URL` | `http://127.0.0.1:8080` | API Rust interna |
| `TOPH_SITE_URL` | `https://toph.vira.ia.br` | URLs canônicas, SEO e validação de origem |
| `TOPH_PORTAL_PUBLIC_DIR` | `public` | diretório de estáticos (`site.css`, `game/`, mídia) |
| `TOPH_TURNSTILE_SITE_KEY` | — | site key pública do Turnstile (fallback: `NEXT_PUBLIC_TURNSTILE_SITE_KEY`) |
| `TOPH_ENVIRONMENT` | `development` | `production` ativa cookies `Secure` e ignora o certificado de desenvolvimento |
| `GAME_CERT_DIGEST` | vazio | SHA-256 do certificado local do jogo, somente fora de produção |
| `TOPH_SECURE_COOKIES` | `false` | força `Secure` nos cookies fora de produção |
