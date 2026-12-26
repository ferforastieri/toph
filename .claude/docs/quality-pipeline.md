# Pipeline de qualidade

O CI oficial roda no **GitHub Actions** (`.github/workflows/ci.yml`). O deploy
roda no **Gitea Actions** (`.gitea/workflows/deploy.yml`) no CT do Toph e só
acontece depois do CI verde para o mesmo commit.

## O que roda no CI (GitHub)

| Job | Comandos |
|---|---|
| Rust backend | `python3 ../tools/check-architecture.py` · `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` |
| Portal Rust | `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` · `cargo build --release --locked` |
| Cliente Bevy WASM | `cargo fmt --all -- --check` · `cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings` · `cargo test -p toph-game-core --locked` · `bash ../build-web.sh` (Trunk 0.22.3, alvo wasm32) |
| validate | job agregador que só passa com `rust`, `portal` e `game` verdes; é o nome que o deploy espera |

Os testes Rust do backend usam o motor em memória do SurrealDB (`kv-mem` nas
dependências de desenvolvimento): não precisam de banco, Docker ou rede. O
cliente 3D exige o alvo `wasm32-unknown-unknown` e não usa mais Git LFS; o job
baixa o Trunk 0.22.3 oficial. O portal não usa Node: o CSS compilado
(`apps/portal/public/site.css`) é versionado.

Mudança em `main` dispara CI e, em seguida, o espelho Gitea sincroniza e inicia
o `Deploy`. O workflow do Gitea espera o check-run `validate` concluir com
sucesso; se o CI falhar ou expirar, o deploy não roda.

## Portão local

Antes de abrir PR, rode o mesmo gate:

```bash
# contratos, dependências e backend, na raiz (Python 3.11+)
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
```

O build Web do cliente exige `trunk` 0.22.3 e o alvo `wasm32-unknown-unknown`;
ele gera `apps/portal/public/game/` (fora do Git) consumido pelo portal. Para
testar o site e o jogo no navegador localmente, use o SurrealDB real apontado
pela API e pelo game server (eles precisam compartilhar o banco para validar
tickets) e `uv run --with playwright python apps/portal/tests/e2e.py`. No
Chromium do CI sem GPU (SwiftShader), 1280x800 gira em ~1 FPS; o e2e faz as
capturas visuais de desktop nesse tamanho e os testes funcionais de teclado e
toque em viewports menores (480x300 e 390x460), onde o cliente mantém o passo
de 60 Hz dentro da janela de input do Lightyear.

## Deploy (Gitea Actions)

O workflow `.gitea/workflows/deploy.yml` roda no runner com label `toph`:

1. atualiza `/opt/toph` a partir do espelho Gitea e guarda o SHA anterior;
2. espera o check-run `validate` do SHA atual no GitHub ficar verde;
3. faz preflight de ferramentas, units systemd e `sudo` sem senha;
4. compila `toph-api`, `toph-game`, `toph-download` e `toph-portal` em release,
   instala os binários em `/opt/toph/bin/`, gera o pacote Web do cliente Bevy
   (`apps/game/build-web.sh`) e o launcher, e publica os estáticos em
   `/opt/toph/portal/public/`;
5. garante a unit `toph-web.service` (portal Rust) e reinicia `toph-api`,
   `toph-game`, `toph-download` e `toph-web`;
6. roda health checks locais; se falhar, volta ao SHA anterior, recompila e
   reinicia.

Variáveis relevantes: `CI_GITHUB_TOKEN` (opcional, evita limite anônimo da API
do GitHub) e `CARGO_BUILD_JOBS` (padrão `2` no CT para limitar memória).

## Revisão

- PR sem Issue ou sem validação declarada não é revisado.
- Não pule `--locked`: lockfiles fazem parte da esteira.
- Nunca commite `.env`, chaves, tokens ou artefatos de `target/`,
  `apps/game/client/dist/` ou `apps/portal/public/game/`.
