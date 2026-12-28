# Agent guide — Insomniac

## Project context

Insomniac is a macOS cursor-blink utility, written in [Blood](https://blood-lang.org/). The pinned compiler comes from mise:

- **Core library:** `packages/core/` — config, schedule, engine, cursor, metrics and status file
- **CLI:** `packages/cli/` — see [`packages/cli/README.md`](packages/cli/README.md)
- **Menubar app:** `apps/menubar/` — macOS app (`ai.shipworthy.insomniac`), with its AppKit code in `native/shell.m`

The CLI must match [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md).

## Before you build

- Look for what already does the same job: commands, features of the menubar app, settings, docs, issues and open pull requests. Improve that where you can, instead of adding a second one next to it. In the pull request, say what exists today and what changes.

## Where files go

- Put only source files in `src/`.
- Put only test files, with their stand-ins, in the `test/` folder of the package they test.
- Name every Blood file in `test/` `*_tests.blood`, stand-ins and helpers too. Blood goes by the name, not the folder, to leave tests out of builds.
- Put only end-to-end tests in `test/e2e/`.
- Do not store ADRs (architecture decision records) in the repository. Put what contributors need to know in the normal docs.

## Task management

Open work, bug reports, and feature requests are tracked in **GitHub Issues** at `https://github.com/ShipWorthyAI/insomniac/issues`.

## Verification commands

Tool versions and project tasks live in [`mise.toml`](mise.toml), and linters/formatters/pre-commit hooks are configured in [`hk.pkl`](hk.pkl).

The full verification gate is `mise run check` (`version-check`, `hk check --all`, `build`, `test`). CI runs the same gate via [`.github/workflows/ci.yml`](.github/workflows/ci.yml), and a separate job builds, launches and tests `Insomniac.app` and the CLI on a Mac.

From the repository root:

```bash
mise run check
mise run lint
mise run fix
mise run run -- --help
mise run run -- --version
mise run test
mise run menubar-dev
```

## Docs to keep aligned

When changing layout, commands, or behavior, update as needed:

- [`README.md`](README.md) — user and contributor entry point
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contributor workflow, mise tasks, and `hk` hooks
- [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) — CLI behavior contract
- [`apps/menubar/README.md`](apps/menubar/README.md) — menubar app layout and runtime behavior
- [`packages/cli/README.md`](packages/cli/README.md) — CLI and core layout, and cursor permission notes
