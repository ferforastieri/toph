# Pipeline de qualidade

A [CI do GitHub](../../.github/workflows/ci.yml) valida e empacota o mesmo commit. PR e push não fazem deploy.

## O que roda no CI (GitHub)

| Job | Comandos |
|---|---|
| Rust backend | `python3 ../tools/check-architecture.py` · `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` · build release dos serviços |
| Portal Rust | `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` · `cargo build --release --locked` |
| Cliente Bevy WASM | `cargo fmt --all -- --check` · `cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings` · `cargo test -p toph-game-core --locked` · `bash ../build-web.sh` (Trunk 0.22.3, alvo wasm32) · `bash ../../launcher/build.sh` |
| infra | ShellCheck, testes de configuração, certificados, pacote e reversão |
| validate | reúne os quatro binários release, cliente Web e launcher da execução e verifica o pacote |

Os testes Rust do backend usam o motor em memória do SurrealDB (`kv-mem` nas
dependências de desenvolvimento): não precisam de banco externo ou Docker. O multiplayer usa UDP local. O
cliente 3D exige o alvo `wasm32-unknown-unknown` e não usa mais Git LFS; o job
baixa o Trunk 0.22.3 oficial. O portal não usa Node: o CSS compilado
(`apps/portal/public/site.css`) é versionado.

O job `deploy` depende diretamente de `validate` e da [autorização do SHA](deploy.md#fluxo-de-deploy).

## Portão local

Antes de abrir PR, rode o mesmo gate:

```bash
# contratos, dependências e backend, na raiz (Python 3.11+)
shellcheck infra/season/*.sh
python3 -m unittest discover -s infra/season -v
python3 tools/check-architecture.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p toph-api -p toph-game -p toph-download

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
bash ../../launcher/build.sh
```

O build Web do cliente exige Python 3.11+, `trunk` 0.22.3 e o alvo `wasm32-unknown-unknown`;
ele gera `apps/portal/public/game/` (fora do Git) consumido pelo portal. Para
testar o site e o jogo no navegador, siga o [guia do portal](../../apps/portal/README.md#validar)
e prepare o [certificado local](../../infra/README.md#webtransport). A CI regular
não executa o navegador, os [testes de carga](../../apps/game/README.md#renderização-e-carga)
nem a verificação da variante opcional WebGPU. O empacotamento padrão valida
os arquivos de Solmar, os créditos e o limite de 50 MB.

A aprovação da CI não comprova a [rota pública do jogo](../../README.md#o-que-falta).
Antes do merge, validar HTTP/3 por UDP, entrada e reconexão em navegador externo.
As capturas com renderização por software e celular emulado não validam desempenho
em aparelhos reais.

## Pacote e publicação

Em uma cópia limpa da raiz, reúna os quatro executáveis release em `bundle/bin/`, mantenha o jogo compilado em `apps/portal/public/game/` e execute `GITHUB_SHA=$(git rev-parse HEAD) bash infra/season/package.sh`. Não versione `bundle/` nem `release.tar`. A verificação local termina antes da conexão SSH.

## Revisão

- PR sem Issue ou sem validação declarada não é revisado.
- Não pule `--locked`: lockfiles fazem parte da esteira.
- Nunca commite `.env`, chaves, tokens ou artefatos de `target/`,
  `apps/game/client/dist/` ou `apps/portal/public/game/`.
