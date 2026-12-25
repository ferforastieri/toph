## Issue

Closes #

## O que mudou

<!-- Efeito para quem usa e o porquê das decisões não óbvias. -->

## Como foi validado

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] fmt, clippy, testes e build em `apps/portal`
- [ ] fmt, clippy wasm, `cargo test -p toph-game-core --locked` e `bash apps/game/build-web.sh` em `apps/game/client`
- [ ] validação manual/screenshot quando mexe em UI

## Riscos e limitações

## Próximos passos
