# Mapa de responsabilidades do Toph

A [issue 40](https://github.com/ferforastieri/toph/issues/40) acompanha as entregas. Este mapa descreve o código que existe. As metas de desempenho, a troca do transporte e a direção de arte têm critérios de aceite próprios.

## Onde fazer cada mudança

| Mudança | Fonte principal | Verificação |
|---|---|---|
| Conta, personagem, reino, notícia ou ingresso HTTP | `shared/api-contracts` (crate `toph-protocol`), handlers em `backend/services/api/src/routes/`, consumo em `apps/portal/src/api/` | Testar a resposta da API e o consumidor do portal |
| Entrada pelo botão Jogar | `shared/api-contracts/src/play.rs`, produtor em `view/play.rs`, consumidor em `game-core/src/bootstrap.rs` | Usar somente o ingresso curto. Nunca registrar o objeto de entrada ou o token |
| Classe e limites dos atributos | `shared/game-data`, domínio em `backend/crates/domain`, editor em `apps/portal/src/balance.rs` | Cada atributo aparece uma única vez no editor das nove classes |
| Movimento, terreno e colisão | `shared/simulation` | Rodar os testes de simulação, predição local e autoridade do servidor com os mesmos dados |
| Mensagens, canal e replicação | `shared/game-protocol` | Alterações binárias exigem atualizar servidor e cliente juntos, versionar ambos os URLs em `view/play.rs` e repetir o teste multiplayer |
| Banco e auditoria | `backend/crates/persistence/src/store/`, um módulo por assunto | Validar o esquema, as consultas e a recuperação em ambiente isolado |
| Serviços, pacote e inicialização | `infra/`, Dockerfiles nos serviços e no portal, workflows em `.github/` e `.gitea/` | Usar a raiz como contexto de build e validar também os caminhos de rollback |

## Limites das dependências

O workspace da raiz reúne os serviços e bibliotecas compartilhadas. Portal e cliente têm arquivos de versões próprios para separar o servidor HTTP, o Bevy sem janela e o cliente gráfico. O launcher é compilado separadamente. A API e o servidor de jogo acessam o mesmo SurrealDB. Nenhum aplicativo importa um serviço ou acessa o banco diretamente.

```mermaid
flowchart TD
    Portal --> HTTP[shared/api-contracts]
    Portal --> Dados[shared/game-data]
    Cliente --> HTTP
    Cliente --> Protocolo[shared/game-protocol]
    Protocolo --> Simulacao[shared/simulation]
    Cliente --> Simulacao
    API --> HTTP
    API --> Dados
    Jogo[Servidor de jogo] --> Dados
    Jogo --> Protocolo
    Jogo --> Simulacao
    Jogo --> Persistencia
    API --> Persistencia
    Persistencia --> Dominio
    Dominio --> Dados
    Download --> HTTP
```

As setas representam importações diretas relevantes. O diagrama omite bibliotecas externas e serviços auxiliares. Execute `python3 tools/check-architecture.py` na raiz. A verificação percorre os manifests Cargo, rejeita dependências locais entre camadas incompatíveis e compara Bevy e Lightyear nos arquivos de versões. O Cargo valida ciclos durante a compilação.

## Fluxos de execução

- **Portal**. O roteador em `src/lib.rs` compõe páginas e ações. A sessão trata autenticação e cookies. Os módulos de conta, acesso, jogo e administração consomem o cliente HTTP. Em `view/`, documento, layout, componentes e apresentação de prestígio são reutilizáveis.
- **Cliente**. O ponto de entrada registra os plugins. `game-net` isola transporte, sessão, captura de comandos, predição e diagnóstico. `game-world` organiza câmera, terreno e cena. `game-character` separa atores, animações, materiais, recursos, recompensas e nomes. `game-ui` separa painel, mapa, janelas, configurações, toque e conexão. A UI solicita ações e exibe o estado confirmado.
- **Servidor**. Em `backend/services/game/src/game/`, a conexão só recebe replicação após autenticação e reserva do personagem. O passo fixo de 60 Hz ordena movimento, ataque, itens, criaturas, temporizadores, progresso e enfileiramento de gravações. As fórmulas e a seleção de alvo em `combat.rs` independem da conexão. O banco fica fora do passo fixo.
- **Privacidade**. Vida, mana, nível e ação são públicos após a autenticação. `PlayerProgress` fica fora do registro de componentes replicados. Cada mudança gera um evento confiável dirigido à conexão dona do personagem. O servidor confere dono e validade antes de entregar uma recompensa. A posição é específica do reino e do mundo. O progresso econômico acompanha o personagem.

## Limites desta entrega

A base ainda atende o jogo por WebSocket. A etapa de rede da #40 deve substituí-lo por WebTransport exclusivo. Isolamento completo de reinos em tempo real, filtro por distância, confirmação de persistência, controles adicionais, inventário e equipamentos dependem das etapas seguintes. Não considerar a renderização atual uma aprovação de arte. Preservar os assets até a substituição aprovada.
