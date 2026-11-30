# Insomniac

Insomniac is an open-source macOS (Apple Silicon) menubar app and CLI utility that keeps your Mac awake by gently blinking the mouse cursor (1–2 px and back) at a configurable interval. Written in Rust, MIT licensed, and distributed as a signed and notarized Apple Silicon DMG alongside a Homebrew CLI formula.

- **Menubar App (`Insomniac.app`)** — lightweight Tauri v2 tray app with start/stop controls, live countdown, Blink usage metrics, keep-awake assertions, and wake auto-start.
- **CLI (`insomniac`)** — terminal utility with config files (JSON/TOML/YAML), schedules, idle gating, one-shot mode, and status inspection; specified in [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md).

## Install

Requires **macOS 11.0+ on Apple Silicon (`arm64`)**.

### 1. CLI via mise

Install the `insomniac` CLI with [mise](https://mise.jdx.dev/) using its built-in [Packslip](https://packslip.dev/) backend (automatically verifies the Sigstore-signed release manifest and artifact digest):

```bash
mise use -g packslip:ShipWorthyAI/insomniac
```

You can also install from GitHub Releases directly with mise:

```bash
mise use -g github:ShipWorthyAI/insomniac
```

### 2. CLI via Homebrew

Install the `insomniac` CLI binary from the ShipWorthyAI Homebrew tap:

```bash
brew install shipworthyai/tap/insomniac
```

Or tap first and install:

```bash
brew tap shipworthyai/tap
brew install insomniac
```

The formula lives in [`ShipWorthyAI/homebrew-tap`](https://github.com/ShipWorthyAI/homebrew-tap) and installs the `insomniac` CLI binary only.

### 3. Menubar App (macOS DMG)

1. Download the latest signed and notarized `Insomniac-<version>-darwin-arm64.dmg` from [GitHub Releases](https://github.com/ShipWorthyAI/insomniac/releases).
2. Open the DMG and drag **`Insomniac.app`** into **`Applications`**.
3. Launch **Insomniac** from Applications — it lives in your menu bar with no Dock icon.

**macOS permissions:** Insomniac uses CoreGraphics cursor warping (`CGDisplayMoveCursorToPoint`) rather than synthetic click events, which normally works without an Accessibility prompt. If cursor movement fails on your macOS version, open **System Settings → Privacy & Security** and allow **Insomniac** under **Accessibility** and **Input Monitoring** (or your terminal app when running the CLI).

### Verify release artifacts (Packslip & checksums)

Every GitHub Release on `ShipWorthyAI/insomniac` includes:

- `Insomniac-<version>-darwin-arm64.dmg` — signed and notarized macOS menubar app
- `insomniac-darwin-arm64.tar.gz` — macOS Apple Silicon CLI tarball
- `checksums.txt` — SHA-256 checksums for the release archives
- `packslip.sigstore.json` — Sigstore keyless-signed [Packslip](https://packslip.dev/) release bundle
- GitHub Build Provenance attestations

Verify downloaded artifacts with [Packslip](https://packslip.dev/) pinned to the official signer fingerprint (`ps1_fu2xl7gwfjwz4ucqhhpzshptei`):

```bash
packslip verify packslip.sigstore.json \
  --artifact Insomniac-<version>-darwin-arm64.dmg \
  --pin ps1_fu2xl7gwfjwz4ucqhhpzshptei
packslip verify packslip.sigstore.json \
  --artifact insomniac-darwin-arm64.tar.gz \
  --pin ps1_fu2xl7gwfjwz4ucqhhpzshptei
```

You can also install the CLI directly with Packslip:

```bash
packslip install github.com/ShipWorthyAI/insomniac --pin ps1_fu2xl7gwfjwz4ucqhhpzshptei
```

You can also verify GitHub Build Provenance attestations with the GitHub CLI and verify raw SHA-256 digests against `checksums.txt`:

```bash
gh attestation verify Insomniac-<version>-darwin-arm64.dmg --repo ShipWorthyAI/insomniac
gh attestation verify insomniac-darwin-arm64.tar.gz --repo ShipWorthyAI/insomniac
shasum -a 256 -c checksums.txt
```

## Menubar App

The menubar app (`ai.shipworthy.insomniac`) runs as a menu-bar-only accessory app powered by the shared `insomniac-core` engine.

- **Tray menu:** While active, displays Status rows (`Running for ...` and `Blinking in ...`), followed by **Session** (`Start`/`Stop` and **Usage** submenu), **Settings**, and **Quit**. When inactive, the Status rows are hidden.
- **Usage metrics:** Tracks `Session Blinks`, `All-time Blinks`, and `Average per session` (shared with the CLI).
- **Settings:** `Blink Interval` presets (`1`, `3`, `5`, `10`, `15` minutes), `Start at login`, `Allow display sleep`, and a **Developer** submenu (`Dry Run` and `Verbose logging`).
- **Start at login & wake auto-start:** When **Start at login** is enabled, macOS launches Insomniac at login with an active session and automatically starts a new session after system wake.
- **Display sleep policy:** Active sessions prevent **automatic** idle system sleep. With **Allow display sleep** checked, Insomniac uses a system-idle assertion so the display, screen saver, hot corners, and lock screen behave normally. With it unchecked, Insomniac uses a display-idle assertion to keep the display awake too.
- **Manual sleep:** Sleeping your Mac manually (Apple menu → Sleep, closing the lid, etc.) always works and stops the active session cleanly.

### Shared files & logs

| File | Purpose |
|------|---------|
| `~/Library/Application Support/insomniac/config.json` | Persisted configuration shared by the menubar app and CLI |
| `~/Library/Application Support/insomniac/status.json` | Single-instance runtime status read by `insomniac --status` |
| `~/Library/Application Support/insomniac/metrics.json` | Shared Blink usage metrics (`schema_version`, `total_blinks`, `session_count`) |
| `~/Library/Logs/ai.shipworthy.insomniac/Insomniac.log` | Menubar application logs |

Both the menubar app and CLI contribute to `metrics.json` (each validated CLI blink run counts one session, including `--once` and `--dry-run`, while only live cursor moves increment `total_blinks`). Writes replace the file atomically via a temporary-file rename; if multiple Insomniac instances run concurrently, `status.json` and `metrics.json` use last-writer-wins semantics.

Full menubar documentation: [`apps/menubar/README.md`](apps/menubar/README.md).

## CLI Usage & Options

```bash
insomniac                                      # blink every 3 minutes (default)
insomniac --interval 5 --verbose               # custom interval with debug logs
insomniac --dry-run --once                     # preview one blink cycle without moving the cursor
insomniac --config ~/.config/insomniac.toml    # load settings from a config file
insomniac --status                             # print effective config, runtime state, and metrics
insomniac --version                            # print version and exit
```

### Options

- `--interval <minutes>`: interval between blinks in whole minutes (default: `3`, max: `307445734`)
- `--dry-run`: log actions without moving the cursor
- `--verbose`: enable debug logging
- `--config <path>`: load config file (`.json`, `.toml`, `.yaml`, `.yml`)
- `--once`: perform one blink cycle and exit
- `--status`: print effective config, runtime state, and Blink metrics, then exit
- `--idle-threshold <seconds>`: skip blink while user input occurred within N seconds (`0` = off)
- `--schedule-start <HH:MM>` / `--schedule-end <HH:MM>`: restrict blinking to a daily 24-hour window (overnight windows supported)
- `--schedule-weekdays <days>`: optional weekday mask (`mon,tue`, `weekdays`, or bitmask `1`–`127`)
- `--version`, `-V`: print `insomniac <version>` and exit
- `--help`, `-h`: show help and exit

See [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md) for the full CLI specification and [`crates/insomniac/README.md`](crates/insomniac/README.md) for CLI internals and cursor permission notes.

### Config examples

Insomniac reads a flat key/value subset of JSON, TOML, or YAML (no nested tables). CLI flags override config file settings, which override built-in defaults.

**JSON** (`config.json`):

```json
{
  "interval": 3,
  "dry_run": false,
  "verbose": true,
  "allow_display_sleep": true,
  "schedule_start": "09:00",
  "schedule_end": "17:00",
  "schedule_weekdays": "weekdays"
}
```

**TOML** (`config.toml`):

```toml
interval = 3
dry_run = false
verbose = true
allow_display_sleep = true
```

**YAML** (`config.yaml`):

```yaml
interval: 3
dry_run: false
verbose: true
allow_display_sleep: true
```

## Building from Source / Development

### Toolchain & git hooks setup

Insomniac pins Rust (`1.100.1`), `cargo-tauri` (`2.12.6`), [`hk`](https://hk.jdx.dev/), and project linters in [`mise.toml`](mise.toml) via [mise](https://mise.jdx.dev/):

```bash
brew install mise
mise trust
mise install
mise exec -- hk install --mise   # install pre-commit hooks (or `hk install --global --mise` on Git 2.54+)
```

### Common commands (`mise` tasks)

Run from the repository root:

```bash
mise run check                  # full verification gate (version-check, hk lint, build, test)
mise run lint                   # run all hk linters and format checks
mise run fix                    # auto-fix lint and formatting issues with hk
mise run build                  # build debug workspace binaries
mise run test                   # run workspace tests
mise run clippy                 # run cargo clippy --workspace --all-targets -- -D warnings
mise run menubar-dev            # run the menubar app in development mode
mise run menubar-build          # bundle Insomniac.app and DMG via cargo tauri build
mise run menubar-build-nobundle # compile release menubar binary without bundling
```

Run the CLI during development:

```bash
mise run run -- --help
mise run run -- --version
mise run run -- --dry-run --interval 3
mise exec -- cargo check -p insomniac-menubar
```

### Workspace layout

```text
insomniac/
├── apps/
│   └── menubar/                  # Tauri v2 macOS menubar app (insomniac-menubar)
├── crates/
│   ├── insomniac/                # CLI binary crate
│   └── insomniac-core/           # Shared library (config, engine, blink, mouse, C shim)
├── docs/
│   └── CLI_CONTRACT.md           # CLI behavior specification
├── scripts/
│   ├── version.sh                # Workspace version check/update helper
│   └── setup-github-release-secrets.sh
├── .github/workflows/            # CI and signed release workflows
├── Cargo.toml                    # Rust workspace manifest
├── hk.pkl                        # hk linters, formatters, and pre-commit hook config
└── mise.toml                     # Pinned tools and project tasks
```

Contributions are welcome! See [`CONTRIBUTING.md`](CONTRIBUTING.md) for development guidelines, [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) for community standards, and [`SECURITY.md`](SECURITY.md) for security reporting.

## Maintainer Releases

### Versioning

`Cargo.toml` is the source repository's primary version surface, and `apps/menubar/src-tauri/tauri.conf.json` must match it. Always use [`scripts/version.sh`](scripts/version.sh) rather than editing those files by hand:

```bash
scripts/version.sh current
scripts/version.sh check
scripts/version.sh set 0.1.0
```

`scripts/version.sh set <version>` updates both manifests and refreshes `Cargo.lock`. `mise run check` runs `mise run version-check` locally and in CI.

### Release workflow & secrets

[`.github/workflows/release.yml`](.github/workflows/release.yml) runs automatically when a version bump lands on `main` (re-running `mise run check` before packaging) and also supports manual `workflow_dispatch` runs on `main`. It:

1. Builds the macOS arm64 CLI tarball (`insomniac-darwin-arm64.tar.gz`) and signed/notarized Apple Silicon DMG (`Insomniac-<version>-darwin-arm64.dmg`).
2. Generates `checksums.txt`, keyless-signs a Sigstore Packslip bundle (`packslip.sigstore.json`), and emits GitHub Build Provenance attestations.
3. Publishes all assets directly to a GitHub Release on `ShipWorthyAI/insomniac`.
4. Dispatches [`ShipWorthyAI/homebrew-tap`](https://github.com/ShipWorthyAI/homebrew-tap) directly from the `ShipWorthyAI/insomniac` release to update the Homebrew formula.

Signing, notarization, and tap-dispatch secrets live in the GitHub **`release`** Environment (or selected organization secrets):

- `HOMEBREW_TAP_TOKEN` (write access to `ShipWorthyAI/homebrew-tap`)
- `APPLE_DEVELOPER_ID_CERTIFICATE_BASE64`, `APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD`, `APPLE_KEYCHAIN_PASSWORD`
- `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`
- `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_PRIVATE_KEY_BASE64`

Maintainers can upload these secrets from local signing files placed in the gitignored [`certificates/`](certificates/README.md) directory using:

```bash
scripts/setup-github-release-secrets.sh --env release
```

Packslip releases are signed by `.github/workflows/release.yml` on `main` (signer fingerprint `ps1_fu2xl7gwfjwz4ucqhhpzshptei`). Keep signing from this same workflow path so consumers pinning that fingerprint continue to accept future releases.

## License

Insomniac is licensed under the [MIT License](LICENSE).
