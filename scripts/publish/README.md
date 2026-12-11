# Release scripts (cyt-tool-compressor)

| Script              | Purpose                                                    |
| ------------------- | ---------------------------------------------------------- |
| `sync-version.sh`   | One semver across crate, Python/npm SDKs, CMake, lockfiles |
| `publish-git.sh`    | Bump, `task ci`, commit, tag `vX.Y.Z`, GitHub Release → CI |
| `publish.sh`        | Re-push existing version tag (optional `--bootstrap-npm`)  |
| `publish-crates.sh` | Manual `cargo publish -p cyt-tool-compressor`              |
| `publish-pypi.sh`   | Manual PyPI upload (`cyt-tool-compressor-sdk`)             |
| `publish-npm.sh`    | Manual npm upload (`cyt-tool-compressor-sdk`)              |

## Routine release

```bash
./scripts/publish/publish-git.sh bump-patch
```

CI order:

1. `.github/workflows/publish-crates.yml` — **crates.io** `cyt-tool-compressor`
1. `.github/workflows/publish-pypi-sdk.yml` — **PyPI** `cyt-tool-compressor-sdk`
1. `.github/workflows/publish-npm-sdk.yml` — **npm** `cyt-tool-compressor-sdk`

## One-time registry setup

- **crates.io** trusted publisher → workflow `publish-crates.yml`, environment `crates`
- **PyPI** trusted publisher → project `cyt-tool-compressor-sdk`, workflow `publish-pypi-sdk.yml`, environment `pypi-sdk`
- **npm** trusted publisher → package `cyt-tool-compressor-sdk`, workflow `publish-npm-sdk.yml`, environment `npm-sdk`

First publish on each registry may require a manual run of `publish-crates.sh`, `publish-pypi.sh`, or `publish-npm.sh` with credentials.
