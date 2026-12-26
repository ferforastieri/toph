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
- Clãs persistem entre sessões. Guerras e territórios continuam em planejamento.

## Classes (as nove)

O painel de classes mostra a progressão até o nível 110. Cada classe tem um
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
| Soldado | Atirador | Longa distância | Preciso e cadenciado | Rifle, câmera alternável |

Os identificadores usados no código são `warrior`, `guardian`, `thief`,
`priest`, `wizard`, `archer`, `idoll`, `magician` e `soldier`.

## Primeiro combate PvE

Quatro criaturas fixas na praça de Solmar por reino. A criatura reage ao
último atacante após um segundo, ataca a cada dois e perde o alvo se houver
obstáculo, distância superior a 40 m, queda ou saída. Reaparece em 12 s.
O personagem recupera vida após cinco segundos sem dano; ao cair, fica
imóvel por cinco segundos e volta com vida e mana cheias.

Quem desfere o último golpe vê a recompensa no chão por 90 s ou até sair.
Só a coleta a até 3 m credita XP, cristais e, nas criaturas que usam magia,
uma poção. Cada coleta dá 25 XP antes dos bônus. Subir de nível custa
`100 × nível atual`; o excedente passa ao próximo até o limite 110.
Uma poção recupera um terço da vida máxima. São parâmetros iniciais do PvE.

O painel ajusta [26 atributos por classe](../../shared/game-data/src/balance.rs).
Vida e mana máximas, ataques e defesas crescem linearmente com o nível.
Ataque básico usa ataque físico; habilidade consome mana e usa ataque mágico.
A precisão contra as criaturas atuais perde cinco pontos antes do sorteio.
O dano soma bônus gerais, de caça e de habilidade quando aplicável, depois
aplica crítico. As defesas e reduções atuam sobre os contra-ataques.
O servidor executa [as fórmulas do Toph](../../backend/services/game/src/game/combat.rs).
Referências para categorias de atributos: [guia do MIR4](https://cs.mir4global.com/post/319)
e [notas de atualização](https://forum.mir4global.com/post/2028).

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
  cheios. Os valores atuais e máximos ficam no menu de atributos.
- Exclusão de personagem com carência de **7 dias**, cancelável/restaurável.

## Em preparação (planejado)

- Clãs, guerras e territórios.
- Shop de itens cosméticos e serviços de conta; Trade (trocas e economia).
- Fórum da comunidade.
- NPCs, missões, instâncias e encontros fora da praça.

## Regras aprovadas na #40

- PvP em todo o mundo fora das áreas protegidas. A praça de Solmar é protegida. Nenhum ataque pode atravessar a zona. Em modo pacífico o personagem só revida contra quem o atacou. Em modo hostil pode iniciar o combate.
- Montaria a partir do nível 10, voo a partir do nível 20, teto de teste de 30 m acima do terreno e combate aéreo por distância tridimensional.
- Mercado de jogadores. Trocas diretas apenas dentro do mesmo clã. O preço unitário em cristais deve ficar entre 80% e 120% da mediana das vendas dos últimos sete dias. Sem histórico, não liberar a troca.

### Regras iniciais de Solmar para testes

O servidor usa os atributos do editor da classe e o catálogo em
`shared/game-data/src/skills.rs`. Cada classe tem uma habilidade inicial.
Guardião e Idoll aplicam defesa e inspiração por cinco segundos. O sacerdote
cura. Os três atingem o próprio personagem e aliados vivos do grupo em até
12 m. O ladrão recupera um quarto do dano efetivo. O mago atrasa o próximo
ataque da vítima. As demais classes têm golpes com potências e recargas
diferentes. Os valores de teste ainda precisam de balanceamento.

A praça protege um raio de 14 m em qualquer altura. O direito de revidar
termina ao entrar na praça, morrer ou encerrar a sessão de um dos envolvidos.
A compensação de latência consulta no máximo nove ciclos de posição da vítima.
O servidor verifica a proteção tanto agora quanto na posição consultada.

O primeiro item negociável é uma poção por anúncio. A troca direta exige escolher um jogador do mesmo clã a até 15 m na aba social após definir o preço no mercado. Apenas o destinatário e o anunciante veem a oferta. O servidor confere novamente o clã
de ambos e o preço na compra. Vendas privadas e anúncios sem venda não
influenciam a mediana. Os limites são arredondados para dentro da faixa.
Personagens da mesma conta não negociam entre si. O vendedor pode retirar
a oferta ou receber os cristais depois da venda. O amuleto inicial é
pessoal e acrescenta cinco pontos a cada defesa quando equipado.
Grupos de até cinco são temporários. Convites duram 30 segundos e exigem
até 15 m no mesmo reino para o envio.

O líder do clã pode nomear e rebaixar oficiais, transferir a liderança,
convidar e remover integrantes. Oficiais podem convidar e remover membros
comuns. Antes de sair de um clã com outros integrantes, a liderança deve
ser transferida. Convites pendentes perdem a validade se o remetente
deixar de ter permissão. Ações de gestão também alcançam integrantes offline.

## Lacunas (não inventar)

- Lore: origem de Toph, história, divindades, facções, NPCs, cidades dentro das
  regiões e cronologia.
- Gameplay: habilidades adicionais, masmorras, demais itens,
  crafting e aquisição de montarias/fellows.
- Decisões em aberto: se "Idol" e "Magician" ficam em inglês e se existem raças jogáveis.

## Cliente 3D

O cliente é um workspace **Rust + Bevy 0.20.1** em `apps/game/client/`, compilado
para **WebAssembly/WebGL 2** e servido pelo portal em `/{locale}/jogar`. O
primeiro marco de produção cobre a região piloto **Solmar** definida em JSON no
`toph-simulation`: personagem guerreira com animações (Idle, Walk, Run, ataque,
habilidade, dano, morte, coleta, poção e nível), câmera orbital/primeira pessoa,
movimentação WASD/toque predita e validada pelo servidor, combate PvE, coleta,
loot, XP/nível, poções, HUD, minimapa, mapa, menu/configurações, áudio e
controles de toque em Bevy UI. A rede é Lightyear 0.31 sobre WebTransport a 60 Hz,
com ticket HS256 de uso único. O guia está em `apps/game/README.md` e o plano
completo em `.claude/docs/game-implementation-plan.md`.

Ainda fora do primeiro marco ficam as 15 regiões antigas, crafting e apps nativos/Steam/mobile. A arte de produção será gerada no PC do
Fernando (TRELLIS.2/ComfyUI/Blender) e entra pelo pipeline de assets sem
reescrever o código; o cliente usa assets livres de teste (KayKit CC0, fontes
DejaVu e áudio procedural) até lá.
