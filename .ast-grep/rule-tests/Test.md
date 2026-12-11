# ast-grep rule tests

Run from the repository root:

```bash
ast-grep test -c sgconfig.yml
```

After changing a rule’s match output, refresh baselines:

```bash
ast-grep test -c sgconfig.yml --update-all
```

See https://ast-grep.github.io/guide/test-rule.html
