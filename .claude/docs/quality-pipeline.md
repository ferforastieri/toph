# Pipeline de qualidade

O CI oficial roda no **GitHub Actions** (`.github/workflows/ci.yml`). O deploy
roda no **Gitea Actions** (`.gitea/workflows/deploy.yml`) no CT do Toph e só
acontece depois do CI verde para o mesmo commit.

## O que roda no CI (GitHub)

| Job | Comandos |
|---|---|
| Rust backend | `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets --locked -- -D warnings` · `cargo test --workspace --locked` |
| Portal | `npm ci` · `npm run assets:check` · `npm run game:export` · `npm run lint` · `npm run typecheck` · `npm run build` (com `TOPH_STANDALONE_BUILD=true`) |
| validate | job agregador que só passa com `rust` e `portal` verdes; é o nome que o deploy espera |

Os testes Rust usam o motor em memória do SurrealDB (`kv-mem` nas dependências
de desenvolvimento): não precisam de banco, Docker ou rede. O build do portal é
feito com a site key pública do Turnstile quando configurada em
`vars.TOPH_TURNSTILE_SITE_KEY` (pode ficar vazia no CI).

Mudança em `main` dispara CI e, em seguida, o espelho Gitea sincroniza e inicia
o `Deploy`. O workflow do Gitea espera o check-run `validate` concluir com
sucesso; se o CI falhar ou expirar, o deploy não roda.

## Portão local

Antes de abrir PR, rode o mesmo gate:

```bash
# backend
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# portal
cd apps/portal/web
npm ci
npm run assets:check
npm run game:export
npm run lint
npm run typecheck
npm run build
```

A exportação usa `godot` ou `GODOT_BIN` e templates Web 4.5.1, conforme
`apps/game/README.md`. O checkout deve incluir as mídias do Git LFS.

## Deploy (Gitea Actions)

O workflow `.gitea/workflows/deploy.yml` roda no runner com label `toph`:

1. atualiza `/opt/toph` a partir do espelho Gitea e guarda o SHA anterior;
2. espera o check-run `validate` do SHA atual no GitHub ficar verde;
3. faz preflight de ferramentas, units systemd e `sudo` sem senha;
4. compila `toph-api`, `toph-game` e `toph-download` em release, instala em
   `/opt/toph/bin/` e gera o portal standalone;
5. reinicia `toph-api`, `toph-game`, `toph-download` e `toph-web`;
6. roda health checks locais; se falhar, volta ao SHA anterior, recompila e
   reinicia.

Variáveis relevantes: `CI_GITHUB_TOKEN` (opcional, evita limite anônimo da API
do GitHub), `CARGO_BUILD_JOBS` (padrão `2` no CT para limitar memória) e
`/etc/toph/build.env` legível pelo runner.

## Revisão

- PR sem Issue ou sem validação declarada não é revisado.
- Não pule `--locked`/`npm ci`: lockfiles fazem parte da esteira.
- Nunca commite `.env`, chaves, tokens ou artefatos de `target/`/`.next/`.
