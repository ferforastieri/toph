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

Toda arte de interface do portal e do jogo segue as fontes vetoriais
aprovadas em `public/media/branding/`: `toph.svg` (nome) e `seal.svg`
(monograma). Use curvas de ondas e asas, ouro com chanfro e reflexos, jade
facetado e azul-petróleo. Preserve os contornos e a leitura em tamanho pequeno.
As fontes editáveis são SVGs ou vetores nos próprios componentes.

- `branding/quill.svg` e `controls/`: cursor, quatro estados de botão, bordas e ornamentos.
- `classes/` e `prestige/`: `ClassCrest` sobrepõe símbolo, moldura e seleção
  no mesmo `viewBox` de 400 × 400. Reutilize as camadas na landing page, na
  criação de personagem, na ficha e no jogo. Siga as referências de Solmar:
  luz lateral, relevos de bronze, aço polido, madeira e couro. Preserve a
  silhueta de cada peça mesmo nas miniaturas.
- `LevelNumber` desenha os dez algarismos do nível na página de classes, na
  ficha e na HUD. Em `PrestigeBadge`, `prestige/plaque.svg` fica sobre o
  brasão e sob o número. O texto numérico continua disponível ao leitor de tela.
- `hud/`: `CharacterHud` na conta; na sessão Web, `PlayerHud` e `FieldTools`
  usam desenho próprio. Bússola e mapas ficam em `apps/game/client/atlas/`.
- `landing/`: fundos exclusivamente de capturas do jogo no Godot, sem HUD.
  Atualize-os a partir das cenas 3D com [estas câmeras](../../apps/game/art/portal.gd).
  Preserve enquadramento, profundidade e identidade de cada região.
- `npm run assets:export` deriva os PNGs de compatibilidade do monograma
  e `social/solmar.jpg` da captura de Solmar e do logotipo. Veja o
  [fluxo de arte](../../apps/game/art/README.md).

## Regras

- Não reintroduza o nome antigo em imagens, alt text ou metadados.
- Foco visível global já é definido em `:focus-visible` (anel jade); não
  remova nem sobrescreva sem necessidade.
- Respeite `prefers-reduced-motion` em animações (ver `motion.md`).
