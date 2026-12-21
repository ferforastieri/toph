# Arquitetura do portal

PWA em Next.js 16 (App Router) dentro de `apps/portal/web/`. O locale faz parte
de toda URL pública (`/{locale}/...`, locales `pt`, `en`, `es`, padrão `pt`).

## Estrutura

```text
src/
├── app/
│   ├── [locale]/        páginas localizadas (landing, o jogo, personagens, skills,
│   │                    reinos, download, comunidade, entrar, criar-conta, cliente,
│   │                    painel, classes/[slug], offline)
│   ├── api/             Route Handlers do BFF (/api/**)
│   │   ├── _backend/    sessão, cookies e comunicação com a API Rust
│   │   └── _react-query/ cliente HTTP, hooks TanStack Query e QueryProvider
│   └── manifest.ts · robots.ts · sitemap.ts
├── components/
│   ├── account/         criação, seleção, restauração e entrada no reino
│   ├── game/            brasões, prestígio e showcase das classes
│   ├── layout/          cabeçalho, rodapé, seletor de locale e navegação mobile
│   ├── auth/            tela de autenticação e Turnstile
│   └── ui/              botões, inputs, alertas, títulos e cursor jade
├── i18n/                routing, navigation, request e mensagens pt/en/es
├── lib/                 utilitários e configuração de SEO
└── middleware.ts        resolução de locale no Edge
```

## Fronteira de dados

- Componentes de cliente importam hooks de `src/app/api/_react-query/`.
- O navegador só chama rotas `/api/**` do próprio portal (mesma origem).
- O cliente Godot abre o WebSocket do reino após receber o ticket do BFF.
  A URL do jogo contém os IDs de personagem e reino. O ticket de uso único
  permanece na memória e é descartado após `authenticate`.
- Os Route Handlers delegam para `api/_backend`, que fala com a API Rust em
  `TOPH_API_INTERNAL_URL` (padrão de desenvolvimento `http://127.0.0.1:8080`;
  produção `http://127.0.0.1:8080` no CT).
- Tokens de acesso e refresh ficam em cookies `HttpOnly`, `SameSite=Lax`,
  `Secure` em produção: `toph_access` e `toph_refresh`. Nunca use
  `localStorage` para sessão.
- O locale é gravado no cookie `TOPH_LOCALE`.

## Rotas do produto

| Caminho (pt) | Conteúdo |
|---|---|
| `/` | landing page com notícias do painel em `#noticias` |
| `/o-jogo` | proposta do jogo e reconstrução |
| `/personagens` · `/skills` | classes e comparação de estilos |
| `/classes/[slug]` | detalhe da classe e evolução do brasão |
| `/reinos` | reinos disponíveis (via `/v1/game-servers`) |
| `/download` | launcher Web para Windows x64 e canal de release quando disponível |
| `/comunidade` | futuro fórum |
| `/entrar` · `/criar-conta` | autenticação |
| `/conta` (`/cliente`) | área do jogador e personagens |
| `/jogar` | cliente Godot Web de Solmar; `/en/play` e `/es/jugar` |
| `/administracao` (`/painel`) | painel admin |
| `/loja` · `/trocas` | destinos em preparação |

## Seleção de personagem

Após cadastro ou login, a conta sem personagens abre o formulário de criação.
O cabeçalho e o favicon usam o T isolado de `seal.svg` em `branding/t.svg`.
O portal troca os links de autenticação por conta e loja ao identificar a sessão.
O launcher em `apps/launcher` abre a conta em janela do Edge ou Chrome e usa
o navegador padrão como alternativa. `game:export` compila o executável com
MinGW ou Zig 0.14.1 em Linux x64; o binário fica fora do Git.
`CharacterPanel` mantém a seleção e passa o ID ativo a `Play`. A ficha e a
entrada no reino usam o mesmo personagem. Para um personagem com exclusão
agendada, a conta oferece restauração e oculta a entrada no reino.

No celular, o menu da conta fica no cabeçalho. A sessão Web usa os controles
de `FieldTools` e o medalhão de `PlayerHud`. `ClassCrest` e `LevelNumber`
compartilham a arte do portal com a ficha e o jogo.

## BFF

| Rota do portal | Encaminha para |
|---|---|
| `POST /api/auth/login`, `POST /api/auth/logout`, `POST /api/auth/register` | `/v1/auth/*`, `/v1/accounts` |
| `GET /api/account` | `/v1/auth/me` |
| `GET/POST /api/characters`, `DELETE /api/characters/[id]`, `POST /api/characters/[id]/restore` | `/v1/account/characters*` |
| `GET /api/game-servers` | `/v1/game-servers` |
| `GET /api/news?locale=pt&page=1` | `/v1/news`, sem cache |
| `POST /api/game-tickets` | `/v1/game-tickets`, autenticado, sem cache |
| `GET /api/releases/latest` | `/v1/client-releases/windows/latest` |
| `/api/admin/[...path]` | `/v1/admin/**` |
| `GET /api/health` | saúde do portal/BFF |

O portal trata o refresh de sessão automaticamente quando o access token expira
e encaminha `cf-connecting-ip` quando presente para o rate limit da API.

## Regras

- Não chame a API Rust diretamente de componentes; passe pelo BFF.
- Não guarde segredo em variável `NEXT_PUBLIC_*` (só a site key pública do
  Turnstile é aceitável).
- O portal roda como Next.js standalone no CT (`toph-web.service`), sem
  Cloudflare Workers/OpenNext.
- Conteúdo de jogo (classes, reinos, textos) vive em `src/i18n/messages/*.json`
  e nos componentes de domínio; mantenha a mesma árvore de chaves nos três
  idiomas.
- Em **Administração → Notícias do portal**, escolha o idioma, preencha título,
  categoria e texto e selecione uma captura do jogo para a capa. Publicar e
  salvar têm efeito imediato. Cada idioma possui sua própria lista. A exclusão
  exige confirmação e é definitiva. Os textos são exibidos sem interpretar HTML.
