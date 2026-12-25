<p align="center">
  <img src="./docs/assets/insomniac-blink.gif" alt="Insomniac Icon" width="128" height="128" />
</p>

<h1 align="center">Insomniac</h1>

<p align="center">
  <strong>Keep your Mac awake by gently blinking the mouse cursor</strong>
</p>

<p align="center">
  <a href="#install">Install</a> •
  <a href="#menubar-app">Menubar App</a> •
  <a href="#cli-usage">CLI Usage</a> •
  <a href="#verify-release-artifacts">Verify Releases</a> •
  <a href="./CONTRIBUTING.md">Contributing</a>
</p>

---

## Overview

Insomniac is a lightweight macOS utility that keeps your Mac awake by gently blinking the mouse cursor (1–2 px and back) at a configurable interval.

- **Menubar App (`Insomniac.app`)** — menu-bar-only tray app with start/stop controls, live countdown, Blink usage stats, display-sleep policy, and login/wake auto-start.
- **CLI (`insomniac`)** — terminal utility supporting config files (JSON, TOML, YAML), schedules, idle detection, one-shot mode, and status inspection.

## Install

Requires **Apple Silicon (`arm64`)** with **macOS 15.0+** for the menubar app or **macOS 11.0+** for the CLI.

### 1. mise (Recommended — no Homebrew required)

Install the menubar app and/or CLI directly with [mise](https://mise.jdx.dev/) using its built-in [Homebrew formulae](https://mise.jdx.dev/bootstrap/packages/brew.html#homebrew-formulae-brew) and [Homebrew casks](https://mise.jdx.dev/bootstrap/packages/brew-cask.html) managers:

```bash
# Menubar app (installs Insomniac.app into /Applications)
mise bootstrap packages use -g brew-cask:shipworthyai/tap/insomniac

# CLI
mise bootstrap packages use -g brew:shipworthyai/tap/insomniac
```

For the CLI, you can also install via mise's [Packslip](https://packslip.dev/) backend (verifies the Sigstore-signed release manifest and checksum):

```bash
mise use -g packslip:ShipWorthyAI/insomniac
```

### 2. Homebrew / Homebrew Cask

```bash
# Menubar app
brew install --cask shipworthyai/tap/insomniac

# CLI
brew install --formula shipworthyai/tap/insomniac
```

### 3. Direct Download (macOS DMG)

1. Download `Insomniac-<version>-darwin-arm64.dmg` from [GitHub Releases](https://github.com/ShipWorthyAI/insomniac/releases).
2. Open the DMG and drag **`Insomniac.app`** into **`Applications`**.
3. Launch **Insomniac** from Applications — it runs in the menu bar with no Dock icon.

**macOS permissions:** Insomniac uses cursor warping rather than synthetic clicks, which normally works without an Accessibility prompt. If cursor movement fails on your macOS version, allow **Insomniac** (or your terminal app for the CLI) under **System Settings → Privacy & Security → Accessibility** and **Input Monitoring**.

## Menubar App

- **Session:** Start/Stop blinking, view live `Running for` and `Blinking in` status rows, and check **Usage** (`Session Blinks`, `All-time Blinks`, `Average per session`).
- **Settings:** Choose a **Blink Interval** (`1`, `3`, `5`, `10`, or `15` minutes), toggle **Start at login**, toggle **Allow display sleep**, or open **Developer** (`Dry Run`, `Verbose logging`).
- **Start at login & wake:** When enabled, Insomniac starts an active session automatically at login and after system wake.
- **Sleep behavior:** Active sessions prevent automatic idle sleep. With **Allow display sleep** checked, your screen, screen saver, and lock screen still behave normally; uncheck it to keep the display awake too. Manual sleep (Apple menu → Sleep or closing the lid) always works and stops the active session cleanly.
- **Files & logs:** Settings and usage stats are stored in `~/Library/Application Support/insomniac/` (`config.json`, `status.json`, `metrics.json`) and shared with the CLI. App logs live at `~/Library/Logs/ai.shipworthy.insomniac/Insomniac.log`.

## CLI Usage

```bash
insomniac                                      # blink every 3 minutes (default)
insomniac --interval 5 --verbose               # custom interval with debug logs
insomniac --dry-run --once                     # preview one blink cycle without moving the cursor
insomniac --config ~/.config/insomniac.toml    # load settings from a config file
insomniac --status                             # show effective config, runtime state, and Blink stats
insomniac --version                            # print version and exit
```

### Options

| Flag | Description |
|------|-------------|
| `--interval <minutes>` | Interval between blinks in whole minutes (default: `3`) |
| `--dry-run` | Log actions without moving the cursor |
| `--verbose` | Enable debug logging |
| `--config <path>` | Load config file (`.json`, `.toml`, `.yaml`, `.yml`) |
| `--once` | Perform one blink cycle and exit |
| `--status` | Print effective config, runtime state, and Blink stats, then exit |
| `--idle-threshold <seconds>` | Skip blink while user input occurred within N seconds (`0` = off) |
| `--schedule-start <HH:MM>` | Daily blink window start (24-hour, requires `--schedule-end`) |
| `--schedule-end <HH:MM>` | Daily blink window end (24-hour, requires `--schedule-start`; overnight windows supported) |
| `--schedule-weekdays <days>` | Optional weekday mask (`mon,tue`, `weekdays`, or bitmask `1`–`127`) |
| `--version`, `-V` | Print version and exit |
| `--help`, `-h` | Show help and exit |

### Config files

Insomniac accepts flat key/value JSON, TOML, or YAML config files. CLI flags override config file settings, which override built-in defaults.

```json
{
  "interval": 3,
  "dry_run": false,
  "verbose": false,
  "allow_display_sleep": true,
  "schedule_start": "09:00",
  "schedule_end": "17:00",
  "schedule_weekdays": "weekdays"
}
```

TOML (`interval = 3`, `dry_run = false`) and YAML (`interval: 3`, `dry_run: false`) use the same keys. See [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) for the full CLI specification.

## Contributing & Documentation

- **[Contributing Guide](CONTRIBUTING.md)** — building from source, workspace layout, `mise` tasks, `hk` hooks, and release workflow
- **[CLI Behavior Contract](docs/CLI_CONTRACT.md)** — complete CLI flags, config precedence, and exit behavior
- **[Menubar App Docs](apps/menubar/README.md)** — menubar app internals and development commands
- **[Security Policy](SECURITY.md)** — how to report security issues privately
- **[Code of Conduct](CODE_OF_CONDUCT.md)** — community standards

## Verify Release Artifacts

Releases include Apple Developer ID signing and notarization (for the DMG), SHA-256 checksums (`checksums.txt`), GitHub Build Provenance attestations, and a Sigstore-signed [Packslip](https://packslip.dev/) bundle (`packslip.sigstore.json`) with signer fingerprint `ps1_fu2xl7gwfjwz4ucqhhpzshptei`:

```bash
packslip verify packslip.sigstore.json \
  --artifact Insomniac-<version>-darwin-arm64.dmg \
  --pin ps1_fu2xl7gwfjwz4ucqhhpzshptei

gh attestation verify Insomniac-<version>-darwin-arm64.dmg --repo ShipWorthyAI/insomniac
shasum -a 256 -c checksums.txt
```

## License

Insomniac is licensed under the [MIT License](LICENSE).
