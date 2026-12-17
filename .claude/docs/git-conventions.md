# Convenções de git

Commits seguem [Conventional Commits](https://www.conventionalcommits.org), em
**inglês**.

## Formato

```
<tipo>(<escopo opcional>)<!>: <descrição>

<corpo opcional>

<rodapé opcional>
```

O header tem no máximo **72 caracteres**. Detalhe vai no corpo, que explica o
**porquê** (o diff já mostra o quê).

## Tipos

| Tipo | Quando |
|---|---|
| `feat` | comportamento novo visível para quem usa |
| `fix` | correção de comportamento errado |
| `refactor` | muda a forma, não o comportamento |
| `perf` | refactor cujo objetivo é desempenho |
| `docs` | documentação, incluindo `.claude/docs/` |
| `test` | teste novo ou corrigido |
| `chore` | dependência, config, manutenção |
| `build` | build, Docker, empacotamento |
| `ci` | workflow, hook, automação |
| `revert` | desfaz um commit anterior |

Sem `style`: formatação entra junto do commit que a motivou.

## Escopo

Opcional, minúsculo, e nomeia a **área do repositório**, não o arquivo:

```
api · game · download · persistence · security · portal · docs · ci · deploy
```

## Breaking change

`!` antes dos dois-pontos e o motivo no rodapé:

```
feat(api)!: ticket de jogo passa a ser de uso único

BREAKING CHANGE: tickets reaproveitados recebem 401.
```

## Descrição

Imperativa, minúscula, sem ponto final, descrevendo o efeito:

```
sim:  fix(portal): sessao sobrevive ao refresh da pagina
nao:  fix: ajustes
nao:  Fix(Portal): Sessão sobrevive.
```

## Branches

```
main                    protegida; só entra por PR com CI verde (ou autorização explícita)
<tipo>/<assunto-curto>  feat/, fix/, ci/, docs/, refactor/, perf/, test/, chore/, build/
```

Toda branch nasce de uma Issue. Fluxo completo em `workflow.md`.

## Remotes

- `origin`: `https://github.com/ferforastieri/toph.git` (CI e Issues/PRs);
- `gitea`: `https://gitea.fer.tec.br/fernando/toph.git` (espelho e deploy).
