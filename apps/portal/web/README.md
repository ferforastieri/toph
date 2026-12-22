# Portal web

Para o botão **Jogar**, exporte o cliente antes de iniciar o Next:
`npm run game:export` em `apps/portal/web`. Veja [Godot e Solmar](../../game/README.md)
para instalar a ferramenta, os templates e configurar o reino.

PWA em Next.js do Toph. Reúne landing page, conteúdo do jogo (classes, skills,
reinos), autenticação, área do jogador, painel administrativo e rotas BFF que
falam com a API Rust. Pode ser instalada na tela inicial em navegadores
compatíveis.

## Tecnologias

- Next.js 16 e React 19;
- TypeScript e Tailwind CSS 4;
- TanStack Query;
- next-intl para português, inglês e espanhol;
- build standalone servido por Node no CT (sem Cloudflare Workers/OpenNext).

## Estrutura

```text
src/
├── app/
│   ├── [locale]/       páginas localizadas
│   └── api/            Route Handlers do BFF e hooks TanStack Query
├── components/         account, game, layout, auth e ui
├── i18n/               locales e catálogos pt/en/es
├── lib/                utilitários e SEO
└── middleware.ts       resolução de locale
```

Mais detalhes em
[`.claude/docs/frontend-architecture.md`](../../../.claude/docs/frontend-architecture.md).

## Requisitos

- Node.js 24 e npm;
- API Rust acessível (local ou no CT).

## Configuração

Crie `.env.local` sem versioná-lo:

```dotenv
TOPH_API_INTERNAL_URL=http://127.0.0.1:8080
NEXT_PUBLIC_TURNSTILE_SITE_KEY=SUA_CHAVE_PUBLICA
NEXT_PUBLIC_SITE_URL=http://localhost:3000
```

Em produção no CT, `TOPH_API_INTERNAL_URL` aponta para `http://127.0.0.1:8080`
e a site key pública é passada no build via `/etc/toph/build.env`. Segredos
nunca entram em variáveis `NEXT_PUBLIC_*`.

## Executar localmente

```bash
cd apps/portal/web
npm ci
npm run dev
```

Abra `http://localhost:3000`. Para dados reais, mantenha a API e o SurrealDB em
execução (veja [`backend/infra/README.md`](../../../backend/infra/README.md)).

## Validar

```bash
cd apps/portal/web
npm run assets:check
npm run lint
npm run typecheck
npm run build
```

O build de produção no CT usa `TOPH_STANDALONE_BUILD=true npm run build` e gera
`.next/standalone/`.

Para testar o cadastro localmente, use a [chave pública de teste do Turnstile](https://developers.cloudflare.com/turnstile/troubleshooting/testing/)
em `NEXT_PUBLIC_TURNSTILE_SITE_KEY` ao iniciar `npm run dev`. Com o portal na
porta 3000 e o Chromium instalado, rode em outro terminal:

```bash
uv run --with playwright python tests/registration.py
```

O teste simula o widget e a API. Confere a troca de abas, expiração, erros
de carregamento e renovação após recusa sem criar contas.

Para testar os símbolos e os controles de nível, reino, classe e gênero por
teclado, com dados simulados, rode `uv run --with playwright python tests/controls.py`.
Os dois testes aceitam `--port` e `--chromium`.

## Rotas do produto

- `/{locale}`: landing page (`pt`, `en` ou `es`);
- `/{locale}/o-jogo`, `/personagens`, `/skills`, `/classes/[slug]` e `/reinos`:
  conteúdo do jogo;
- `/entrar` e `/criar-conta`: autenticação;
- `/conta`: área do jogador e personagens;
- `/administracao`: painel admin protegido;
- `/download`: launcher Windows x64 da exportação Web e canal opcional de releases;
- `/comunidade`, `/loja` e `/trocas`: destinos do ecossistema.

## Administração do jogo

Em **Administração → Manutenção dos reinos**, informe nome e região para
criar um reino no mesmo processo WebSocket. A manutenção bloqueia novas
entradas naquele reino. As posições e criaturas são separadas por reino.

Em **Balanceamento de classes**, escolha uma das nove classes e edite os
atributos do nível 1. O seletor de nível altera a prévia de antes e depois.
**Desfazer** restaura a versão carregada; **Usar padrão** traz os valores
iniciais para o formulário. Para efetivar qualquer alteração, informe
o motivo e clique em **Aplicar à classe**. O ajuste vale para todos os reinos.
O servidor consulta o banco a cada cinco segundos. Se outra pessoa tiver
salvado antes, recarregue a versão atual e revise a mudança. Em **Auditoria**,
expanda o motivo de `balance.update` para ver autor e valores alterados.

## Publicação

O portal é implantado pelo Gitea Actions no CT do Toph, depois do CI verde no
GitHub. O fluxo completo está em
[`.claude/docs/deploy.md`](../../../.claude/docs/deploy.md).

As interfaces do portal e do jogo usam a [mesma direção vetorial](../../../.claude/docs/design-tokens.md).
Os fundos vêm de [capturas do jogo](../../game/art/README.md). Ao atualizar
as marcas ou a captura de Solmar, regenere os ícones e a imagem social:

```bash
npm run assets:export
npm run assets:check
```

Revise os arquivos gerados antes de commitar.

## Acesso ao jogo

Após o cadastro, a conta abre a [criação de personagem](../../game/art/review/criacao.png).
Quem já tem personagens pode [escolher um deles e o reino](../../game/art/review/conta.png)
para jogar no [cliente 3D Godot 4](../../game/README.md) pelo navegador.
A rota de download atual consulta releases Windows. Só ofereça botões
para jogar, instalar pela Steam ou abrir lojas móveis quando os destinos
estiverem publicados e verificados.
