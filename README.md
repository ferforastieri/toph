# Toph

MMORPG de fantasia em reconstrução com código próprio: mundo persistente,
nove classes, reinos independentes e progressão até o nível 110.

Monorepo com portal, cliente 3D e backend em Rust. O portal é uma aplicação
Leptos SSR servida por Axum; o cliente é um app Bevy compilado para WebAssembly;
o backend é um workspace Cargo com três serviços (`api`, `game`, `download`) e
o SurrealDB como único banco persistente, de coordenação e de memória da IA.

```
toph/
├── Cargo.toml             workspace dos serviços e das bibliotecas compartilhadas
├── apps/
│   ├── portal/            portal Leptos SSR + Axum
│   ├── game/client/       cliente Bevy para WASM/WebGL2
│   └── launcher/          inicializador Windows
├── backend/
│   ├── crates/            domain, security, releases, persistence
│   └── services/          api, game, download
├── shared/                api-contracts, game-data, simulation, game-protocol
├── infra/                 Compose, systemd e administração
├── tools/                 verificação da arquitetura
├── .claude/docs/          documentação normativa (jogo, backend, portal, deploy)
├── AGENTS.md · CLAUDE.md  regras do repositório
└── .github/ · .gitea/     CI no GitHub e deploy no Gitea Actions
```

Consulte o [mapa de módulos e dependências](.claude/docs/architecture.md) antes de alterar contratos, simulação ou infraestrutura.

## Estado de Solmar

