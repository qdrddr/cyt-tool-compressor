# ast-grep rules (cyt-tool-compressor)

Rules under `.ast-grep/rules/` target this repository only:

| Area           | Rules                                                                                                                           |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Rust           | `no-sibling-repo-cargo-path-dep`, `no-sibling-repo-rust-path-import`                                                            |
| Python SDK     | `no-print-statements`, LLM secret patterns, `avoid-mktemp-python`, `insecure-cipher-algorithm-rc4-python`, pytest fixture hints |
| TypeScript SDK | `no-console-except-catch-ts`, `no-await-in-promise-all-ts`, `find-import-file-without-extension-ts`                             |

`Cargo.toml` files are scanned with the `html` language mapping from `sgconfig.yml`.

## Commands

```bash
ast-grep test -c sgconfig.yml
ast-grep scan -c sgconfig.yml
```

`task ast-scan` runs the scan. CI can call the same command.

Upstream catalogs (for adding rules later):

- https://github.com/ast-grep/ast-grep.github.io/tree/main/website/catalog
- https://github.com/coderabbitai/ast-grep-essentials/tree/main/rules
