# AGENTS.md — Toph

Instruções para **qualquer agente de código** (Claude, Cursor, Codex, Copilot,
Gemini ou outro). A fonte completa é o `CLAUDE.md`; este arquivo existe porque
nem toda ferramenta lê o `CLAUDE.md` nem resolve os `@imports` dele.

## Fluxo obrigatório — antes de escrever código

1. **Issue.** Procure (`gh issue list --search "<termo>"`). Se não existir, crie
   uma classificada como **Correção**, **Melhoria** ou **Nova função**
   (labels `tipo: correção` · `tipo: melhoria` · `tipo: nova função`), com
   contexto, objetivo e critérios de aceite.
2. **Branch** `<tipo>/<assunto>` a partir do `main` (`feat/`, `fix/`, `ci/`…).
3. **Commits** em Conventional Commits, header ≤ 72 caracteres, em inglês.
4. **Um PR = uma feature completa**: backend, portal e testes juntos; correções
   pequenas entram dentro do PR da feature. Pull Request usando
   `.github/pull_request_template.md`, sempre com: Issue relacionada
   (`Closes #N`), o que mudou, como foi validado, riscos, limitações e próximos
   passos.
5. **Esteira verde**: fmt, clippy, testes e build do backend, do portal e do
   cliente verdes antes do merge. Exceção só quando o Fernando autorizar explicitamente trabalho direto
   na `main`; ainda assim, rode os mesmos checks.

## Leia antes de mexer — são regras, não sugestões

| Assunto | Arquivo |
|---|---|
| fluxo Issue → PR | `.claude/docs/workflow.md` |
| esteira de qualidade e runner | `.claude/docs/quality-pipeline.md` |
| visão do jogo, classes, progressão e lacunas | `.claude/docs/game-design.md` |
| plano do novo jogo em Bevy + Lightyear (backend único, GPU depois) | `.claude/docs/game-implementation-plan.md` |
| responsabilidades e dependências entre aplicações | `.claude/docs/architecture.md` |
| arquitetura do backend | `.claude/docs/backend-architecture.md` |
| versões travadas do backend | `.claude/docs/backend-stack.md` |
| contratos HTTP e protocolo WebTransport | `.claude/docs/api-contracts.md` |
| testes do backend | `.claude/docs/backend-testing.md` |
| arquitetura do portal | `.claude/docs/frontend-architecture.md` |
| versões do portal | `.claude/docs/frontend-stack.md` |
| tokens visuais | `.claude/docs/design-tokens.md` |
| acessibilidade | `.claude/docs/accessibility.md` |
| motion, loading e feedback | `.claude/docs/motion.md` |
| git e deploy | `.claude/docs/git-conventions.md` · `.claude/docs/deploy.md` |
| segurança | `.claude/docs/security.md` |

## Direção de arte

Os fundos do portal vêm de capturas do próprio jogo. Para toda arte de
interface do portal e do jogo, siga
os SVGs aprovados `toph.svg` e `seal.svg`. Reutilize os mesmos símbolos de
classe e prestígio nas duas interfaces. Veja `.claude/docs/design-tokens.md`.

## Cinco coisas que mais quebram

1. **Trocar o nome do jogo por engano.** O produto se chama **Toph** em todo
   lugar (portal, backend, docs, URLs, imagens e buckets R2).
2. **Colocar segredo no repo ou no chat.** Chaves fortes vivem só em
   `/etc/toph/toph.env` (e `/etc/toph/build.env` para a site key pública) no CT.
3. **Mexer em `Cargo.lock`, `apps/portal/Cargo.lock` ou
   `apps/game/client/Cargo.lock` à mão.** Rode Cargo para atualizar e mantenha
   `--locked` funcionando.
4. **Depender de PostgreSQL, Redis, Cloudflare Workers ou Lightsail.** Foram
   removidos de propósito: SurrealDB é o único banco; o portal roda no CT.
5. **Inventar lore ou mecânicas.** O que ainda não está definido vive como
   lacuna explícita em `.claude/docs/game-design.md`.
