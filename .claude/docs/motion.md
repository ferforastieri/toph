# Motion, carregamento e feedback

## Princípios

- Movimento existe para orientar atenção e dar continuidade, não para decorar
  em excesso.
- Toda animação respeita `prefers-reduced-motion: reduce`.
- Ações que chamam a API mostram estado de carregamento e resultado (sucesso ou
  erro), nunca ficam mudas.

## Padrões do portal

- **Hero:** `hero-arrival` (opacidade e escala suave) definido em
  `globals.css`; desligue ou simplifique em `prefers-reduced-motion`.
- **Hover/seleção:** transições curtas em cartões, botões e brasões
  (`transition-transform`, `duration-500` nos brasões, por exemplo).
- **Cursor jade:** ativo apenas em dispositivos com hover e ponteiro fino; o
  cursor nativo permanece em inputs de texto.
- **Carregamento:** consultas TanStack Query expõem `isLoading`/`error`; telas
  como Reinos e Cliente mostram estados claros de carregando/erro/vazio.
- **Formulários:** botão indica envio em andamento; erros da API são mapeados
  para mensagens traduzidas (`Auth.errors`, `Characters.errors`).
- **Toast/alertas:** use os componentes de `components/ui/` existentes.

## Checklist de UI nova

- [ ] estado de carregamento (skeleton ou texto/mensagem)
- [ ] estado vazio e estado de erro
- [ ] feedback de progresso em ações assíncronas
- [ ] `prefers-reduced-motion` respeitado
- [ ] transições consistentes com as classes/tokens existentes
