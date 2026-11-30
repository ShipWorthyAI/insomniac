# Agent guide — Insomniac

## Project context

Insomniac is a macOS cursor-blink utility implemented in Rust:

- **CLI:** `crates/insomniac/` — see [`crates/insomniac/README.md`](crates/insomniac/README.md)
- **Core library:** `crates/insomniac-core/` — config, blink, mouse, C shim
- **Menubar app:** `apps/menubar/` — Tauri v2 macOS app (`ai.shipworthy.insomniac`; requires `cargo-tauri` from mise)

The CLI must match [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md).

## Task management

Open work, bug reports, and feature requests are tracked in **GitHub Issues** at `https://github.com/ShipWorthyAI/insomniac/issues`.

## Verification commands

Tool versions and project tasks live in [`mise.toml`](mise.toml), and linters/formatters/pre-commit hooks are configured in [`hk.pkl`](hk.pkl).

The full verification gate is `mise run check` (`version-check`, `hk check --all`, `build`, `test`). CI runs the same gate via [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

From the repository root:

```bash
mise run check
mise run lint
mise run fix
mise run run -- --help
mise run run -- --version
mise exec -- cargo check -p insomniac-menubar
mise run menubar-dev
```

## Docs to keep aligned

When changing layout, commands, or behavior, update as needed:

- [`README.md`](README.md) — user and contributor entry point
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contributor workflow, mise tasks, and `hk` hooks
- [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) — CLI behavior contract
- [`apps/menubar/README.md`](apps/menubar/README.md) — menubar app layout and runtime behavior
- [`crates/insomniac/README.md`](crates/insomniac/README.md) — CLI internals and cursor permission notes
