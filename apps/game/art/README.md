# Arte do Toph · 21/12/2026

> Nota da migração Rust (2026-12): o cliente atual é Bevy 0.20/WASM
> (`apps/game/README.md`). As capturas de revisão e os scripts Godot citados
> abaixo são registros históricos da fase anterior; os assets GLB, fontes
> `.blend` e créditos continuam preservados nesta pasta.


[Praça](review/praca.jpg) · [Panorama](review/panorama.jpg) · [Feira](review/feira.jpg) · [Orla](review/orla.jpg) · [Arcadas](review/casas.jpg).
Capturas da cena no Godot 4.5.1, renderizador Compatibility, modo local de revisão.
Veja também [a chegada pelo portal](review/navegador.jpg), capturada no Chromium
com o cliente Web conectado ao reino local e o minimapa ativo.
Veja a [direção de arte, paleta e medidas de encaixe](direcao.md) e a
[prancha da oficina](review/oficina.jpg).
As imagens de estudo em `inspiration/` não fazem parte do pacote.

## Marca, ficha e HUD de jogo

[Página inicial completa](review/landing.png) · [Brasões e cores](review/brasoes.png) ·
[Notícias e rodapé](review/rodape.png) · [Rodapé no celular](review/rodape-mobile.png) ·
[Editor](review/editor.png) · [Notícias publicadas](review/noticias.png) ·
[Notícias no celular](review/noticias-mobile.png) ·
[O jogo](review/o-jogo.png) · [Comunidade](review/comunidade-fim.png) ·
[Personagens no celular](review/personagens-mobile.png) ·
[Portal](review/portal.png) · [Portal a 375 px](review/portal-celular.png) ·
[Classes e níveis](review/classes.png) · [Algarismos na placa](review/niveis.png) · [Cards](review/cards.png) ·
[Entrar](review/entrar.png) · [Criação](review/criacao.png) ·
[Seleção](review/conta.png) · [Conta a 320 px](review/conta-celular.png) ·
[Ficha](review/ficha.png) · [Jogo conectado](review/navegador.jpg) ·
[Jogo com toque no Chromium](review/jogo-celular.png).
As capturas do portal são PNGs do Chromium; a conta usa dados simulados.
As notícias das capturas foram publicadas pelo painel em um banco local em
memória e excluídas ao fim do teste. O portal inicia sem publicações.
A página completa e as comparações de brasões e algarismos foram reduzidas para revisão.
As capturas da sessão de jogo e da ficha foram feitas no servidor local de
testes antes da revisão dos símbolos no portal.

O medalhão de classe, o nível, as barras recortadas e as ações de mapa,
controles e saída são vetores editáveis em `PlayerHud.tsx` e `FieldTools.tsx`,
na rota `jogar`. A ficha da conta mostra o brasão ampliado e as barras de
vida e mana. Os dez algarismos desenhados em [LevelNumber](../../portal/web/src/components/game/LevelNumber.tsx)
identificam o nível nas duas interfaces e na evolução de prestígio.

