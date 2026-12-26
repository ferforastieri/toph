# CLAUDE.md — Toph

Monorepo com portal, cliente 3D e backend em Rust. O produto se chama **Toph**
em qualquer lugar: código, UI, docs, URLs, imagens e infraestrutura.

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
└── .claude/docs/          documentação normativa
```

Consulte as [pendências do piloto](README.md#o-que-falta) e o [mapa de módulos e dependências](.claude/docs/architecture.md) antes de alterar contratos, simulação ou infraestrutura.

O SurrealDB é o único banco persistente (contas, sessões, personagens, tickets,
snapshots, posições e memória da IA). Não há PostgreSQL, Redis, Cloudflare
Workers nem Lightsail, Next.js nem Godot.

## Antes de qualquer mudança — fluxo obrigatório

Vale para qualquer pessoa e **qualquer agente, de qualquer modelo**:

1. **Issue primeiro.** Procure uma existente; senão crie, classificada como
   **Correção**, **Melhoria** ou **Nova função** (labels `tipo: *`), com
   critérios de aceite.
2. **Branch** `<tipo>/<assunto>` a partir do `main`.
3. **Pull Request = uma feature completa** (backend + portal + cliente + testes
   juntos; correções pequenas entram dentro do PR da feature). Pull Request com
   o template: Issue citada (`Closes #N`), o que mudou, como foi validado,
   riscos, limitações e próximos passos.
4. **Esteira verde** antes do merge: checks Rust do backend, do portal e do
   cliente, build dos três e build Web do cliente — ver `quality-pipeline.md`.
5. **UI** segue `motion.md` e `accessibility.md`.

O `main` faz deploy automático pelo Gitea Actions depois do CI verde no GitHub.
Não faça push direto no `main` sem autorização explícita do Fernando.

@.claude/docs/workflow.md
@.claude/docs/quality-pipeline.md

## Requisitos e comandos

- **Rust 1.100.1** com `rustfmt`, `clippy` e alvo `wasm32-unknown-unknown`;
- **Trunk 0.22.3** e **Python 3.11+** para o pacote Web do cliente;
- Docker Compose para a pilha local.

```bash
# backend e contratos, a partir da raiz
python3 tools/check-architecture.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# portal
cd apps/portal
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked

# cliente 3D (WASM/WebGL2)
cd ../game/client
cargo fmt --all -- --check
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
cargo test -p toph-game-core --locked
bash ../build-web.sh

# pilha local após preparar infra/.env e o certificado conforme infra/README.md
cd ../../..
docker compose --env-file infra/.env -f infra/compose.yml up --build -d
```

## Documentação normativa do jogo e do backend

Consulte [o guia do cliente 3D](apps/game/README.md) antes de alterar o jogo, os assets, o áudio ou os contratos compartilhados. O plano do novo jogo em Bevy + Lightyear, com backend único e a etapa de GPU separada, está em `.claude/docs/game-implementation-plan.md`.
Os fundos do portal são capturas do próprio jogo. A arte de interface do
portal e do jogo segue o padrão vetorial das marcas aprovadas de Solmar,
com símbolos de classe e prestígio compartilhados. Consulte os
[tokens e as fontes de arte](.claude/docs/design-tokens.md).

@.claude/docs/game-design.md
@.claude/docs/backend-architecture.md
@.claude/docs/backend-stack.md
@.claude/docs/backend-testing.md
@.claude/docs/api-contracts.md

## Documentação normativa do portal

@.claude/docs/frontend-architecture.md
@.claude/docs/frontend-stack.md
@.claude/docs/design-tokens.md
@.claude/docs/accessibility.md
@.claude/docs/motion.md

## Git, deploy e segurança

@.claude/docs/git-conventions.md
@.claude/docs/deploy.md
@.claude/docs/security.md

Conventional Commits em inglês, header ≤ 72 caracteres. O deploy é feito pelo
Gitea Actions no CT (`/opt/toph`) somente depois do CI verde no GitHub; detalhes
em `deploy.md`.

Dívidas e decisões pendentes vivem como Issues no GitHub, não em arquivo solto.

## Os erros mais comuns neste repo

1. **Pular a Issue ou o PR.** Mudança sem Issue não tem critério de aceite;
   commit direto no `main` vai para produção sem esteira (salvo autorização
   explícita do Fernando).
2. **Quebrar o contrato HTTP/WebTransport.** O portal e o cliente Bevy consomem
   `/v1/**` com JSON em `camelCase`; o jogo usa mensagens binárias Lightyear sobre
   WebTransport, definidas em `shared/game-protocol` (`api-contracts.md`).
3. **Colocar o nome antigo do jogo em qualquer lugar.** O jogo é Toph.
4. **Vazar segredo.** Chaves, senhas e tokens só em `/etc/toph/*.env` e nos
   secrets dos remotes; nunca no repositório, na UI ou em logs.
5. **Atualizar dependências sem rodar o gate.** Versões são travadas nos
   `Cargo.lock`; mantenha `--locked` verde.
6. **Inventar lore ou mecânicas.** O que ainda não está definido fica como
   lacuna explícita em `game-design.md`.
7. **Compilar o cliente sem `Trunk`/alvo wasm.** Rode `bash apps/game/build-web.sh`
   antes de abrir o portal; `apps/portal/public/game` fica fora do Git.

## Ao adicionar crate, serviço ou workspace novo

1. Atualize o `Cargo.toml` do workspace correspondente (backend, portal ou
   cliente).
2. Documente no `.claude/docs/` correspondente e referencie aqui.
3. Inclua testes e rode o gate completo antes de abrir o PR.
