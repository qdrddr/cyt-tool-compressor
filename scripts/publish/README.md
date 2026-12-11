# Release scripts (cyt-tool-compressor)

| Script              | Purpose                                                    |
| ------------------- | ---------------------------------------------------------- |
| `sync-version.sh`   | One semver across crate, Python/npm SDKs, CMake, lockfiles |
| `publish-git.sh`    | Bump, `task ci`, commit, tag `vX.Y.Z`, GitHub Release → CI |
| `publish.sh`        | Re-push existing version tag (optional `--bootstrap-npm`)  |
| `publish-crates.sh` | Manual `cargo publish -p cyt-tool-compressor`              |
| `publish-pypi.sh`   | Manual PyPI upload (`cyt-tool-compressor`)                 |
| `publish-npm.sh`    | Manual npm upload (`cyt-tool-compressor`)                  |

## Routine release

```bash
./scripts/publish/publish-git.sh bump-patch
```

CI order:

1. `.github/workflows/publish-crates.yml` — **crates.io** `cyt-tool-compressor`
1. `.github/workflows/publish-pypi.yml` — **PyPI** `cyt-tool-compressor`
1. `.github/workflows/publish-npm.yml` — **npm** `cyt-tool-compressor`

## One-time registry setup

- **crates.io** trusted publisher → workflow `publish-crates.yml`, environment `crates`
- **PyPI** trusted publisher → project `cyt-tool-compressor`, workflow `publish-pypi.yml`, environment `pypi`
- **npm** trusted publisher → package `cyt-tool-compressor`, workflow filename **`publish-npm.yml`** (not the display title), environment **`npm`**, allowed action **`npm publish`** (not stage-only)

First publish on each registry may require a manual run of `publish-crates.sh`, `publish-pypi.sh`, or `publish-npm.sh` with credentials.

npm CI publishes run as `workflow_dispatch` on ref **`vX.Y.Z`** (dispatched from `publish-crates.yml`). `package.json` must include `repository.url` for `github.com/qdrddr/cyt-tool-compressor`.

If `npm publish` fails with **E404** after provenance succeeds, the registry rejected OIDC: re-check trusted publisher workflow filename, environment name, and **Allowed actions** on [npm package access](https://www.npmjs.com/package/cyt-tool-compressor/access).
