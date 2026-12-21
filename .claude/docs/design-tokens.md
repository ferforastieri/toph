# Tokens visuais e identidade

Os tokens ficam em `apps/portal/web/src/app/globals.css` (`@theme`). Tokens
novos entram lá; não use valores mágicos quando existir token semântico.

## Paleta

| Token | Valor | Uso |
|---|---|---|
| `--color-abyss` | `#061f20` | fundo profundo, texto sobre jade |
| `--color-moonsteel` | `#eaf1e7` | texto principal claro |
| `--color-mist` | `#aebdb2` | texto secundário |
| `--color-jade` | `#28b96f` | destaque, foco, seleção e ações |
| `--color-ancient-gold` | `#b99a5b` | detalhes, bordas e ornamentos |
| `--color-danger` | `#a34247` | erros e alertas destrutivos |

Também aparecem nos componentes os tons de apoio `#101417` (fundo base),
`#d6bd78` (dourado claro), `#92dfaf`/`#8fdcb0` (jade claro) e superfícies
`#071310`/`#0c4b3c`.

## Tipografia

- Família única: **Alegreya** (`public/fonts/alegreya.ttf`), via
  `--font-display` e `--font-toph`.
- Títulos grandes do jogo usam `font-toph` com `clamp()` e `line-height`
  apertado; textos corridos usam a mesma família em corpo legível.

## Classes de componente

| Classe | Papel |
|---|---|
| `toph-page` | contêiner de página com fundo do portal |
| `toph-page-hero` | herói com imagem de fundo e sobreposição |
| `toph-dark-section` | seção escura com textura e gradiente |
| `toph-glass-card` | cartão de vidro escuro com borda dourada |
| `toph-button` | botão base (variantes primária/ghost) |
| `toph-nav-menu`, `toph-nav-dropdown` | navegação principal |
| `toph-mobile-nav`, `toph-mobile-sheet` | navegação mobile |
| `toph-scene-classes`, `toph-scene-citadel` | cenas de fundo temáticas |
| `jade-cursor` | cursor jade customizado em telas com hover |

## Assets de marca

- `public/media/branding/toph.png` — wordmark "TOPH";
- `public/media/branding/seal.png` — monograma "T";
- `public/media/branding/quill.png` — cursor;
- `public/media/social/solmar.jpg` — imagem Open Graph 1200×630.
- `public/media/landing/` — vistas do cliente 3D sem a interface.
- `public/media/hud/` — joias, preenchimentos e ornamento de título.

`CharacterHud` compõe a ficha da conta. Na sessão Web, `PlayerHud` e
`FieldTools` têm ilustrações vetoriais próprias. Godot desenha a bússola.
A [fonte da arte](../../apps/game/art/identity.py) deriva a marca do botão
jade; [instruções](../../apps/game/art/README.md).

Assets de classes e prestígio ficam em `public/media/game-ui/` e são gerados
por `scripts/build-prestige-assets.mjs` quando as fontes mudam.

## Regras

- Não reintroduza o nome antigo em imagens, alt text ou metadados.
- Foco visível global já é definido em `:focus-visible` (anel jade); não
  remova nem sobrescreva sem necessidade.
- Respeite `prefers-reduced-motion` em animações (ver `motion.md`).
