# Insomniac - Project Plan

## Overview

A macOS Apple Silicon (`aarch64-macos`) program that moves the mouse cursor periodically to keep the computer awake, using small blink movements (1–2 pixels) and configurable intervals.

The repository is a Rust workspace with three deliverables:

1. **`insomniac-core`** — shared config, blink, mouse, and controllable engine
2. **`insomniac` CLI** — terminal entry point; behavior in [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md)
3. **`apps/menubar`** — Tauri v2 menu-bar app (`ai.shipworthy.insomniac`); see [`apps/menubar/README.md`](apps/menubar/README.md)

Enhancement ideas not yet scheduled live in [`FUTURE.md`](FUTURE.md) and are promoted into Backlog tasks as needed.

## Task tracking

**Open maintainer work is tracked in Backlog.md**, not in this file or `TODO.md` (external contributors can open GitHub issues and PRs directly without installing `backlog`).

```bash
backlog task list --plain
backlog search "query" --plain
```

`PLAN.md` describes architecture and historical design phases. `TODO.md` summarizes verification status and points to Backlog for actionable items.

## Architecture

```text
insomniac/
├── apps/menubar/              # Tauri v2 menu-bar app (insomniac-menubar)
│   └── src-tauri/src/
│       ├── lib.rs             # Tray icon, menu, accessory mode, plugins
│       ├── menu.rs            # Menu item IDs and helpers
│       ├── tray_menu.rs       # Tray menu construction
│       ├── state.rs           # Engine lifecycle + menu sync
│       ├── state/             # Keep-awake assertions, power events, metrics, countdown
│       ├── diagnostics.rs     # Panic hook logging
│       └── config_store.rs    # ~/Library/Application Support/insomniac/
├── docs/CLI_CONTRACT.md
├── crates/
│   ├── insomniac/             # CLI binary (args, signals, engine runner)
│   │   └── src/
│   │       ├── main.rs
│   │       ├── cli.rs
│   │       ├── signal.rs
│   │       └── usage_metrics.rs
│   └── insomniac-core/        # Shared library (CLI + menubar)
│       ├── csrc/              # CoreGraphics C shim (insomniac_cg)
│       └── src/
│           ├── config.rs      # Configuration loading and persistence
│           ├── metrics.rs     # Versioned Blink usage metrics
│           ├── blink.rs       # Blink movement logic
│           ├── mouse.rs       # macOS Core Graphics cursor APIs
│           ├── log.rs         # Logging utilities
│           ├── engine.rs      # Controllable blink loop
│           ├── runtime_status.rs # Shared runtime status file
│           ├── schedule.rs    # Daily/weekday window matching
│           └── idle.rs        # User idle threshold checks
├── .github/workflows/ci.yml
├── .github/workflows/release.yml
├── scripts/
│   ├── version.sh
│   └── setup-github-release-secrets.sh
├── FUTURE.md                  # Untriaged ideas → Backlog
└── PLAN.md                    # This file
```

### Menubar app

| Piece | Role |
|-------|------|
| `apps/menubar/src-tauri` | Tauri shell: tray menu, no Dock icon, bundles `.app`/`.dmg` (`ai.shipworthy.insomniac`) |
| `insomniac-core::Engine` | Start/stop blink loop; events drive tray status and blink countdown |
| `config_store.rs` | Load/save JSON config under Application Support |
| `insomniac-core::metrics` | Persist `metrics.json` with `schema_version`, all-time Blink count, session count, and average calculation |
| Tray menu | Active, interval, Start at login, Allow display sleep, Developer controls, and Blink metric rows |

Blink usage metrics live at `~/Library/Application Support/insomniac/metrics.json`. Schema version `1` contains `schema_version`, `total_blinks`, and `session_count`; the average Blinks per session value is derived when displayed. The file is designed for extension: readers ignore unknown fields, restore a missing schema version to the current default, and writes replace the JSON atomically via a temporary file and rename. There is no cross-process merge or lock, so concurrent writers use last-writer-wins semantics.

Build/run (from repo root; see [`apps/menubar/README.md`](apps/menubar/README.md)):

```bash
mise exec -- cargo check -p insomniac-menubar
mise exec -- cargo tauri dev --manifest-path apps/menubar/src-tauri/Cargo.toml
make menubar-build          # bundle Insomniac.app and DMG under target/release/bundle/
make menubar-build-nobundle # release binary without .app wrapper
```

## Verification & Release Pipeline

| Piece | Purpose |
|-------|---------|
| `docs/CLI_CONTRACT.md` | CLI behavior specification |
| `make check` | Local verification gate (fmt, source-version check, build, test, clippy) |
| `scripts/version.sh check` | Cargo/Tauri source-version consistency check |
| `.github/workflows/ci.yml` | CI runs `make check` on macOS for PRs and `main` |
| `.github/workflows/release.yml` | Automatic on `main` version bumps (after CI passes) and manual `workflow_dispatch` on `main`; uses the GitHub `release` Environment to build and publish the signed/notarized Apple Silicon DMG (`Insomniac-<version>-darwin-arm64.dmg`), CLI tarball (`insomniac-darwin-arm64.tar.gz`), `checksums.txt`, Sigstore-signed Packslip bundle (`packslip.sigstore.json`), and GitHub Build Provenance attestations directly on `ShipWorthyAI/insomniac` GitHub Releases, then dispatches `ShipWorthyAI/homebrew-tap` directly from the source release |

## Historical implementation phases

The phases below guided the original build. They are **not** a live completion checklist—see Backlog for current status.

### Phase 1: Project Setup
- Rust workspace, macOS Apple Silicon target, CoreGraphics linkage

### Phase 2: CLI Argument Parsing
- `--interval`, `--dry-run`, `--verbose`, `--config`, `--version`, `--help`

### Phase 3: Configuration System
- JSON/TOML/YAML loading; CLI overrides file; defaults

### Phase 4: Signal Handling
- SIGINT / SIGTERM graceful shutdown

### Phase 5: Logging System
- Info, debug, error levels; color; verbose gating

### Phase 6: Mouse Movement (CoreGraphics)
- Read position, blink offset, restore; `CGDisplayMoveCursorToPoint`

### Phase 7: Blink Logic
- 1–2 pixel randomized offset with bounds clamping

### Phase 8: Main Loop
- Configurable interval timer, blink cycle, shutdown handling

### Phase 9: Testing
- Unit and integration tests per module; dry-run and signal coverage

### Phase 10: Build & Documentation
- Verification commands, README, CLI documentation

## Key dependencies

- macOS CoreGraphics and IOKit frameworks
- Rust: `core-graphics`, `serde`/`serde_json` for config
- C shim: `crates/insomniac-core/csrc/` (`insomniac_cg`)

## Build target

- Platform: macOS Apple Silicon
- Target: `aarch64-macos`

## CLI usage

```bash
mise exec -- cargo run -p insomniac -- --interval 3 --dry-run --verbose
mise exec -- cargo run -p insomniac -- --config config.yaml
mise exec -- cargo run -p insomniac -- --version
```

## Verification commands

From the repository root (pinned toolchain via mise):

```bash
make check
scripts/version.sh check
mise exec -- cargo run -p insomniac -- --help
mise exec -- cargo run -p insomniac -- --version
```

See [`README.md`](README.md) for full command details and [`TODO.md`](TODO.md) for the current verification snapshot.
