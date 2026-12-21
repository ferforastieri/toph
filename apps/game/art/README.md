# Arte do Toph · 20/12/2026

[Praça](review/praca.jpg) · [Panorama](review/panorama.jpg) · [Feira](review/feira.jpg) · [Orla](review/orla.jpg) · [Arcadas](review/casas.jpg).
Capturas da cena no Godot 4.5.1, renderizador Compatibility, modo local de revisão.
Veja também [a chegada pelo portal](review/navegador.jpg), capturada no Chromium
com o cliente Web conectado ao reino local e o minimapa ativo.
Veja a [direção de arte, paleta e medidas de encaixe](direcao.md) e a
[prancha da oficina](review/oficina.jpg).
As imagens de estudo em `inspiration/` não fazem parte do pacote.

## Marca, ficha e HUD de jogo

[Portal](review/portal.jpg) · [Portal a 375 px](review/portal-celular.jpg) ·
[Ficha a 320 px](review/ficha.png) · [Jogo conectado](review/navegador.jpg) ·
[Jogo com toque no Chromium](review/jogo-celular.png).
A ficha usa dados de teste (63% de vida e 29% de mana) para conferir
preenchimentos parciais; a sessão de jogo usa os dados do servidor local.

O medalhão de classe, o nível, as barras recortadas e as ações de mapa,
controles e saída são vetores editáveis em `PlayerHud.tsx` e `FieldTools.tsx`,
na rota `jogar`. A ficha da conta usa a moldura do portal. Para os dois
destinos, a classe e o prestígio determinam o brasão.

