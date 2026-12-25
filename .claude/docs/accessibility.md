# Acessibilidade

Meta: **WCAG 2.2 AA** no portal.

## Regras

- **Teclado:** toda ação funciona por teclado; foco visível com o anel jade
  global (`:focus-visible`) sem remover outline.
- **Marcos e rótulos:** `header`, `nav`, `main`, `footer`; `aria-label` vem das
  traduções (`Navigation.*`, `Turnstile.aria`, etc.).
- **Imagens:** imagens decorativas com `alt=""`; imagens de conteúdo com `alt`
  localizado e descritivo.
- **Contraste:** texto principal claro sobre fundo escuro; não use jade puro
  como texto pequeno sobre fundo claro.
- **Formulários:** todo campo tem `label` associado; erros de auth e personagem
  aparecem em texto com `role="alert"`/região apropriada e são traduzidos.
- **Movimento:** animações respeitam `prefers-reduced-motion` (`motion.md`).
- **Estado de carregamento:** telas que consultam a API mostram estado de
  carregamento e erro (não deixam tela vazia).
- **PWA/offline:** a página offline mantém marca, aviso e caminho de volta.

## Como validar

- Navegação completa por teclado nas telas alteradas.
- Build do portal (`cargo build --release`), lint, testes e build Web do cliente verdes.
- Revisão manual de contraste e labels; testes automatizados de
  acessibilidade podem ser adicionados sem substituir a revisão manual.