O [logotipo e o monograma](../../portal/web/public/media/branding/) são as
referências vetoriais para toda a interface. O [mesmo componente](../../portal/web/src/components/game/ClassCrest.tsx)
combina nove símbolos com onze molduras e seleção, no jogo e no portal.
Os fundos e a arte de compartilhamento usam [câmeras no jogo](portal.gd)
sem personagens nem HUD. A edição dos SVGs da interface é independente
das capturas e dos modelos 3D.
Autoria: projeto Toph, com programação assistida por IA, dezembro de 2026.
Tipografia local em WOFF2 via Fontsource, sob SIL OFL 1.1:
[Cinzel](https://fontsource.org/fonts/cinzel) ([licença](../../portal/web/public/fonts/OFL-Cinzel.txt))
e [Crimson Pro](https://fontsource.org/fonts/crimson-pro) ([licença](../../portal/web/public/fonts/OFL-CrimsonPro.txt)).

Para atualizar as vistas após mudanças nas cenas 3D, a partir da raiz,
com Godot 4.5.1, Python e Pillow:

```bash
capturas=$(mktemp -d)
godot --path apps/game/client --resolution 1920x1080 --script ../art/portal.gd -- "$capturas"
python apps/game/art/portal.py "$capturas"
npm --prefix apps/portal/web run assets:export
npm --prefix apps/portal/web run assets:check
```

## Personagens e equipamento

### Estudo de 22/12/2026 · Guerreiro, espada e lobo

O lobo deste estudo continua no jogo. O Guerreiro jogável agora é o
[Guerreiro ilustrado](#guerreiro-ilustrado). Os modelos `Knight` e `Armory`
e suas texturas ficam disponíveis para consulta, fora da exportação Web.

Compare a [versão anterior](review/combate-high.jpg) e o [estudo](review/estudo-high.jpg)
com a mesma câmera, iluminação e fase do ataque na praça. A [vista de jogo](review/estudo-praca.jpg)
mostra a distância normal da câmera, sem a HUD. As aproximações usam a luz de Solmar:
[rosto](review/estudo-rosto.jpg), [corpo](review/estudo-corpo.jpg),
[perfil](review/estudo-perfil.jpg), [espada](review/estudo-espada.jpg),
[golpe](review/estudo-golpe.jpg), [lobo](review/estudo-lobo.jpg),
[focinho](review/estudo-focinho.jpg) e [bote](review/estudo-bote.jpg).
A [sequência](review/estudo-sequencia.jpg) sincroniza quatro fases relativas
das duas animações para inspeção, da esquerda para a direita. No jogo, os
eventos do servidor disparam o golpe e o bote de forma independente.

O [gerador do Guerreiro](pilot.py) adapta a malha de roupa e a cabeça do MakeHuman
ao esqueleto de `Warrior.blend`. O Soldado mantém `Warrior.glb`. Os clipes de
locomoção continuam os originais. O ataque em `traveler.gd` combina preparação,
avanço do pé, rotação da coluna e recuperação, seguindo o encaixe `Weapon.R`.
As duas abas do traje acompanham as coxas. A [armadura e a espada](armory.py)
repetem a rosácea da cidade. A lâmina tem UV própria e usa uma textura de
normal tangente (RG) e rugosidade (B) para o polimento e as gravações.

O [gerador do lobo](wolf.py) preserva a cadeia de ossos do quadrúpede, elimina
os controles de edição, adapta as proporções e acrescenta mandíbula, focinho,
olhos, orelhas, patas e pelagem. A pelagem curta usa UV na pele. As mechas
externas usam planos com recorte por transparência e os pesos da pele.
O [movimento](../client/wolf.gd) usa o mesmo evento de ataque do servidor.
O deslocamento de ataque é só visual. O alcance e as posições do servidor
permanecem os mesmos.

| Triângulos na malha fonte | Versão anterior | Estudo `77028c84` | Jogo atual |
| --- | ---: | ---: | ---: |
| Guerreiro completo com arma e manto | 107.152 | 110.822 | 61.600 |
| Lobo | 68.732 | 26.364 | 26.364 |

O Guerreiro do estudo inclui 18.198 triângulos em `Knight.glb`, 90.704 em
`Armory.glb` e 1.920 no manto. O Godot gera
níveis de detalhe na importação. Os números acima precedem essa seleção.
O catálogo anterior permanece disponível para comparação.
Ainda avaliar custo de transparência e
animação com vários jogadores, recortes do traje, cabelo, expressão e contato
das patas durante o bote. As poses de combate são procedurais.

**Fontes recebidas em 21–22/12/2026**, com uso e adaptação permitidos sob
[CC0 1.0](CC0.txt), inclusive no cliente Web, em capturas e em distribuição comercial:

- [MPFB](https://github.com/makehumancommunity/mpfb2/tree/30c159e4632ce72a6c0c6ec9650987cf432608cc/src/mpfb/data)
  e [recursos de sistema MakeHuman](https://static.makehumancommunity.org/assets/assetpacks/makehuman_system_assets.html)
  (Data Collection AB, Joel Palmius, Jonas Hauquier e comunidade MakeHuman):
  base, deformações e pesos em `Knight.glb`; pele recortada e barba em `visage.jpg`;
  cabelo `short01`, olhos `low-poly` com `green_eye`, sobrancelhas `eyebrow004`
  e cílios `eyelashes01` em `Knight.glb`, `locks.png`, `iris.png`, `brows.png` e
  `lashes.png`. [Termos das bases](https://static.makehumancommunity.org/mpfb/faq/use_in_closed_source.html).
- [Wolf Low Poly (Rigged)](https://opengameart.org/content/wolf-low-poly-rigged)
  de crownjoshua, arquivo `Wolf/Rigged/Wolf.blend` adaptado em `Direwolf.glb`.
- `Armory.glb`, `temper.png`, `pelt.png`, `tuft.png`, animações de combate
  e adaptações: Toph, com programação assistida por IA. Nenhum arquivo de
  *Riders of Icarus* integra os modelos.

[pilot_sources.py](pilot_sources.py) fixa as URLs e verifica SHA-256 antes
de usar os arquivos. Para regenerar o estudo com o Guerreiro anterior, use a
revisão `77028c84` com Python 3.11 e Godot 4.5.1. Na versão atual, as câmeras
de `study.gd` e `field.gd` acompanham o Guerreiro ilustrado.

```sh
cache="$HOME/.cache/toph/pilot"
python3 apps/game/art/pilot_sources.py "$cache"
for script in pilot armory wolf; do
  uv run --python 3.11 --with bpy==4.3.0 --with 'numpy<2' --with pillow python "apps/game/art/$script.py" "$cache"
done
bash apps/game/export-web.sh
godot --path apps/game/client --resolution 1100x1200 --script ../art/study.gd
godot --path apps/game/client --resolution 1600x1000 --script ../art/field.gd -- estudo
```

### Versão anterior e demais classes

[Antes e depois](review/comparacao.jpg) · [Nove classes em Solmar](review/viajantes.jpg) ·
[Armas](review/armas.jpg) · [Bestiário](review/bestiario.jpg) ·
[Praça com criaturas](review/praca-combate.jpg) · [Comparação de gráficos](review/qualidade.jpg) ·
[Rostos e trajes](review/retratos.jpg) · [Mantos](review/costas.jpg) ·
[Rifle do Soldado](review/rifle.jpg) · [Recompensa no chão](review/coleta.jpg) ·
[Configurações](review/opcoes.jpg) · [Balanceamento](review/balanceamento.jpg).

O script [travelers.py](travelers.py) usa as seis cenas originais de personagens
do catálogo abaixo. Recorta cabeça e mãos, remove as normais planas, subdivide
os corpos e exporta os seis GLBs com as animações. O script também constrói
`Finery.glb` com rostos, cabelo, luvas, golas, ombreiras, cintos, botas, grevas e armas do Toph.
Os cortes de roupa e adornos ficam em [costumes.py](costumes.py).
[bestiary.py](bestiary.py) gera `Bestiary.glb` com partes articuladas para
lobo, ave, javali e dragão. `beast.gd` anima os pivôs em função do ataque e do dano.
O Blender grava o escurecimento nas junções nas cores dos vértices.
[surfaces.py](surfaces.py) produz os quatro canais de textura usados por
`surface.gdshader` e a prancha dos brasões do portal para o bordado dos mantos.
Os desenhos e malhas novos são originais. As [imagens de Riders of Icarus](https://store.steampowered.com/app/442080/)
serviram de referência para a variedade de silhuetas e materiais.
Os contornos e a pintura de vértices são editáveis no script; o Blender pode
importar o GLB para inspeção. Para reproduzir a exportação a partir da raiz:

```sh
uv run --python 3.11 --with bpy==4.3.0 --with 'numpy<2' python apps/game/art/travelers.py
uv run --python 3.11 --with bpy==4.3.0 --with 'numpy<2' python apps/game/art/bestiary.py
uv run --with numpy --with pillow --with cairosvg python apps/game/art/surfaces.py
bash apps/game/export-web.sh
godot --path apps/game/client --resolution 560x576 --script ../art/portraits.gd
godot --path apps/game/client --resolution 440x640 --script ../art/portraits.gd -- costas
godot --path apps/game/client --resolution 560x700 --script ../art/portraits.gd -- armas
godot --path apps/game/client --resolution 912x600 --script ../art/portraits.gd -- bestiario
godot --path apps/game/client --resolution 1600x1000 --script ../art/field.gd
```

As pranchas de classes seguem a mesma ordem: Guerreiro, Arqueiro e Soldado;
Ladino, Sacerdote e Guardião; Mago, Magician e Idol. A comparação mostra
três classes de `b9019ffe` e duas revisões, com iluminação de estúdio e
enquadramento ajustado na última para acomodar os acessórios.

`field.gd` registra a praça sem HUD e isola um ataque para comparar as
opções de gráficos no Godot nativo, na mesma pose e sob a luz da cidade.
[Alto, 100%](review/combate-high.jpg): 1600 × 1000, sombras até 57 m.
[Baixo, 75%](review/combate-low.jpg): 1200 × 750 ampliados para 1600 × 1000,
sem sombras do sol. No navegador, MSAA fica desligado e o mapa de sombras
tem lado de 2048 em vez de 4096. O portal inicia em alto e 100%.

`equipment.gd` seleciona base, cor, arma e corte do manto. `traveler.gd` usa
`Head`, `Torso`, `Hips`, `Foot.L/R`, `Fist.L/R` e `LowerLeg.L/R` na pose de repouso para posicionar
as peças. A arma acompanha `Weapon.R`; no Soldado os dois braços seguem o rifle por cinemática
inversa. Preserve os nomes e a escala dos ossos nas variações futuras.

### Guerreiro ilustrado

[Corpo inteiro](review/guerreiro-corpo.jpg) · [Rosto](review/guerreiro-rosto.jpg) ·
[Costas](review/guerreiro-costas.jpg) · [Golpe](review/guerreiro-golpe.jpg) ·
[Corrida](review/guerreiro-corrida.jpg) · [Câmera de jogo](review/guerreiro-praca.jpg) ·
[Estocada em câmera lenta](review/guerreiro-estocada.webp) ·
[Entrada no reino pelo Chromium](review/guerreiro-web.jpg).

O Guerreiro usa `Vanguard.glb`. O Soldado continua com `Warrior.glb`.
As pranchas coletivas acima mostram a versão anterior. [warrior.py](warrior.py)
mantém o esqueleto e os clipes Idle, Walk e Run de `Warrior.blend` (Quaternius,
[CC0](CC0.txt)) e substitui todas as malhas. O novo rosto, o cabelo, o traje e
a espada são do Toph. O desenho de [warrior_face.py](warrior_face.py) vai para
`portrait.png` (1024 × 1024), projetado no rosto por UV. O restante usa cor por
vértice, oclusão calculada na geração e [luz em faixas](../client/illustration.gdshader).
O manto conserva o bordado e o brasão de classe. O cliente anima o golpe ao
receber `actionTick`; o servidor continua decidindo alcance e dano.

Para reproduzir em CPU na raiz do repositório, com Godot 4.5.1:

```sh
uv run --python 3.11 --with bpy==4.3.0 --with 'numpy<2' --with pillow python apps/game/art/warrior.py
godot --headless --path apps/game/client --import
godot --path apps/game/client --resolution 960x1080 --script ../art/warrior.gd -- rosto corpo costas golpe corrida
godot --path apps/game/client --resolution 1440x900 --script ../art/warrior.gd -- praca
```

As câmeras de detalhe usam a praça e sua iluminação. A captura local desativa
a brisa do manto e oculta o mapa. A captura Web mantém o HUD, as criaturas e
o mapa. Use `--archetype warrior --screenshot guerreiro-web.jpg` com
`apps/game/tests/browser.py` para reproduzi-la no reino de teste.

Para revisar a estocada, o script avança a animação em passos de 1/36 s.
O WebP reproduz esses quadros a 1/3 da velocidade, com uma pausa entre golpes.

```sh
frames=$(mktemp -d)
godot --path apps/game/client --resolution 784x540 --script ../art/warrior.gd -- sequencia "$frames"
uv run --with pillow python - "$frames" <<'PY'
import sys
from PIL import Image
frames = [Image.open(f"{sys.argv[1]}/{i:02d}.png").convert("RGB") for i in range(24)]
frames[0].save("apps/game/art/review/guerreiro-estocada.webp", save_all=True,
               append_images=frames[1:], quality=88, loop=0, duration=[83]*23+[650])
PY
```

São 61.600 triângulos antes dos níveis de detalhe do Godot: 50.132 no
traje e corpo, 5.120 no rosto, 4.428 na espada e 1.920 no manto. O rosto
tem expressão fixa. As placas têm vínculo rígido por osso e a aba do
casaco intercepta a bolsa na corrida. Ainda falta medir o tempo por quadro com
vários jogadores e em aparelhos móveis.

### Critérios de avaliação do estudo anterior

Antes de expandir as nove classes, avaliar um Guerreiro, sua espada e um lobo
na praça. Usar a câmera de jogo, uma vista de perfil e uma aproximação do
rosto. Conferir a transferência de peso dos pés ao punho no golpe, o apoio
das patas no pouso, a deformação de ombros e quadris e o sentido dos pelos.
Comparar pele, tecido, couro e aço sob a mesma luz. Os modelos atuais ainda
usam volumes estilizados e animações de ataque procedurais.
Para cada nova base, registrar a licença, conferir o formato de intercâmbio,
os mapas de superfície e os níveis de detalhe e medir o custo no navegador.

Referência de custo na versão anterior, antes da seleção de nível de detalhe
pelo Godot: 107.152 triângulos para o Guerreiro (20.000 no corpo, 85.232
nas peças e espada, 1.920 no manto) e 68.732 para o lobo. Contagem dos
índices das primitivas dos GLBs dividida por três. A cabeça e a gola do
Guerreiro, juntas, usam 56.080. As peças de `Finery.glb` e `Bestiary.glb`
usam cor por vértice e projeção de textura compartilhada. Um teste de
substituição deve incluir mapas específicos de cor, normal e rugosidade
para a anatomia e as dobras de cada modelo.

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
e o vazio. Importe os mapas sem perdas. [charts.py](charts.py) traça os
contornos vetoriais desses dados para o minimapa. A carta da praça de Solmar
é editada diretamente em `client/atlas/charts/solmar.svg`. O Godot sobrepõe
lotes, saídas e personagens nas coordenadas do jogo.

Na raiz, com Python 3.11, NumPy 1.26.4, Pillow 13 e Godot 4.5.1:

```sh
python apps/game/art/world.py
uv run --with opencv-python-headless python apps/game/art/charts.py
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
  `idoll` divide a base com `archer` e `magician` com `wizard`. O Soldado
  usa `Warrior.glb`; o Guerreiro usa o mesmo esqueleto em `Vanguard.glb`.
  Não há variantes por gênero nesta arte.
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
