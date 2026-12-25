# Insomniac menubar app

macOS menu-bar application for Insomniac (bundle ID: `ai.shipworthy.insomniac`), written in [Blood](https://blood-lang.org/). It wraps the shared [`insomniac-core`](../../crates/insomniac-core/) engine so you can start and stop cursor blinking from the tray without running the CLI in a terminal.

## Layout

```text
apps/menubar/
├── package.blood            # Version, pinned compiler, and what to link
├── Info.plist               # App id and the rest of the bundle's keys, except the version
├── icons/                   # App icon + template tray icons
├── native/
│   ├── shell.h              # Everything the app asks of macOS, as C functions
│   ├── shell.m              # AppKit and IOKit behind them
│   └── shell_stub.c         # Lets the tests link on Linux
├── src/                     # The app. Tests are next to each file, in *_tests.blood
│   ├── main.blood           # Entry point, and the callback for every shell event
│   ├── app.blood            # What each event does: session life cycle and menu state
│   ├── menu.blood           # Menu rows, labels and item codes
│   ├── status.blood         # "Running for ..." and "Blinking in ..."
│   ├── blink.blood          # Tray icon animation
│   ├── keep_awake.blood     # Which power assertion a session holds
│   ├── login_item.blood     # Start at login
│   ├── single_instance.blood
│   ├── app_log.blood
│   ├── core.blood           # The Rust core as a Blood service
│   ├── shell.blood          # The shell as a Blood service
│   └── fakes_tests.blood    # In-memory stand-ins for those services
└── vendor/lib/              # libinsomniac_ffi.a, built by `mise run menubar-core` (ignored by git)
```

The app has three parts:

- **The Rust core.** Config, the engine, cursor movement, metrics and the status file stay in `insomniac-core`, so the app and the CLI can't disagree about them. [`crates/insomniac-ffi`](../../crates/insomniac-ffi/) exposes what the app needs as C functions in a static archive. Its crate docs define ownership, threading and errors.
- **The shell.** `native/shell.m` owns the menu bar item, the run loop, power assertions and sleep notifications. It decides nothing.
- **The app.** Blood code decides what to do about each event. Everything runs on the main thread, one event at a time. The engine's thread only queues its events and wakes the main thread.

## Prerequisites

macOS 27.0 or later on Apple Silicon, and the Xcode Command Line Tools. From the repository root:

```bash
mise trust
mise install   # Rust, Blood and the hk linters (see mise.toml)
```

## Build and run

All commands below are run from the **repository root**.

### Development

```bash
mise run menubar-check   # typecheck and lint
mise run menubar-test    # tests, which use fakes instead of the menu bar
mise run menubar-dev     # build Insomniac.app and run it with its log in the terminal
```

Quit an installed copy of Insomniac before `menubar-dev`: only one copy runs at a time. `Start at login` registers whichever copy you turn it on in.

`mise run menubar-check` and `mise run menubar-test` also work on Linux.

### Release bundle

```bash
mise run menubar-build
mise run menubar-verify   # check the .app, launch it with a temporary home, and start a session
```

`menubar-build` produces a `.app` under `target/release/bundle/macos/` and a `.dmg` under `target/release/bundle/dmg/`. `mise run menubar-app` skips the DMG, and `mise run menubar-build-nobundle` only compiles `target/release/insomniac-menubar`.

Local builds are signed ad hoc, so other Macs refuse them. [`scripts/bundle-menubar.sh`](../../scripts/bundle-menubar.sh) lists the environment variables that sign and notarize the app. GitHub Releases on `main` use secrets from the `release` GitHub Environment to build, sign, notarize, staple, Packslip-sign, publish the Apple Silicon DMG (`Insomniac-<version>-darwin-arm64.dmg`), and update the Homebrew cask (`Casks/insomniac.rb`).

## Runtime behavior

- **Bundle ID & logs:** Bundled as `ai.shipworthy.insomniac` (macOS 27.0+ Apple Silicon). Application logs are written to `~/Library/Logs/ai.shipworthy.insomniac/Insomniac.log`.
- **Accessory app:** No Dock icon; lives in the menu bar only (`NSApplicationActivationPolicyAccessory`).
- **Single instance:** A second copy tells the first one, through `/tmp/ai_shipworthy_insomniac_si.sock`, and exits.
- **Tray menu:** Status rows (`Running for ...`, `Blinking in ...`) while active, a Session section, a Settings section, and Quit. The inactive tray hides the Status rows.
- **Session section:** `Start` starts the engine and changes to `Stop` while blinking is active; `Usage` opens Blink metrics (`Session Blinks`, `All-time Blinks`, `Average per session`).
- **Settings section:** `Blink Interval` presets (1/3/5/10/15 minutes), `Start at login`, `Allow display sleep`, and a `Developer` submenu.
- **Start at login:** When enabled, macOS launches the menubar app at user login (`~/Library/LaunchAgents/Insomniac.plist`) and begins an active session. The same setting also auto-starts a session after system wake. Enabling the tray toggle starts a session immediately.
- **Developer submenu:** `Dry Run` and `Verbose logging`.
- **Schedule:** Optional `schedule_start`, `schedule_end`, and `schedule_weekdays` in `~/Library/Application Support/insomniac/config.json` restrict cursor movement to work hours (shared with CLI).
- **Tray icons:** Template PNGs switch between inactive (stopped) and active (engine running), with a brief blink animation on each blink.
- **Engine:** Shared `insomniac-core` `Engine` started and stopped from the `Start`/`Stop` command; interval, dry-run, and display-sleep policy changes restart the active session immediately. If the engine fails, the session ends and the reason stays in the menu until the next session.
- **Keep awake:** Active sessions prevent **automatic** idle system sleep. With `Allow display sleep` checked, Insomniac uses a system-idle assertion so the display, screen saver, hot corners, and lock screen can behave normally. With it unchecked, Insomniac also keeps the display awake. You can still put the Mac to sleep manually (Apple menu Sleep, lid close, etc.); the active session stops for that sleep, and if **Start at login** is enabled a new session starts on wake.
- **Config:** Persisted to `~/Library/Application Support/insomniac/config.json` (same flat keys as the CLI plus menubar keys such as `allow_display_sleep`).
- **Runtime status & metrics:** The CLI and menubar app share `~/Library/Application Support/insomniac/status.json` as a single-instance status file (if both are active, `insomniac --status` reports the most recent writer) and `~/Library/Application Support/insomniac/metrics.json` for Blink usage totals.

## Related docs

- [`docs/CLI_CONTRACT.md`](../../docs/CLI_CONTRACT.md) — CLI flag and config semantics (menubar uses the same config model)
- [`README.md`](../../README.md) — project overview, installation, and verification
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md) — contributor workflow and verification commands
- [`AGENTS.md`](../../AGENTS.md) — maintainer and agent guide
