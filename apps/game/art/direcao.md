# Solmar · Direção de arte e encaixes

![Praça vista na entrada](review/praca.jpg)

## Leitura em três distâncias

| Câmera | O que precisa aparecer | Como conferir |
|---|---|---|
| [25 m](review/panorama.jpg) | Caminho livre da praça à arcada, alternância das copas, telhados em planos sucessivos | Compare as silhuetas contra o céu. Preserve o vão central e as pontas das torres. |
| [12 m](review/praca.jpg) | Personagem no terço inferior, sol da fonte, bancas nas laterais e bairro distante pelo arco | Na origem, oriente a câmera para −Z. Nenhum toldo ou cordão de bandeiras deve atravessar a fonte. |
| [6 m](review/feira.jpg) e mais perto | Encaixes das ripas, ferragens, bordas de tecido, rebites e relevo da pedra | Ande ao longo da fachada e procure peças flutuando, cintilação, sombras interrompidas e texturas esticadas. |

## Forma, luz e materiais

Use proporções humanas. A referência é um viajante de cerca de 1,9 m. Mantenha
beirais curvos, cumeeiras altas, arcos de meio ponto e ferragens estreitas.
Repita o sol em escalas diferentes: bacia e astrolábio na praça, rosáceas nas
arcadas, espelho da fechadura na entrada e bordado no manto. Nos ornamentos
circulares, intercale raios longos e curtos, com os quatro principais em cruz.

| Cor de vértice (sRGB) | Uso |
|---|---|
| `#F1E7D3`, `#FFF1D8` | Cantaria, reboco e faces claras em áreas grandes |
| `#AA805E`, `#644C3F` | Madeira aparente, vigas e apoios sob o beiral |
| `#418685`, `#34444A` | Jade e azul-petróleo em telhas, tecido, fundos de medalhões |
| `#BE5336`, `#47549E`, `#EA952D` | Variações locais de cobertura: cobre, anil e mel |
| `#AE8452`, `#E5BD79` | Bronze nas juntas e ouro nas bordas e raios |

A cor final inclui a textura, a cor de vértice, a luz e o mapeamento de tons.
Compare peças sob a mesma luz da [cena](../client/main.tscn). Reserve emissão
para chama, vidros iluminados e núcleo do sol. Mantenha a sujeira perto do chão
e luz quente lateral com preenchimento frio nas sombras. Para novos materiais,
use albedo sem sombra projetada, normal OpenGL, UV contínua e mipmaps.

## Oficina de fachadas

![Quatro combinações no mesmo enquadramento](review/oficina.jpg)

Instancie [casa.tscn](../client/solmar/casa.tscn) no Godot. No inspetor, troque
fachada, telhado, toldo, presença da sacada e lado da chaminé. A prévia é
reconstruída pelo [script da casa](../client/solmar/casa.gd). A cidade usa os
mesmos encaixes. A tabela `ROOFS` em `city.gd` escolhe as combinações padrão.

Coordenadas locais do Godot, em metros: X lateral, Y vertical e +Z para a rua.
As peças da [Oficina](Oficina.blend) usam origem de encaixe. Remova a
translação usada para exibir os objetos lado a lado antes de exportar.

| Peça | Origem na casa (X, Y, Z) | Restrição |
|---|---|---|
| `mare`, `coral`, `noite`, `mel` | 0, 0, 0 | Base de 8 × 7 m. Altura até o beiral: 6,25 / 6,70 / 6,10 / 6,45 m, respectivamente. |
| `longe_*` | 0, 0, 0 | Mesma silhueta da fachada próxima. Simplifique os caixilhos e as flores; preserve o alinhamento da torre e das vigas. |
| `telhado_jade`, `telhado_cobre`, `telhado_anil`, `telhado_mel` | 0, beiral, 0 | Cumeeira ao longo de Z, 4,15 m acima do beiral. |
| `chamine` | ±2, beiral, −1,5 | Espelhe a posição. Preserve a saída acima da água do telhado. |
| `sacada` | 0, 3,45, 3,59 | Avanço de aproximadamente 1 m; ferragens visíveis até 55 m. |
| `portal` | 0, 0,02, 3,62 | Sobreporta, soleira e ferragens de aproximação até 35 m. |
| `toldo_jade`, `toldo_cobre` | ±2,64, 2,42, 3,62 | Par de 2,36 m de largura. A opção `sem` retira os dois. |
| `rosacea` | ±5,67, 12,68, ±2,11 na arcada | Gire o verso em 180° em Y. Mantenha a face decorada para fora. |

O piso e os obstáculos permanecem na [planta](../client/assets/solmar/layout.txt).
Se uma peça mudar a projeção da base, ajuste as meias extensões globais e
recompile o servidor. As arcadas têm apoios na planta e colisão de câmera
no [conjunto](../client/solmar/arcada.tscn). A passagem inferior é livre.

A 48 m da câmera, o Godot alterna entre os dois modelos de fachada, com
margem de 3 m para evitar trocas sucessivas. Cada fachada detalhada tem
23.956 ou 24.940 triângulos no GLB; a distante, 1.952 ou 2.668. Esses números
excluem as peças intercambiáveis. Confira a transição caminhando nos dois
sentidos pela avenida, com atenção às janelas e ao contorno dos telhados.

Para atualizar a prancha e as cinco vistas após importar os GLB, use, na
raiz do repositório, com janela de 1440 × 900:

```sh
godot --path apps/game/client --script ../art/catalog.gd
godot --path apps/game/client --script ../art/review.gd
```
