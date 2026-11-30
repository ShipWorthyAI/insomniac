# Contributing to Insomniac

Thank you for your interest in contributing to Insomniac! Whether you are reporting a bug, improving documentation, or submitting a pull request, this guide covers how to get set up and verify your changes.

## Code of Conduct

All contributors and maintainers are expected to follow our [Code of Conduct](CODE_OF_CONDUCT.md). For security vulnerabilities, please follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## Prerequisites

- **macOS on Apple Silicon (`aarch64-macos`)** — required for full builds and tests, as Insomniac links against macOS CoreGraphics and IOKit frameworks and compiles a small CoreGraphics C shim.
- **Xcode Command Line Tools** (`xcode-select --install`) — provides the Apple C compiler and macOS SDK headers.
- **[mise](https://mise.jdx.dev/)** — installs the pinned Rust (`1.100.1`), `cargo-tauri` (`2.12.6`), [`hk`](https://hk.jdx.dev/), and linter versions defined in [`mise.toml`](mise.toml).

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
mise exec -- cargo check -p insomniac-menubar
mise run menubar-dev
```

To build a local (unsigned) release bundle or release binary:

```bash
mise run menubar-build           # produces target/release/bundle/macos/Insomniac.app and DMG
mise run menubar-build-nobundle  # compiles the release binary without bundling
```

See [`apps/menubar/README.md`](apps/menubar/README.md) for menubar architecture and runtime behavior details.

### Linting, formatting, and git hooks (`hk`)

Linters, formatters, and the `pre-commit` hook are configured in [`hk.pkl`](hk.pkl) and integrated with `mise`:

```bash
mise run lint       # run `hk check --all` (rustfmt, clippy, shellcheck, shfmt, taplo, jactionlint, pkl, file hygiene)
mise run fix        # run `hk fix --all` to auto-fix formatting and lint issues
mise run pre-commit # run the pre-commit hook manually
```

## Standards & Verification

CI runs `mise run check` on every pull request via [`.github/workflows/ci.yml`](.github/workflows/ci.yml). Before opening or updating a PR, make sure all of the following pass:

- **Full verification gate (`mise run check`):**
  - `mise run version-check` (`./scripts/version.sh check`)
  - `mise run lint` (`hk check --all`, including `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `shellcheck`, `shfmt`, `taplo`, `jactionlint`, `pkl`, and git hygiene checks)
  - `mise run build` (`cargo build`)
  - `mise run test` (`cargo test`)
- **Rust edition & style:** Rust 2024 edition. Format and lint with `mise run fix`.
- **CLI contract:** Any change to CLI flags, config parsing, exit codes, stdout/stderr formatting, or blink semantics **must** stay aligned with [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) and include matching contract/integration tests.
- **Versioning:** Do not manually edit version numbers in `Cargo.toml` or `apps/menubar/src-tauri/tauri.conf.json` in feature PRs. Maintainers handle release version bumps with `scripts/version.sh set <version>`.

## Opening Issues & Pull Requests

### Issues

- Use the **Bug Report** or **Feature Request** issue forms on GitHub so maintainers have the macOS version, Apple Silicon chip, component (CLI vs. menubar), and reproduction details needed to help quickly.
- Before opening a new issue, search existing issues to avoid duplicates.

### Pull Requests

1. Fork the repository and create a descriptive branch from `main`.
2. Keep each PR focused on a single bug fix, feature, or documentation improvement.
3. Add or update unit/integration tests for your changes.
4. Update [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) and relevant READMEs if user-visible behavior changes.
5. Run `mise run check` (and `mise exec -- cargo check -p insomniac-menubar` if touching the menubar app).
6. Open a PR against `main` and complete the pull request checklist.
