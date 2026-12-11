# First release walkthrough (0.1.0)

Packages:

| Registry  | Name                      |
| --------- | ------------------------- |
| crates.io | `cyt-tool-compressor`     |
| PyPI      | `cyt-tool-compressor-sdk` |
| npm       | `cyt-tool-compressor-sdk` |

Use **one semver everywhere**. The repo defaults to **0.1.0**. Do not reuse clear-your-tools versions (for example `2.18.4`) unless you run `sync-version.sh` on purpose.

## Phase 0 — Put code on GitHub

Trusted publishing needs workflows on `main`.

```bash
cd /path/to/cyt-tool-compressor
git add -A
git commit -m "Add SDK, CI, and publish pipelines"
git push origin main
```

## Phase 1 — crates.io (do this first)

CI builds Python/npm SDKs only **after** the crate is on crates.io.

1. Log in at [crates.io](https://crates.io) (GitHub account `qdrddr`).

1. Open **Settings → API tokens** → create a token (scope: publish).

1. Locally:

   ```bash
   export CARGO_REGISTRY_TOKEN="your-token"
   ./scripts/publish/publish-crates.sh --dry-run   # sanity check
   ./scripts/publish/publish-crates.sh           # first upload
   ```

1. **Trusted publisher** (for GitHub Actions):
   [cyt-tool-compressor → Settings → Publishing](https://crates.io/crates/cyt-tool-compressor/settings/tokens)

   - Owner: `qdrddr`
   - Repository: `cyt-tool-compressor`
   - Workflow: `publish-crates.yml`
   - Environment: `crates`

1. GitHub repo → **Settings → Environments** → **New environment** → name: `crates`
   (Optional: required reviewers.)

## Phase 2 — PyPI

1. Register at [pypi.org](https://pypi.org) if needed.

1. **Create project** (or first upload creates it):
   [cyt-tool-compressor-sdk](https://pypi.org/project/cyt-tool-compressor-sdk/) should be unused before upload.

1. **Trusted publisher**: [Account → Publishing](https://pypi.org/manage/account/publishing/)

   - PyPI project: `cyt-tool-compressor-sdk`
   - Owner: `qdrddr`
   - Repository: `qdrddr/cyt-tool-compressor`
   - Workflow: `publish-pypi-sdk.yml`
   - Environment: leave blank (workflow uses environment name `pypi-sdk` on the job only)

1. GitHub → **Environments** → `pypi-sdk` (optional approval gate).

1. First manual upload (one platform wheel + sdist):

   ```bash
   # After crates.io publish succeeded and versions are aligned:
   uv auth login pyPI   # or export UV_PUBLISH_TOKEN=...
   ./scripts/publish/publish-pypi.sh
   ```

   For all platforms, prefer CI after tagging (cibuildwheel).

## Phase 3 — npm

OIDC cannot create a **new** package name. First upload is manual.

1. Log in:

   ```bash
   npm login
   npm whoami
   ```

1. Build **at least** the native addon for your machine:

   ```bash
   cd sdk/typescript
   npm install
   npm run build   # scripts/build-native.sh + tsc (napi-rs v3)
   ```

   If `@napi-rs/lzma` warns about Node engine, use Node **24.12+** or **22.20+** (`nvm install 24`).

1. First publish:

   ```bash
   ./scripts/publish/publish-npm.sh
   ```

   A full multi-platform npm package needs all five CI `.node` files; use CI for that after bootstrap.

1. **Trusted publisher**: [npm package → Publishing](https://www.npmjs.com/package/cyt-tool-compressor-sdk/access)

   - Repository: `qdrddr/cyt-tool-compressor`
   - Workflow filename: `publish-npm-sdk.yml`
   - Environment: `npm-sdk`

1. GitHub → **Environments** → `npm-sdk`.

## Phase 4 — Automated releases (after Phase 1–3)

```bash
task ci                                    # local gate
./scripts/publish/publish-git.sh bump-patch # or v0.1.0 if first tag
```

Or tag only (versions already synced):

```bash
./scripts/publish/publish.sh
```

Watch Actions:

1. `1. Publish cyt-tool-compressor to crates.io`
1. `2. Publish cyt-tool-compressor-sdk to PyPI`
1. `2. Publish cyt-tool-compressor-sdk to npm`

## Troubleshooting

| Problem                             | Fix                                                                                        |
| ----------------------------------- | ------------------------------------------------------------------------------------------ |
| `publish-git.sh` fails on `task ci` | Run `task ci` alone; fix the failing step.                                                 |
| PyPI/npm workflow never starts      | Parent `publish-crates.yml` must succeed first.                                            |
| npm 404 on CI publish               | Trusted publisher repo/workflow/environment mismatch, or package not created manually yet. |
| Version mismatch                    | `./scripts/publish/sync-version.sh 0.1.0`                                                  |

## Quick checklist

- [ ] Code pushed to `github.com/qdrddr/cyt-tool-compressor`
- [ ] `cargo publish` / `publish-crates.sh` succeeded once
- [ ] crates.io trusted publisher + GitHub env `crates`
- [ ] PyPI trusted publisher + GitHub env `pypi-sdk`
- [ ] `npm login` + `publish-npm.sh` once
- [ ] npm trusted publisher + GitHub env `npm-sdk`
- [ ] Tag `v0.1.0` via `publish-git.sh`
