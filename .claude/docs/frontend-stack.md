# Stack do portal

Versões em `apps/portal/web/package.json` e `package-lock.json`. Requer
**Node.js 24** e npm.

| Pacote | Versão | Papel |
|---|---|---|
| Next.js | 16.3.1 | App Router, rotas BFF e SSR estático |
| React / React DOM | 19.2.8 | UI |
| TypeScript | 6.0.3 | tipagem (`tsc --noEmit` no typecheck) |
| Tailwind CSS | 4.3.3 | CSS-first, tokens em `src/app/globals.css` |
| next-intl | 4.13.7 | locales pt/en/es e mensagens |
| TanStack Query | 5.101.4 | cache e hooks de dados no cliente |
| country-flag-icons | 1.6.20 | bandeiras do seletor de país |
| ESLint | 9.39.5 | `eslint-config-next` 16.3.1 |

## Scripts

| Comando | O que faz |
|---|---|
| `npm run dev` | servidor de desenvolvimento em `:3000` |
| `npm run build` | build de produção (`TOPH_STANDALONE_BUILD=true` gera standalone) |
| `npm run start` | inicia o build Next |
| `npm run lint` | ESLint |
| `npm run typecheck` | `tsc --noEmit` |
| `npm run assets:prestige` | regenera assets de prestígio (só quando as fontes mudarem) |
| `node scripts/process-branding.mjs <src> <out>` | remove fundo magenta dos assets de marca |

## Decisões

- **Sem Cloudflare Workers/OpenNext.** O portal é buildado como standalone e
  servido pelo Node em `127.0.0.1:3000` no CT.
- **Sem `localStorage` para sessão.** Cookies `HttpOnly` definidos pelo BFF.
- **Fontes e marca locais.** Marcellus em `public/fonts/`; assets em
  `public/media/branding/` e `public/media/social/`.
- **Datas e textos localizados** em `src/i18n/messages/{pt,en,es}.json`.
- Dependências são travadas em `package-lock.json`; use `npm ci` no CI/deploy.
- Design tokens e classes visuais em `design-tokens.md`.
