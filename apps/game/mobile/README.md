# Cliente mobile

Espaço reservado ao futuro cliente móvel do Toph. Ele pertence à experiência
do jogo e é separado do portal web.

## Limites do módulo

- renderização e interação do jogo em plataformas móveis;
- integração com a API (`/v1/**`) e com o game server WebSocket
  (`wss://toph-game.vira.ia.br/ws`) pelos contratos oficiais;
- assets e otimizações específicos de dispositivo;
- nenhuma escrita direta no SurrealDB.

## Desenvolvimento

Ainda não há engine, toolchain ou comandos de build definidos nesta pasta.
Quando a implementação começar, este README deverá documentar plataformas
suportadas, SDKs, execução, testes, empacotamento e distribuição.

Credenciais e tokens deverão permanecer em memória ou em armazenamento seguro
da plataforma, conforme a finalidade da sessão. Contratos em
[`.claude/docs/api-contracts.md`](../../../.claude/docs/api-contracts.md).
