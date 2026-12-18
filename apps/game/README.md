# Cliente 3D do Toph

Um único projeto **Godot 4 com GDScript** compartilhará cenas, conta e personagens.
Esta é a arquitetura escolhida. Ainda não há projeto executável nem medições.

## Plataformas

| Destino | Distribuição prevista | Validação específica |
|---|---|---|
| Navegador | WebAssembly, WebGL 2 e Compatibility, inicialmente sem múltiplas threads | Download inicial, memória, início do áudio após interação e retorno à aba |
| Windows e Linux | Executáveis nativos em [pacotes da Steam](https://partner.steamgames.com/doc/store/application/depots) separados por sistema, dados comuns quando compatíveis | Instalação, atualização, teclado, mouse e controle em ambos |
| Android | Aplicativo nativo com controles por toque | Áreas seguras, calor, bateria e reconexão |
| iOS e iPadOS | [Exportação nativa](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_ios.html) em macOS com Xcode | Assinatura, toque e suspensão em dispositivo físico |

A [exportação web](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html)
do Godot 4 exige Compatibility e não suporta C#. Por isso adotamos GDScript
e um perfil visual comum leve. Ampliar sombras, partículas e distância de visão
nos executáveis conforme as medições.

## Conta, mundo e conteúdo

1. Manter o [portal](../portal/web/README.md) separado. Obter da API um ticket
   de uso único e mantê-lo em memória. Usar a mesma identidade em todas as plataformas.
   Manter credenciais em memória ou no armazenamento seguro da plataforma.
   Toda escrita passa pelos serviços Rust. Nunca acessar o SurrealDB pelo cliente.
2. Conectar por WSS ao [servidor Rust](../../backend/README.md) com JSON conforme
   os [contratos](../../.claude/docs/api-contracts.md). Enviar `authenticate`,
   `enter_world` e `move`. Interpolar os estados recebidos em `snapshot` entre
   atualizações do servidor, que roda a 20 Hz por padrão.
3. Mapear os dois eixos atuais ao chão da cena. Para voo livre, o servidor precisará
   validar altitude e colisões e persistir a posição tridimensional.
4. Iniciar com recursos comuns e a região inicial. Planejar [pacotes por região](https://docs.godotengine.org/en/stable/tutorials/export/exporting_pcks.html)
   com cache por versão. Carregar apenas pacotes oficiais verificados e compatíveis.
   A [infraestrutura](../../backend/infra/README.md) ainda precisa dessa extensão no R2.

## Arte e interface

- Fantasia estilizada em jade, dourado e azul-petróleo. Estudar a organização de
  telas no [Game UI Database](https://www.gameuidatabase.com/). Criar HUD próprio
  em Godot, sem copiar telas nem recursos do portal.
- Produzir um módulo por vez no Blender. Guardar fonte .blend, escala, pivô,
  encaixes e variantes. Criar materiais no Krita ou Material Maker. Exportar
  [glTF/GLB](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_3d_scenes/available_formats.html)
  com normais e animações. Versionar binários via Git LFS.
- Compartilhar um esqueleto humanoide entre classes e equipamentos intercambiáveis.
  Criar esqueletos próprios para montarias e criaturas. Avaliar [Quaternius](https://quaternius.com/packs/universalanimationlibrary.html)
  e [Mixamo](https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html) em protótipos.
- Apresentar capturas reais, fonte editável, GLB e créditos. Aguardar aprovação
  visual explícita do Fernando antes de testes técnicos, otimização, commit ou PR
  de arte exploratória. Depois medir níveis de detalhe por distância, instâncias
  repetidas, iluminação pré-calculada e compactação de texturas.

## Música, efeitos e direitos

Compor temas regionais. Em Aurora, experimentar harpa e flauta na praça,
cordas na exploração e percussão em combate. Guardar o projeto e as faixas.
Preparar pontos de repetição e transições para AudioStreamInteractive.
Exportar efeitos curtos em WAV e músicas e ambientes longos em Ogg Vorbis.
No navegador, comparar o modo Sample, que limita efeitos, com Stream,
que pode aumentar a latência.

| Fonte | Critério |
|---|---|
| [Spitfire Audio](https://support.spitfireaudio.com/en/articles/11815239-are-spitfire-audio-sample-libraries-royalty-free-and-can-i-use-them-on-commercial-recordings) | Distribuir a composição renderizada. Manter a biblioteca de instrumentos fora do pacote. |
| [Sonniss GDC](https://sonniss.com/gdc-bundle-license/) e [Kenney](https://kenney.nl/assets/interface-sounds) | Usar efeitos conforme os termos específicos do pacote. |
| [CC0](https://creativecommons.org/publicdomain/zero/1.0/) e [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | Preferir CC0. Em CC BY, creditar autor, origem, licença, avisos exigidos e alterações. |

Registrar por arquivo autor, URL, data, cópia dos termos, modificações, uso
de IA e destinos autorizados. Excluir material sem autorização comercial.
Conferir direitos sobre composição e gravação para jogo, trailers e venda
separada da trilha. Revisar a [declaração da Steam](https://partner.steamgames.com/doc/gettingstarted/contentsurvey)
para conteúdo com IA antes da publicação.

## Primeira validação proposta

Na Praça de Aurora, reunir portal, barraca, vegetação, personagem, criatura,
câmera em terceira pessoa e ambiente sonoro. Após aprovação visual, conectar
dois jogadores em plataformas diferentes e conferir movimento, reconexão e
persistência. Medir tempo até jogar, download, memória, fluidez e bateria.
Metas iniciais de 60 FPS no computador e 30 FPS em celular intermediário,
ainda sem resultados.
