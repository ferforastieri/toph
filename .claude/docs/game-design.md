# Visão do jogo: Toph

Este documento reúne o que está definido publicamente no repositório sobre o
jogo. Onde ainda não há decisão registrada, a lacuna aparece explicitamente em
vez de ser inventada.

## Identidade

- **Toph** é um MMORPG de fantasia brasileiro, em reconstrução com código
  próprio, mantendo identidade, mapas, personagens e mecânicas originais.
- Slogan: **"O céu não é o limite."**
- Frases de chamada: "Atravesse o grande portal", "O chamado dos reinos",
  "Abra sua passagem".
- Direção visual: jade/verde-água, dourado e azul-petróleo escuro, com a
  praça de Solmar, vistas das regiões e detalhes dos brasões na interface.
- Idiomas do portal: português, inglês e espanhol.

## Mundo

- Mundo persistente e compartilhado: mapas, cidades, NPCs, criaturas, missões e
  portais.
- "Jornadas pelos céus": montarias, fellows e regiões suspensas fazem parte da
  identidade preservada.
- Cada região é um hub 3D explorável. As 15 regiões mapeadas nas referências
  visuais locais (`inspiration/`, fora do git):

| Região | Referência de estudo |
|---|---|
| Aurora | Altador |
| Umbra | Haunted Woods |
| Feralia | Tyrannia |
| Sapientia | Brightvale |
| Solmar | Neopia Central e Roo Island |
| Astralis | Virtupets e Kreludor |
| Corsária | Krawk Island |
| Faeloria | Lutari Island e Faerieland |
| Palmara | Mystery Island |
| Maréa | Kiko Lake e Maraqua |
| Valdoria | Meridell |
| Ignis | Moltara City |
| Nivalis | Terror Mountain |
| Kharun | The Lost Desert |
| Serena | Shenkuu |

As imagens de inspiração servem só para composição, densidade e paleta. Nada
delas entra no build, no runtime ou nos assets do jogo.

## Reinos

- Reinos são mundos de jogo independentes, com nome, região e estado
  (disponível/manutenção), expostos pela API em `/v1/game-servers`.
- Sistemas planejados, ainda não implementados: **clãs**, **guerras** e
  **territórios**.

## Classes (as oito)

"Salão dos Oito" tem progressão completa até o nível 110. Cada classe tem um
brasão que evolui em 11 formas ("Uma identidade. Onze conquistas.").

| Classe | Papel | Alcance | Ritmo | Especialidade |
|---|---|---|---|---|
| Guerreiro | Ofensiva frontal | Corpo a corpo | Direto e intenso | Armas pesadas |
| Guardião | Proteção | Corpo a corpo | Seguro e calculado | Defesa do grupo |
| Ladino | Dano oportunista | Curta distância | Ágil e técnico | Mobilidade |
| Sacerdote | Suporte | Média distância | Tático e atento | Recuperação |
| Mago | Magia ofensiva | Longa distância | Preparado e explosivo | Controle arcano |
| Arqueiro | Ofensiva à distância | Longa distância | Fluido e preciso | Posicionamento |
| Idol | Suporte versátil | Média distância | Expressivo e adaptável | Fortalecimento |
| Magician | Magia versátil | Média distância | Criativo e variável | Artifícios (cristais) |

Os identificadores usados no código são `warrior`, `guardian`, `thief`,
`priest`, `wizard`, `archer`, `idoll` e `magician`.

## Progressão

- Nível máximo **110**, com 11 marcos de prestígio:

| Nível | Prestígio |
|---|---|
| 10 | Bronze |
| 20 | Prata |
| 30 | Ouro |
| 40 | Platina |
| 50 | Topázio |
| 60 | Ametista |
| 70 | Obsidiana |
| 80 | Jade |
| 90 | Rubi |
| 100 | Fernandium |
| 110 | Miriamita |

## Conta e personagens

- Conta: nome de 3 a 32 letras/números; senha de 10 a 200 caracteres.
- Sessão de até 30 dias em cookies `HttpOnly` no portal; login/cadastro com
  Turnstile.
- Até **4 personagens** por conta.
- Personagem: nome de 3 a 24 letras/números, classe, gênero masculino/feminino,
  nível e indicadores de vida e mana. A HUD mostra percentuais, inicialmente
  cheios. Máximos absolutos, dano, consumo e regeneração continuam em aberto.
- Exclusão de personagem com carência de **7 dias**, cancelável/restaurável.

## Em preparação (planejado)

- Clãs, guerras e territórios.
- Shop de itens cosméticos e serviços de conta; Trade (trocas e economia).
- Fórum da comunidade.
- Combate, NPCs, missões e instâncias: o game server atual tem movimento,
  visibilidade e persistência de posição/snapshots; o restante do mundo ainda
  não está implementado.

## Lacunas (não inventar)

- Lore: origem de Toph, história, divindades, facções, NPCs, cidades dentro das
  regiões e cronologia.
- Gameplay: modelo de combate, atributos, fórmula de XP, skills de cada classe,
  PvE/PvP, instâncias, itens, crafting, economia e regras de montarias/fellows.
- Decisões em aberto: se "Idol" e "Magician" ficam em inglês, se "Salão dos
  Oito" é lugar do mundo ou só nome de seção, e se existem raças jogáveis.

## Cliente 3D

O projeto Godot 4 em GDScript começa no navegador com a praça, as ruas e
a orla de Solmar. Windows e Linux via Steam, Android e iOS continuam previstos.
O [guia de produção](../../apps/game/README.md) define a integração com Rust,
arte modular, música e licenças.
