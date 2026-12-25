# Tokens visuais e identidade

Os tokens ficam em `apps/portal/styles/site.css` (bloco `@theme`, fonte em `styles/base.css`) e no CSS compilado `public/site.css`. Tokens
novos entram lá; não use valores mágicos quando existir token semântico.

## Paleta

| Token | Valor | Uso |
|---|---|---|
| `--color-abyss` | `#041d19` | fundo profundo, texto sobre jade |
| `--color-moonsteel` | `#eaf1e7` | texto principal claro |
| `--color-mist` | `#bdd8cd` | texto secundário |
| `--color-jade` | `#26d3ad` | jade da marca, seleção e ações |
| `--color-jade-light` | `#9ef5d3` | foco, rótulos e reflexos |
| `--color-emerald-deep` | `#004535` | fundo de controles selecionados |
| `--color-ancient-gold` | `#e6c383` | detalhes, bordas e ornamentos |
| `--color-danger` | `#a34247` | erros e alertas destrutivos |

Os tons de jade vêm do gradiente `sea` de `branding/toph.svg`. Conserve as
cores próprias dos materiais de prestígio, da vida, da mana e dos alertas.

## Tipografia

- **Cinzel** (`--font-display`) nos títulos principais, nas placas e na
  navegação. Use `text-wrap: balance` para títulos com mais de uma linha.
- **Crimson Pro** (`--font-toph`) nos textos corridos, formulários e fichas.
  As duas famílias são fontes variáveis locais em `public/fonts/` (WOFF2).

## Classes de componente

| Classe | Papel |
|---|---|
| `toph-page` | contêiner de página com fundo do portal |
| `portal-content`, `portal-intro` | conteúdo e abertura das páginas internas (`PortalPage`, `PortalIntro`) |
| `portal-footer` | marca entre filetes dourados, navegação e acesso sobre o cenário da página |
| `toph-dark-section` | seção escura com textura e gradiente |
| `toph-glass-card` | cartão de vidro escuro com borda dourada |
| `toph-button` | ação primária, secundária, discreta ou destrutiva |
| `toph-field` | `Input` e `select` nativo com suporte progressivo a `::picker(select)` |
| `toph-choice` | seleção de classe, gênero, personagem, idioma ou aba |
| `toph-range` | controle `Range`, com indicador de jade e valor preenchido |
| `toph-nav-menu`, `toph-nav-dropdown` | navegação principal |
| `toph-account-links` | país e acesso à conta sob as ações da página inicial e no rodapé |
| `toph-mobile-nav`, `toph-mobile-sheet` | navegação mobile |
| `toph-scene-classes`, `toph-scene-citadel` | cenas de fundo temáticas |
| `jade-cursor` | cursor jade customizado em telas com hover |

## Assets de marca

Toda arte de interface do portal e do jogo segue as fontes vetoriais
aprovadas em `public/media/branding/`: `toph.svg` (nome) e `seal.svg`
(monograma). Use curvas de ondas e asas, ouro com chanfro e reflexos, jade
facetado e azul-petróleo. Preserve os contornos e a leitura em tamanho pequeno.
As fontes editáveis são SVGs ou vetores nos próprios componentes.

- `controls/wing.svg` desenha a moldura das ações e da navegação. A máscara
  `wing-mask.svg` recebe a cor de cada estado por CSS. Reserve `button.svg`
  e `enamel.svg` para os títulos de seção. Em `card.svg` ficam os cantos; os filetes
  retos são desenhados em CSS para preservar a espessura em cada largura.
  Evite filtros sobre o cartão inteiro e ampliação das miniaturas por `transform`.
- `classes/` e `prestige/`: `ClassCrest` sobrepõe símbolo, moldura e seleção
  no mesmo `viewBox` de 400 × 400. O aro interno tem raio 132 e centro em
  (200, 186). Centralize cada símbolo em (200, 180) para deixar espaço para
  a placa. A camada `crest-core` aplica a cor do prestígio ao fundo e ao
  símbolo preservando o relevo. Reutilize as camadas na landing page, na
  criação de personagem, na ficha e no jogo. Siga as referências de Solmar:
  luz lateral, relevos de bronze, aço polido, madeira e couro. Preserve a
  silhueta de cada peça mesmo nas miniaturas.
- `LevelNumber` desenha os dez algarismos do nível na página de classes, na
  ficha e na HUD. Em `PrestigeBadge`, `prestige/plaque.svg` fica sobre o
  brasão e sob o número. Centralize pela largura dos algarismos e pelo eixo
  da placa (82% da altura; 86,9% nas miniaturas com a placa ampliada).
  O texto numérico continua disponível ao leitor de tela.
- `hud/`: `CharacterHud` na conta; na sessão Web, `PlayerHud` e `FieldTools`
  usam desenho próprio. Bússola e mapas ficam em `apps/game/client/atlas/`.
- `landing/`: fundos exclusivamente de capturas do próprio jogo, sem HUD.
  A página define a cena com `data-scene`; o rodapé deixa a imagem aparecer
  através de um degradê para contraste. As capas de notícias usam as mesmas vistas.
  Atualize-os a partir das cenas 3D com [estas câmeras](../../apps/game/art/portal.gd).
  Preserve enquadramento, profundidade e identidade de cada região.
- Os PNGs de compatibilidade do monograma e a imagem social são assets versionados
  em `apps/portal/public/` (sem etapa Node no build); regenerações pontuais são feitas
  e `social/solmar.jpg` da captura de Solmar e do logotipo. Veja o
  [fluxo de arte](../../apps/game/art/README.md).

## Regras

- Não reintroduza o nome antigo em imagens, alt text ou metadados.
- Foco visível global já é definido em `:focus-visible` (anel jade); não
  remova nem sobrescreva sem necessidade.
- Respeite `prefers-reduced-motion` em animações (ver `motion.md`).
