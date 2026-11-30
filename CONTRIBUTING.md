# Contributing to Insomniac

Thank you for your interest in contributing to Insomniac! Whether you are reporting a bug, improving documentation, or submitting a pull request, this guide covers how to get set up and verify your changes.

## Code of Conduct

All contributors and maintainers are expected to follow our [Code of Conduct](CODE_OF_CONDUCT.md). For security vulnerabilities, please follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## Prerequisites

- **macOS on Apple Silicon (`aarch64-macos`)** — required for full builds and tests, as Insomniac links against macOS CoreGraphics and IOKit frameworks and compiles a small CoreGraphics C shim.
- **Xcode Command Line Tools** (`xcode-select --install`) — provides the Apple C compiler and macOS SDK headers.
- **[mise](https://mise.jdx.dev/)** — installs the exact pinned Rust (`1.96.0`) and `cargo-tauri` (`2.11.3`) versions defined in [`.mise.toml`](.mise.toml).

```bash
brew install mise
```

## Getting Started

Clone the repository and install the pinned toolchain from the repository root:

```bash
git clone https://github.com/ShipWorthyAI/insomniac.git
cd insomniac
mise trust
mise install
```

Verify that your local setup passes the full verification gate:

```bash
make check
```

In a fresh shell without mise activation on your `PATH`, prefix commands with `mise exec --`:

```bash
mise exec -- make check
```

## Development Workflows

### CLI & core library

```bash
mise exec -- cargo build
mise exec -- cargo test
mise exec -- cargo run -p insomniac -- --help
mise exec -- cargo run -p insomniac -- --version
mise exec -- cargo run -p insomniac -- --dry-run --interval 3
```

To run the opt-in live cursor verification test (nudges the cursor 1 px and immediately restores it; requires an interactive graphical session):

```bash
INSOMNIAC_LIVE_CURSOR=1 mise exec -- cargo test -p insomniac-core cursor_move_uses_c_shim -- --nocapture
```

### Menubar app

```bash
mise exec -- cargo check -p insomniac-menubar
cd apps/menubar && mise exec -- cargo tauri dev
```

To build a local (unsigned) release bundle or release binary:

```bash
make menubar-build           # produces target/release/bundle/macos/Insomniac.app and DMG
make menubar-build-nobundle  # compiles the release binary without bundling
```

See [`apps/menubar/README.md`](apps/menubar/README.md) for menubar architecture and runtime behavior details.

## Standards & Verification

CI runs `make check` on every pull request via [`.github/workflows/ci.yml`](.github/workflows/ci.yml). Before opening or updating a PR, make sure all of the following pass:

- **Full Rust gate:** `make check` runs:
  - `make fmt-check` (`cargo fmt --check`)
  - `make version-check` (`./scripts/version.sh check`)
  - `make build` (`cargo build`)
  - `make test` (`cargo test`)
  - `make clippy` (`cargo clippy -- -D warnings`)
- **Rust edition & style:** Rust 2024 edition. Format code with `mise exec -- cargo fmt` and resolve all Clippy warnings cleanly.
- **CLI contract:** Any change to CLI flags, config parsing, exit codes, stdout/stderr formatting, or blink semantics **must** stay aligned with [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) and include matching contract/integration tests.
- **Scripts & workflows:** If you touch shell scripts under `scripts/` or workflows under `.github/workflows/`, run `shellcheck` and `actionlint` respectively.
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
5. Run `make check` (and `mise exec -- cargo check -p insomniac-menubar` if touching the menubar app).
6. Open a PR against `main` and complete the pull request checklist.

### Note on `.backlog/`

This repository uses Backlog.md (`.backlog/`) for internal maintainer task tracking. **External contributors do not need the `backlog` CLI installed** — normal GitHub issues and pull requests are the right way to contribute. Please do not edit files under `.backlog/` manually.
