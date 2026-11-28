# ocupa

Mostra no terminal quais pastas e arquivos mais ocupam espaço, com barras proporcionais. Não tem interface interativa: é um relatório rápido.

```sh
cargo install --path .
ocupa ~ -n 20
```

Links simbólicos não são seguidos. Itens sem permissão de leitura são ignorados.

Testes: `cargo test`.