O [gerador](identity.py) desenha as letras, as barras da conta, os ícones de
vida e mana, o cursor, a moldura do minimapa e os ícones da aplicação. Reaproveita
a joia e as folhas de `button-default.png` do Toph. A moldura compacta da
ficha usa `panel-card.png` com as margens transparentes aparadas. Os fundos e a arte de
compartilhamento usam [câmeras no jogo](portal.gd) sem personagens nem HUD.
Autoria: projeto Toph, com programação assistida por IA, dezembro de 2026.
Tipografia local [Alegreya](https://github.com/google/fonts/tree/main/ofl/alegreya)
dos autores do projeto Alegreya, sem alterações, sob
[SIL OFL 1.1](../../portal/web/public/fonts/OFL-Alegreya.txt).

Para regenerar a partir da raiz, com Godot 4.5.1, Python, Pillow, NumPy e SciPy,
use uma pasta temporária existente como destino das capturas:

```bash
capturas=$(mktemp -d)
godot --path apps/game/client --resolution 1920x1080 --script ../art/portal.gd -- "$capturas"
python apps/game/art/identity.py "$capturas"
```

## Atlas regional

[Comparação das cidades](review/cidades.jpg) · [Vista aérea](review/aereo.jpg) ·
[Mapa mundial](review/mapa.jpg). A vista aérea usa câmera ortográfica e
neblina reduzida para comparar plantas na ordem do mapa. As vistas individuais
usam a câmera de jogo. Os nomes dos estudos abaixo correspondem aos arquivos
em `inspiration/neopets/`. Todas as malhas e plantas regionais são originais.

| Cidade e captura | Estudos | Elementos da composição |
|---|---|---|
| [Umbra](review/umbra.jpg) | haunted-woods | Trilhas na mata, criptas, cemitério e feira de tendas |
| [Nivalis](review/nivalis.jpg) | terror-mountain | Lago congelado transitável, iglus, abetos e gruta |
| [Serena](review/serena.jpg) | shenkuu | Sete elevações, passarelas, pagode e estandartes |
| [Faeloria](review/faeloria.jpg) | faerieland, lutari-island | Castelo sobre a lagoa, cascata, arco-íris e flores gigantes |
| [Astralis](review/astralis.jpg) | kreludor, virtupets | Vias ortogonais iluminadas, antenas, hangares e guindastes |
| [Valdoria](review/valdoria.jpg) | meridell | Castelo, moinhos, campos de trigo cercados, celeiros e feira |
| [Aurora](review/aurora.jpg) | altador | Cidade murada, mosaico radial, colunatas e arena |
| [Solmar](review/praca.jpg) | neopia-central, roo-island | Praça comercial, arcadas, feira e cais |
| [Sapientia](review/sapientia.jpg) | brightvale | Estufas de vitrais, pomar, caminhos sinuosos e castelo |
| [Ignis](review/ignis.jpg) | moltara-city | Canais de magma, fundições, dutos e engrenagens |
| [Feralia](review/feralia.jpg) | tyrannia | Ossada sobre o rio, cabanas, sumaúmas e paliçadas |
| [Corsária](review/corsaria.jpg) | krawk-island | Bairro portuário em declive, cinco píeres, guindastes e galeões |
| [Maréa](review/marea.jpg) | kiko-lake, maraqua | Lagoas, arcos de pérola, gorgônias e cúpulas |
| [Palmara](review/palmara.jpg) | mystery-island | Vila de praia, totens, vulcão e trapiche |
| [Kharun](review/kharun.jpg) | lost-desert | Rio entre bairros de arenito, bazares, obeliscos e pirâmides |

Os 97 módulos de `../client/atlas/` compartilham os mapas em
`../client/solmar/materiais/` e os créditos abaixo. As fontes editáveis são
[Regioes.blend](Regioes.blend) (casas, monumentos e paisagem),
[Oficios.blend](Oficios.blend) (lojas, capim e canteiros),
[Marcos.blend](Marcos.blend) (construções e objetos locais),
[Botanica.blend](Botanica.blend) (vegetação rasteira e recifes),
[Relevo.blend](Relevo.blend) (penhascos, cascata e vulcão) e
[Abetos.blend](Abetos.blend) (ramos de coníferas com e sem neve).
O recorte `agulhas.png` é próprio do Toph, desenhado por programação com
Pillow; os dois abetos usam o mesmo mapa.

Edite as ruas e construções principais em [districts.py](districts.py).
[world.py](world.py) calcula lotes secundários, canais, curvas, pontes,
colisões e mapas RGB de meio metro por pixel: vermelho para a trilha,
verde para a altura em passos de 12,5 cm e azul para a margem, a travessia
e o vazio. Importe os mapas sem perdas. O minimapa usa esses mesmos dados.

Na raiz, com Python 3.11, NumPy 1.26.4, Pillow 13 e Godot 4.5.1:

```sh
python apps/game/art/world.py
godot --headless --path apps/game/client --import
godot --path apps/game/client --resolution 1152x720 --script ../art/atlas.gd
godot --path apps/game/client --resolution 960x600 --script ../art/atlas.gd -- aereo
python apps/game/art/contact_sheet.py --font /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf
```

Para refazer só algumas vistas, acrescente, por exemplo, `-- serena corsaria`
ao comando de captura individual. A prancha de comparação reúne as capturas,
incluindo a praça original de Solmar.

## Módulos próprios do Toph

Fontes Blender 4.3 com texturas incorporadas. Um metro por unidade, base no
centro da implantação, frente em -Y no Blender (+Z no Godot).

Para atualizar só as peças que você editou, salve a fonte, feche o editor
Godot e rode na raiz do repositório (exemplo com uma casa e seu telhado):

```sh
blender --background --python-exit-code 1 --python apps/game/art/export_modules.py -- mare longe_mare telhado_jade
```

O [exportador](export_modules.py) lê as fontes de arquitetura e
paisagem sem modificá-las, restaura os pivôs e compartilha os mapas entre os
GLB. Use `--output <pasta>` depois de `--` para gerar uma cópia de revisão.
Para uma variação local de textura, mude o nome da imagem no Blender antes
de exportar. O exportador recusa substituir um mapa compartilhado diferente.
Ao mudar a silhueta de uma fachada, atualize também sua versão `longe_*`.

Para exportar um módulo manualmente, selecione o
objeto, restaure a posição da origem para (0,0,0), exporte a seleção como
GLB com UV, normais e cor de vértice `Patina`. Os materiais multiplicam a
textura pela cor do vértice. Aplique essa multiplicação uma única vez no destino.
Para os módulos das fontes de arquitetura e paisagem, execute
`python3 apps/game/art/share_textures.py` depois da exportação, antes de abrir o
Godot. O script extrai imagens idênticas para `client/solmar/materiais/`.
Ao copiar esses GLB, preserve os caminhos relativos para `solmar/materiais/`.

| Fonte | GLB em `../client/solmar` | Uso |
|---|---|---|
| [Oficina.blend](Oficina.blend) | [mare](../client/solmar/mare.glb), [coral](../client/solmar/coral.glb), [noite](../client/solmar/noite.glb), [mel](../client/solmar/mel.glb) | Fachadas com estrutura, janelas, floreiras e porta base |
| Oficina.blend | `telhado_*`, `toldo_*`, `chamine`, `portal`, `sacada`, `rosacea` | Peças intercambiáveis das casas e ornamento das arcadas |
| [Distancia.blend](Distancia.blend) | `longe_mare`, `longe_coral`, `longe_noite`, `longe_mel` | Versões de menor custo das fachadas para vistas distantes |
| [Solmar.blend](Solmar.blend) | `fruta`, `feira`, `festa`, `lampiao` | Barracas, bandeirolas escaladas em X entre fachadas e iluminação decorativa |
| Solmar.blend | `limoeiro`, `flamboia` | Árvores com canteiros circulares |
| Solmar.blend | [sol](../client/solmar/sol.glb), `farol`, `barco`, `ilha` | Fonte com bacia de 5,48 m, farol, veleiro e relevo distante |
| Solmar.blend | `ombreiras` | Placas curvas, rebites e pedras nas ombreiras, mesma escala do manto |
| [Horizonte.blend](Horizonte.blend) | `arcada`, `torre` | Vãos de 16 m entre torres espaçadas a cada 20 m |
| Horizonte.blend | `encosta`, `cupula`, `serra` | Bairros em três patamares, cúpula e montanhas na outra margem |
| [Manto.blend](Manto.blend) | [Manto.glb](../client/Manto.glb) | Manto bordado, pivô nos pés do modelo antes da escala, movimento por `mantle.gdshader` |

`waves.jpg` é o mapa de ondas do mar e da fonte. `patina.jpg` inclui desgaste
calculado a partir da planta. A mancha de desgaste precisa acompanhar mudanças
de posição dos edifícios. Materiais, malhas da cidade, bordado e shaders
produzidos com assistência de IA por programação em Python, Blender e Godot.
Nenhum arquivo gerado por serviço externo de geração de imagens foi usado.
Destino previsto: clientes e divulgação do Toph. Revisar a declaração de IA
antes da publicação comercial.

## Recursos de terceiros

As fontes permitem uso comercial e adaptação nos clientes, capturas e
divulgação, por [CC0 1.0](CC0.txt). Consulta e adaptação em 20/12/2026.
Não há declaração de uso de IA nas fontes consultadas. A adaptação usou scripts
com assistência de IA.

* Quaternius, [RPG Character Pack](https://opengameart.org/content/lowpoly-rpg-characters),
  [arquivo original](https://opengameart.org/sites/default/files/rpg_characters_-_nov_2020.zip).
  `Cleric`, `Monk`, `Ranger`, `Rogue`, `Warrior`, `Wizard`: cada `.blend` aqui e
  o `.glb` homônimo em `../client` preservam a armação e as animações Idle,
  Run e Walk. Texturas reatreladas, normais suavizadas, armas retiradas,
  proporções ajustadas e subdivisão das superfícies.
  Seis visuais compartilhados pelas oito classes; `idoll` divide a base com
  `archer`, e `magician` com `wizard`. Não há variantes por gênero nesta arte.
* Sergej Majboroda (fotografia) e Jarod Guest (edição),
  [Evening Road 01 (Pure Sky)](https://polyhaven.com/a/evening_road_01_puresky).
  `../client/solmar/sky.jpg`: panorama JPG redimensionado.

### Catálogo Poly Haven · [termos](https://polyhaven.com/license)

[Porto.blend](Porto.blend) e GLB correspondentes: pivôs na base, materiais
adaptados, texturas redimensionadas e seleção de uma variante de arbusto.

| Autor | Modelo e origem | GLB |
|---|---|---|
| James Ray Cock | [Wine Barrel](https://polyhaven.com/a/wine_barrel_01) | `barril` |
| James Ray Cock | [Wooden Crate](https://polyhaven.com/a/wooden_crate_01) | `caixote` |
| James Ray Cock | [Wooden Lantern](https://polyhaven.com/a/wooden_lantern_01) | `lanterna` |
| Kuutti Siitonen | [Wicker Basket](https://polyhaven.com/a/wicker_basket_02) | `cesto` |
| Rico Cilliers | [Shrub 03](https://polyhaven.com/a/shrub_03) | `arbusto` |

Texturas e mapas de normais de `Solmar.blend`, `Oficina.blend`, `Distancia.blend` e `Horizonte.blend`:
redimensionamento, tratamento de contraste e cor, orientação e composição.

| Autor | Origem | Material ou arquivo |
|---|---|---|
| Rob Tuytel | [Cobblestone Floor 07](https://polyhaven.com/a/cobblestone_floor_07) | `paving.jpg`, `normal.jpg` |
| Rob Tuytel | [Medieval Wood](https://polyhaven.com/a/medieval_wood) | `oak` |
| Rob Tuytel | [Medieval Blocks 05](https://polyhaven.com/a/medieval_blocks_05) | `stone` |
| Rob Tuytel | [Roof Slates 02](https://polyhaven.com/a/roof_slates_02) | `scale` |
| Rob Tuytel | [White Plaster 02](https://polyhaven.com/a/white_plaster_02) | `plaster` |
| Rob Tuytel | [Mossy Rock](https://polyhaven.com/a/mossy_rock) | `cliff` |
| Dimitrios Savva | [Worn Plaster Wall](https://polyhaven.com/a/worn_plaster_wall) | `patina` |
| Dimitrios Savva e Dario Barresi | [Bark Willow](https://polyhaven.com/a/bark_willow) | `bark` |
| Rico Cilliers, orientação de Rob Tuytel | [Jacaranda Tree](https://polyhaven.com/a/jacaranda_tree) | `leaves`, apenas textura de folhagem recombinada |
