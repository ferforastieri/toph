# Fluxo de trabalho: Issue → branch → PR

Normativo para **qualquer pessoa ou agente**. Nenhuma mudança entra no `main`
fora deste fluxo, salvo autorização explícita do Fernando para trabalho direto
na `main`.

## 1. Antes de implementar: Issue

Toda tarefa começa com uma Issue no GitHub, classificada em **um** tipo:

| Tipo | Label | Quando |
|---|---|---|
| Correção | `tipo: correção` | algo que existe se comporta errado |
| Melhoria | `tipo: melhoria` | evolução do que já existe: UX, desempenho, qualidade, processo |
| Nova função | `tipo: nova função` | capacidade que o produto ainda não tem |

Some também as labels de área que se aplicarem: `área: backend`, `área: portal`,
`área: ci`, `área: docs`, `área: deploy`, `área: design`, `área: segurança`.

Use os templates de `.github/ISSUE_TEMPLATE/`. Pela CLI:

```bash
gh issue create --template 2-melhoria.yml
```

**Antes de criar, procure** (`gh issue list --search "<termo>"`). Se já existir,
comente nela em vez de duplicar.

A Issue tem: contexto, objetivo, **critérios de aceite** verificáveis e, quando
houver, o que fica fora de escopo.

## 2. Branch

```
<tipo>/<assunto-curto>       ex.: feat/cla-do-jogo, fix/refresh-cookie, ci/season-cloud-deploy
```

`<tipo>` é o mesmo vocabulário do Conventional Commits (`feat`, `fix`, `ci`,
`docs`, `refactor`, `perf`, `test`, `chore`, `build`). Ver `git-conventions.md`.
Quando houver chave de tarefa, use `<tipo>/<TASK-KEY>-<assunto>`.

## 3. Pull Request = uma feature completa

- **Agrupe:** correção pequena, ajuste de teste e refatoração entram no PR da
  feature a que pertencem.
- **Backend + portal + testes da mesma feature no mesmo PR**, salvo quando o
  tamanho tornar a revisão impossível.
- O PR usa `.github/pull_request_template.md` com: Issue (`Closes #N`), o que
  mudou, como foi validado, riscos, limitações e próximos passos.
- Título do PR = Conventional Commit em inglês, header ≤ 72 caracteres.

## 4. Antes de pedir review

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] fmt, clippy, testes e build em `apps/portal` (Leptos SSR/Axum)
- [ ] fmt, clippy wasm, testes e `bash apps/game/build-web.sh` em `apps/game/client`
- [ ] docs normativas atualizadas se a regra mudou
- [ ] nenhum segredo, `.env` ou artefato gerado no diff

## 5. Merge

A CI na `main` não publica. Siga o [fluxo autorizado](deploy.md#fluxo-de-deploy).
Só entra no `main` o que pode ir para produção. Merge com CI verde e aprovação
explícita do Fernando no chat (inclusive para agentes).
