# Contributing to Insomniac

Thank you for your interest in contributing to Insomniac! Whether you are reporting a bug, improving documentation, or submitting a pull request, this guide covers how to get set up and verify your changes.

## Code of Conduct

All contributors and maintainers are expected to follow our [Code of Conduct](CODE_OF_CONDUCT.md). For security vulnerabilities, please follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## Prerequisites

- **macOS on Apple Silicon (`aarch64-macos`)** — required for full builds and tests, as Insomniac links against macOS CoreGraphics and IOKit frameworks and compiles a small CoreGraphics C shim.
- **Xcode Command Line Tools** (`xcode-select --install`) — provides the Apple C compiler and macOS SDK headers.
- **[mise](https://mise.jdx.dev/)** — installs the pinned Rust (`1.100.1`), [Blood](https://blood-lang.org/) (`0.0.22`), [`hk`](https://hk.jdx.dev/), and linter versions defined in [`mise.toml`](mise.toml).

```bash
brew install mise
```

## Getting Started

Clone the repository, install the pinned toolchain, and enable the [`hk`](https://hk.jdx.dev/) pre-commit hook:

```bash
git clone https://github.com/ShipWorthyAI/insomniac.git
cd insomniac
mise trust
mise install
mise exec -- hk install --mise   # or `hk install --global --mise` once on Git 2.54+
```

Verify that your local setup passes the full verification gate:

```bash
mise run check
```

## Workspace Layout

```text
insomniac/
├── apps/
│   └── menubar/                  # Blood macOS menubar app
├── crates/
│   ├── insomniac/                # CLI binary crate
│   ├── insomniac-core/           # Shared library (config, engine, blink, mouse, C shim)
│   └── insomniac-ffi/            # C ABI over insomniac-core for the menubar app
├── docs/
│   └── CLI_CONTRACT.md           # CLI behavior specification
├── scripts/
│   ├── bundle-menubar.sh         # Packages and signs Insomniac.app and its DMG
│   ├── check-menubar-app.sh      # Checks and launches the built Insomniac.app
│   ├── version.sh                # Workspace version check/update helper
│   └── setup-github-release-secrets.sh
├── .github/workflows/            # CI and signed release workflows
├── Cargo.toml                    # Rust workspace manifest
├── hk.pkl                        # hk linters, formatters, and pre-commit hook config
├── mise.toml                     # Pinned tools and project tasks
└── mise.lock                     # Locked tool checksums
```

## Development Workflows

### CLI & core library

```bash
mise run build
mise run test
mise run run -- --help
mise run run -- --version
mise run run -- --dry-run --interval 3
```

To run the opt-in live cursor verification test (nudges the cursor 1 px and immediately restores it; requires an interactive graphical session):

```bash
INSOMNIAC_LIVE_CURSOR=1 mise exec -- cargo test -p insomniac-core cursor_move_uses_c_shim -- --nocapture
```

### Menubar app

```bash
mise run menubar-check           # typecheck and lint
mise run menubar-test            # tests, which need no menu bar
mise run menubar-dev             # build the app and run it from the terminal (macOS 27.0+)
```

To build a local (unsigned) release bundle or release binary:

```bash
mise run menubar-build           # produces target/release/bundle/macos/Insomniac.app and DMG
mise run menubar-app             # produces only the .app
mise run menubar-build-nobundle  # compiles the release binary without bundling
mise run menubar-verify          # checks the built .app and launches it with a temporary home
```

See [`apps/menubar/README.md`](apps/menubar/README.md) for menubar architecture and runtime behavior details.

### Linting, formatting, and git hooks (`hk`)

Linters, formatters, and the `pre-commit` hook are configured in [`hk.pkl`](hk.pkl) and integrated with `mise`:

```bash
mise run lint       # run `hk check --all` (rustfmt, clippy, Blood check and lint, shellcheck, shfmt, taplo, jactionlint, pkl, file hygiene)
mise run fix        # run `hk fix --all` to auto-fix formatting and lint issues
mise run pre-commit # run the pre-commit hook manually
```

## Standards & Verification

CI runs `mise run check` on every pull request via [`.github/workflows/ci.yml`](.github/workflows/ci.yml), and a separate job builds the unsigned `Insomniac.app`, launches it and tests it. That job uploads the DMG as `insomniac-unsigned-dmg`, so you can try a pull request without building it. Before opening or updating a PR, make sure all of the following pass:

- **Full verification gate (`mise run check`):**
  - `mise run version-check` (`./scripts/version.sh check`)
  - `mise run lint` (`hk check --all`, including `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `blood check`, `blood lint`, `shellcheck`, `shfmt`, `taplo`, `jactionlint`, `pkl`, and git hygiene checks)
  - `mise run build` (`cargo build`)
  - `mise run test` (`cargo test`)
  - `mise run menubar-test` (`blood test`, linked with the Rust core)
- **Rust edition & style:** Rust 2024 edition. Format and lint with `mise run fix`.
- **CLI contract:** Any change to CLI flags, config parsing, exit codes, stdout/stderr formatting, or blink semantics **must** stay aligned with [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) and include matching contract/integration tests.
- **Versioning:** Do not manually edit version numbers in `Cargo.toml` or `apps/menubar/package.blood` in feature PRs. Maintainers handle release version bumps with `scripts/version.sh set <version>`.

## Opening Issues & Pull Requests

### Issues

- Use the **Bug Report** or **Feature Request** issue forms on GitHub so maintainers have the macOS version, Apple Silicon chip, component (CLI vs. menubar), and reproduction details needed to help quickly.
- Before opening a new issue, search existing issues to avoid duplicates.

### Pull Requests

1. Fork the repository and create a descriptive branch from `main`.
2. Keep each PR focused on a single bug fix, feature, or documentation improvement.
3. Add or update unit/integration tests for your changes.
4. Update [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) and relevant READMEs if user-visible behavior changes.
5. Run `mise run check` (and `mise run menubar-build` and `mise run menubar-verify` if touching the menubar app).
6. Open a PR against `main` and complete the pull request checklist.

## Maintainer Releases

### Versioning

`Cargo.toml` is the source repository's primary version surface, and the `version` in `apps/menubar/package.blood` must match it. Use [`scripts/version.sh`](scripts/version.sh) instead of editing those files separately:

```bash
scripts/version.sh current
scripts/version.sh check
scripts/version.sh set 0.1.1
```

`scripts/version.sh set <version>` updates both manifests and refreshes `Cargo.lock`. `mise run check` enforces `mise run version-check` locally and in CI.

### Release workflow & secrets

[`.github/workflows/release.yml`](.github/workflows/release.yml) runs automatically when a version bump lands on `main` (re-running `mise run check` before packaging) and also supports manual `workflow_dispatch` runs on `main`. It:

1. Builds the macOS arm64 CLI tarball (`insomniac-darwin-arm64.tar.gz`) and signed/notarized Apple Silicon DMG (`Insomniac-<version>-darwin-arm64.dmg`).
2. Generates `checksums.txt`, keyless-signs a Sigstore Packslip bundle (`packslip.sigstore.json`), and emits GitHub Build Provenance attestations.
3. Publishes all assets atomically to a GitHub Release on `ShipWorthyAI/insomniac`.
4. Dispatches [`ShipWorthyAI/homebrew-tap`](https://github.com/ShipWorthyAI/homebrew-tap) to update both the Homebrew formula (`Formula/insomniac.rb`) and Homebrew cask (`Casks/insomniac.rb`).

Signing, notarization, and tap-dispatch secrets live in the GitHub **`release`** Environment (or selected organization secrets):

- `HOMEBREW_TAP_TOKEN` (write access to `ShipWorthyAI/homebrew-tap`)
- `APPLE_DEVELOPER_ID_CERTIFICATE_BASE64`, `APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD`, `APPLE_KEYCHAIN_PASSWORD`
- `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`
- `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_PRIVATE_KEY_BASE64`

To upload these secrets from local signing files placed in the gitignored [`certificates/`](certificates/README.md) directory:

```bash
scripts/setup-github-release-secrets.sh --env release
```

Packslip releases are signed by `.github/workflows/release.yml` on `main` (signer fingerprint `ps1_fu2xl7gwfjwz4ucqhhpzshptei`). Keep signing from this same workflow path so consumers pinning that fingerprint continue to accept future releases.
