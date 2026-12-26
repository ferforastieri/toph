# Motion, carregamento e feedback

## Princípios

- Movimento existe para orientar atenção e dar continuidade, não para decorar
  em excesso.
- Toda animação respeita `prefers-reduced-motion: reduce`.
- Ações que chamam a API mostram estado de carregamento e resultado (sucesso ou
  erro), nunca ficam mudas.

## Padrões do portal

- **Hero:** `hero-arrival` (opacidade e escala suave) definido em
  `apps/portal/styles/site.css`; desligue ou simplifique em `prefers-reduced-motion`.
- **Hover/seleção:** transições curtas em cartões, botões e brasões
  (`transition-transform`, `duration-500` nos brasões, por exemplo).
- **Cursor jade:** ativo apenas em dispositivos com hover e ponteiro fino; o
  cursor nativo permanece em inputs de texto.
- **Carregamento:** as páginas renderizadas no servidor distinguem erro de
  resposta vazia. No jogo, o portal exibe progresso e oferece nova tentativa
  se o cliente não carregar. Após a entrada, a interface é do Bevy.
- **Formulários:** botão indica envio em andamento; erros da API são mapeados
  para mensagens traduzidas (`Auth.errors`, `Characters.errors`).
- **Toast/alertas:** reutilize os componentes de `apps/portal/src/view/`.

## Checklist de UI nova

- [ ] estado de carregamento (skeleton ou texto/mensagem)
- [ ] estado vazio e estado de erro
- [ ] feedback de progresso em ações assíncronas
- [ ] `prefers-reduced-motion` respeitado
- [ ] transições consistentes com as classes/tokens existentes
