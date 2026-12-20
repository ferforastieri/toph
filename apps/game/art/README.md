# Arte de Solmar · 20/12/2026

[Praça](review/praca.jpg) · [Panorama](review/panorama.jpg) · [Feira](review/feira.jpg) · [Orla](review/orla.jpg) · [Arcadas](review/casas.jpg).
Capturas da cena no Godot 4.5.1, renderizador Compatibility, modo local de revisão.
Veja também [a chegada pelo portal](review/navegador.jpg), capturada no Chromium
com o cliente Web conectado ao reino local e o minimapa ativo.
Veja a [direção de arte, paleta e medidas de encaixe](direcao.md) e a
[prancha da oficina](review/oficina.jpg).
As imagens de estudo em `inspiration/` não fazem parte do pacote.

## Módulos próprios do Toph

Fontes Blender 4.3 com texturas incorporadas. Um metro por unidade, base no
centro da implantação, frente em -Y no Blender (+Z no Godot).

Para atualizar só as peças que você editou, salve a fonte, feche o editor
Godot e rode na raiz do repositório (exemplo com uma casa e seu telhado):

```sh
blender --background --python-exit-code 1 --python apps/game/art/export_modules.py -- mare longe_mare telhado_jade
```

O [exportador](export_modules.py) lê as quatro fontes de arquitetura e
paisagem sem modificá-las, restaura os pivôs e compartilha os mapas entre os
GLB. Use `--output <pasta>` depois de `--` para gerar uma cópia de revisão.
Para uma variação local de textura, mude o nome da imagem no Blender antes
de exportar. O exportador recusa substituir um mapa compartilhado diferente.
Ao mudar a silhueta de uma fachada, atualize também sua versão `longe_*`.

Para exportar um módulo manualmente, selecione o
objeto, restaure a posição da origem para (0,0,0), exporte a seleção como
GLB com UV, normais e cor de vértice `Patina`. Os materiais multiplicam a
textura pela cor do vértice. Aplique essa multiplicação uma única vez no destino.
Para os módulos de `Solmar.blend`, `Oficina.blend`, `Distancia.blend` e `Horizonte.blend`, execute
`python3 apps/game/art/share_textures.py` depois da exportação, antes de abrir o
Godot. O script extrai imagens idênticas para `client/solmar/materiais/`.
Ao copiar esses GLB, preserve a pasta relativa `materiais/` com eles.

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
