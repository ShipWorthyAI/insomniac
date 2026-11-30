# Insomniac menubar app

macOS menu-bar application for Insomniac (bundle ID: `ai.shipworthy.insomniac`), built with [Tauri v2](https://v2.tauri.app/). It wraps the shared [`insomniac-core`](../../crates/insomniac-core/) engine so you can start and stop cursor blinking from the tray without running the CLI in a terminal.

## Layout

```text
apps/menubar/
└── src-tauri/              # Rust/Tauri backend (workspace member: insomniac-menubar)
    ├── Cargo.toml
    ├── tauri.conf.json     # App id (ai.shipworthy.insomniac) and bundle targets
    ├── capabilities/
    ├── icons/              # App bundle + template tray icons
    └── src/
        ├── main.rs         # Entry point
        ├── lib.rs          # Tray icon, menu, plugins, Tauri setup
        ├── menu.rs         # Menu item IDs and helpers
        ├── tray_menu.rs    # Tray menu construction
        ├── diagnostics.rs  # Panic hook logging
        ├── config_store.rs # Persist config under Application Support
        ├── state.rs        # AppState, engine lifecycle, menu sync
        └── state/          # Keep-awake assertions, power events, metrics, countdown
```

The crate depends on `insomniac-core` for config validation, the controllable `Engine`, and mouse movement. The CLI in `crates/insomniac/` uses the same core library.

## Prerequisites

From the repository root:

```bash
mise trust
mise install   # Rust 1.96.0 + cargo-tauri (see .mise.toml)
```

`cargo-tauri` is installed via mise as `cargo:tauri-cli`.

## Build and run

All commands below are run from the **repository root** unless noted.

### Development

```bash
cd apps/menubar && mise exec -- cargo tauri dev
```

Or from the root:

```bash
mise exec -- cargo tauri dev --manifest-path apps/menubar/src-tauri/Cargo.toml
```

### Release bundle

```bash
cd apps/menubar && mise exec -- cargo tauri build
```

Produces a `.app` under `target/release/bundle/macos/` and a `.dmg` under `target/release/bundle/dmg/` (workspace target dir). From the repo root:

```bash
make menubar-build
```

`make menubar-build-nobundle` compiles the release binary without wrapping a `.app` (useful when bundling is slow or unavailable). Local builds may be unsigned. GitHub Releases on `main` use secrets from the `release` GitHub Environment to build, sign, notarize, staple, Packslip-sign, and publish the Apple Silicon DMG (`Insomniac-<version>-darwin-arm64.dmg`).

### Compile check (no GUI launch)

```bash
mise exec -- cargo check -p insomniac-menubar
```

## Runtime behavior

- **Bundle ID & logs:** Bundled as `ai.shipworthy.insomniac` (macOS 11.0+ Apple Silicon). Application logs are written to `~/Library/Logs/ai.shipworthy.insomniac/Insomniac.log`.
- **Accessory app:** No Dock icon; lives in the menu bar only (`ActivationPolicy::Accessory`).
- **Tray menu:** Status rows (`Running for ...`, `Blinking in ...`) while active, a Session section, a Settings section, and Quit. The inactive tray hides the Status rows.
- **Session section:** `Start` starts the engine and changes to `Stop` while blinking is active; `Usage` opens Blink metrics (`Session Blinks`, `All-time Blinks`, `Average per session`).
- **Settings section:** `Blink Interval` presets (1/3/5/10/15 minutes), `Start at login`, `Allow display sleep`, and a `Developer` submenu.
- **Start at login:** When enabled, macOS launches the menubar app at user login and begins an active session. The same setting also auto-starts a session after system wake. Enabling the tray toggle starts a session immediately.
- **Developer submenu:** `Dry Run` and `Verbose logging`.
- **Schedule:** Optional `schedule_start`, `schedule_end`, and `schedule_weekdays` in `~/Library/Application Support/insomniac/config.json` restrict cursor movement to work hours (shared with CLI).
- **Tray icons:** Template PNGs switch between inactive (stopped) and active (engine running), with a brief blink animation on each blink.
- **Engine:** Shared `insomniac-core` `Engine` started and stopped from the `Start`/`Stop` command; interval, dry-run, and display-sleep policy changes restart the active session immediately.
- **Keep awake:** Active sessions prevent **automatic** idle system sleep. With `Allow display sleep` checked, Insomniac uses a system-idle assertion so the display, screen saver, hot corners, and lock screen can behave normally. With it unchecked, Insomniac also keeps the display awake. You can still put the Mac to sleep manually (Apple menu Sleep, lid close, etc.); the active session stops for that sleep, and if **Start at login** is enabled a new session starts on wake.
- **Config:** Persisted to `~/Library/Application Support/insomniac/config.json` (same flat keys as the CLI plus menubar keys such as `allow_display_sleep`).
- **Runtime status & metrics:** The CLI and menubar app share `~/Library/Application Support/insomniac/status.json` as a single-instance status file (if both are active, `insomniac --status` reports the most recent writer) and `~/Library/Application Support/insomniac/metrics.json` for Blink usage totals.

## Related docs

- [`docs/CLI_CONTRACT.md`](../../docs/CLI_CONTRACT.md) — CLI flag and config semantics (menubar uses the same config model)
- [`README.md`](../../README.md) — project overview, installation, and verification
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md) — contributor workflow and verification commands
- [`AGENTS.md`](../../AGENTS.md) — maintainer and agent guide