O [PR #41](https://github.com/ferforastieri/toph/pull/41) entrega **Solmar**, a primeira
das 15 regiões planejadas. A [issue #40](https://github.com/ferforastieri/toph/issues/40)
continua aberta para acompanhar o restante. O piloto já permite entrar pelo portal,
mudar de reino sem perder a progressão do personagem, explorar, lutar, coletar e negociar.
A posição é salva por reino. A praça bloqueia ataques entre jogadores, inclusive
os que cruzam a área pelo ar. Fora dela, o modo hostil permite iniciar ataques.
No modo pacífico, só se pode revidar contra o agressor. A montaria é liberada no nível 10 e o
voo com combate no nível 20. Consulte as [regras do piloto](.claude/docs/game-design.md#regras-aprovadas-na-40)
e os [controles](apps/game/README.md#controles).

## O que falta

**Antes do merge, validar a conexão pública do jogo.** Definir a hospedagem,
configurar a [rota WebTransport](infra/README.md#webtransport) com certificado
público e HTTP/3 sobre UDP e testar, de uma rede externa, a entrada e a reconexão
com novo ingresso. O jogo não tem alternativa por WebSocket. Mesmo com o portal
e a verificação de saúde funcionando, uma rota UDP bloqueada impede jogar.
Conferir também o [diário persistente e a unidade do servidor](.claude/docs/deploy.md#variáveis-de-produção).

| Frente | O que já foi verificado no piloto | O que falta implementar ou validar |
|---|---|---|
| Conexões e estabilidade | 24 clientes WebTransport locais por 60 s em cada cenário, com mediana de 60 Hz. Com jogadores dispersos, o tráfego recebido por cliente caiu 24,7%. Outro teste usou 16 clientes por 4 min. | Testar 500 conexões por região e 5.000 no total por períodos prolongados. Medir ping regional (meta abaixo de 40 ms), perda, variação, correções, atrasos, filas, CPU, memória e banda. Repetir o convite de clã sob carga após uma falha intermitente. |
| Distribuição | A API encaminha reinos inteiros para processos configurados. A simulação otimizada de 5.000 personagens em dez reinos ficou dentro de 16,67 ms nos 300 ciclos, sem rede, banco, disco ou renderização. | Validar em máquinas distintas e dividir dinamicamente uma região ativa entre servidores, preservando sessão, posição e recompensas na transição. |
| Recuperação | Reserva de sessão, gravação em lotes e recuperação do diário após queda. Compras concorrentes e repetições foram testadas. | Testar falha prolongada do banco, perda do disco e troca de servidor durante a recuperação. Uma queda antes da gravação no diário ainda pode perder progresso. Uma sessão nova pode impedir a recuperação da anterior. |
| Desempenho gráfico | WebGL 2, resolução 3D adaptativa e objetos por proximidade. A variante WebGPU passou pela verificação de compilação. O navegador de teste por software ficou abaixo de 1 FPS. | Executar e otimizar as duas variantes em hardware real. Medir tempo por quadro, memória, carregamento, áudio e controles. Metas de 30 FPS em celular de entrada, 60 em celular e PC intermediários e 120 ou mais em PC potente. |
| Mundo e arte | Solmar usa recursos temporários. A compilação verifica formatos, créditos e limite de 50 MB por variante. | Preparar as outras 14 regiões, pacotes versionados, cache, entrega por região e limites de memória. Produzir e aprovar no PC do Fernando modelos, equipamentos visíveis, animações, materiais, cenários e áudio finais, com fontes e licenças. |
| Combate e economia | Nove classes com uma habilidade inicial por classe, ficha, amuleto, grupos e clãs. O mercado negocia uma poção por anúncio. A troca direta exige o mesmo clã e preço de 80% a 120% da mediana das vendas públicas dos últimos sete dias. Sem histórico, a troca é bloqueada. | Balancear habilidades e atributos, testar combate aéreo e compensação de latência em redes reais, ampliar inventário, equipamentos e itens negociáveis e validar a auditoria das operações. |

Os [cenários de carga](apps/game/README.md#renderização-e-carga) medem separadamente
a simulação e as conexões. As medições acima são locais, da revisão `278184b5`
de 26/12/2026. A capacidade em produção continua em aberto.

**Etapas posteriores ao piloto.** NPCs, missões, masmorras, fabricação de itens,
loja, guerras, territórios, fórum e aquisição de montarias ainda dependem de
definição ou implementação. Clientes nativos para desktop e celular e distribuição
pela Steam também ficam para depois. O launcher Windows atual abre o portal no navegador.
Veja o [plano de implementação](.claude/docs/game-implementation-plan.md).

## Requisitos

- Rust 1.100.1 (`rustfmt`, `clippy` e alvo `wasm32-unknown-unknown`);
- Trunk 0.22.3 e Python 3.11+ para gerar e validar o pacote Web do cliente;
- Docker Engine com Docker Compose v2 (SurrealDB e pilha local);
- Nenhum Git LFS: os assets atuais do jogo são leves (GLB/fontes/áudio) e
  versionados direto no Git.

## Rodar localmente

O caminho recomendado para subir API, game server, download, portal e
SurrealDB juntos é o Compose. Primeiro, siga a [configuração local de
WebTransport](infra/README.md#webtransport) no mesmo terminal. O servidor
precisa dos dois arquivos PEM e o portal precisa da impressão do certificado
local. Abra o portal em `http://localhost:3000` em um navegador com WebTransport.

```bash
test -f infra/.env || cp infra/.env.example infra/.env
# preencha senhas e chaves locais; não use credenciais de produção

docker compose \
  --env-file infra/.env \
  -f infra/compose.yml \
  up --build -d

curl --fail http://127.0.0.1:8080/health/ready
curl --fail http://127.0.0.1:8081/health/ready
curl --fail http://127.0.0.1:8082/health/ready
curl --fail http://127.0.0.1:3000/api/health
```

Para gerar o cliente Web e abrir o portal fora do container:

```bash
# gera apps/portal/public/game (ignorado pelo Git)
bash apps/game/build-web.sh

# portal em http://127.0.0.1:3000 (TOPH_API_INTERNAL_URL padrão: http://127.0.0.1:8080)
cd apps/portal
cargo run
```

Para rodar um serviço Rust isolado com SurrealDB em memória (não persiste
entre reinícios; para partilhar dados entre API e jogo use um SurrealDB real):

```bash
# Execute cada serviço em um terminal separado, na raiz.
# O jogo exige GAME_TLS_CERT e GAME_TLS_KEY mesmo com banco em memória.
cargo run -p toph-api
cargo run -p toph-game
cargo run -p toph-download
```

## Comandos

Execute na raiz para os serviços, em `apps/portal` para o portal e em
`apps/game/client` para os testes e o lint do cliente. Os scripts com caminho
completo partem da raiz. Veja a [sequência da CI](.claude/docs/quality-pipeline.md#portão-local).

| Comando | O que faz |
|---|---|
| `cargo fmt --all -- --check` | confere formatação Rust (backend, portal ou cliente) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | lint Rust com warnings como erro |
| `cargo test --workspace --locked` | testes de crates, API, jogo multiplayer, download |
| `cargo test -p toph-game-core --locked` · `cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings` | testes e lint do cliente Bevy |
| `cargo build --release --locked` | em `apps/portal`, gera o binário `toph-portal` |
| `bash apps/game/build-web.sh` | compila o cliente Bevy para WebGL2/WASM em `apps/portal/public/game` |
| `docker compose --env-file infra/.env -f infra/compose.yml up --build -d` | sobe a pilha local completa |
| `infra/provision-administrator.sh NOME` | cria o primeiro administrador (no CT, via CLI) |
| `bash infra/promote-administrator.sh NOME` | promove uma conta existente a administrador |

## Stack

| Área | Tecnologias |
|---|---|
| Backend | Rust 1.100.1, Tokio, Axum, Bevy 0.20.1, Lightyear 0.31, SurrealDB 4.1.1 |
| Dados | SurrealDB 4.1.1 (`surrealkv`), bucket privado `toph-releases` no Cloudflare R2 |
| Portal | Rust 1.100.1, Leptos 0.8 (SSR), Axum 0.8, HTML/CSS server-side, catálogos pt/en/es |
| [Cliente 3D](apps/game/README.md) | Rust 1.100.1, Bevy 0.20.1, Lightyear 0.31, Avian 0.8, WebAssembly/WebGL 2, glTF (GLB), Bevy UI, Kira |
| Deploy | CT Linux com systemd, Gitea Actions (runner `toph`), GitHub Actions (CI), Cloudflare Tunnel |
| Administração | scripts Bash, CLI `toph-api admin`, Docker para o SurrealDB local |

## Arquitetura

```mermaid
flowchart LR
    Browser[Portal web em Rust] --> Web[Leptos SSR + Axum + BFF]
    Browser --> GameClient[Cliente Bevy WASM no navegador]
    Web --> API[API Rust / Axum]
    GameClient -->|WebTransport| Game[Game server Rust]
    API --> DB[(SurrealDB)]
    Game --> DB
    API --> Download[Download service Rust / Axum]
    Download --> R2[(Cloudflare R2)]
```

- **Portal:** páginas server-side com formulários nativos, autenticação em
  cookies `HttpOnly`, área do jogador, painel administrativo e rotas BFF. Tokens
  ficam em cookies `HttpOnly`; o jogo recebe um ticket de uso único.
- **Cliente 3D:** Bevy WASM com cena de Solmar, personagem animado, câmera
  orbital/primeira pessoa, HUD/menus em Bevy UI, áudio e Lightyear a 60 Hz com
  predição/reconciliação sobre WebTransport.
- **API:** autoridade de escrita para contas, sessões, personagens, tickets de
  jogo, releases, administração, auditoria e memória da IA.
- **Game server:** Bevy headless + Lightyear em tick fixo de 60 Hz, com
  autoridade sobre movimento/combate/coleta, simulação compartilhada e
  persistência em lote no mesmo SurrealDB.
- **Download:** entrega de releases pelo R2 privado com SigV4, token curto,
  `Range`, cache e proteção de caminho.

Endereços de produção: `https://toph.vira.ia.br` (portal),
`https://toph-api.vira.ia.br` (API), `GAME_SERVER_LOGIN_ENDPOINT` (jogo, rota pública a definir) e
`https://toph-downloads.vira.ia.br` (downloads).

Para separar reinos entre processos e proteger as gravações pendentes em disco,
consulte [Distribuição de reinos e recuperação](infra/README.md#distribuição-de-reinos-e-recuperação).
