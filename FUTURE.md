# FUTURE

Ideas for future enhancements to Insomniac.

## Features
- Support multiple blink modes: tiny nudge, smooth loop, random drift.
- Add a `--no-return` mode to skip moving back to the original point.
- Add configurable blink magnitude and axis bias.
- Support multiple monitors and pick the active display or all displays.
- Extend Blink metrics beyond the current baseline, such as first/last Blink timestamps or per-day counts.
- Add config reload on SIGHUP for live updates.
- Add a `--log-file` option and structured JSON logging.
- Add a `--quiet` mode that suppresses info logs.
- Add a `--seed` option for reproducible blink patterns (useful in tests).

## Shipped / historical
- Tray/menu bar app wrapper with start/stop controls.
- Signed and notarized macOS `.app` / `.dmg` release bundle for Apple Silicon.
- Daily schedule windows via `schedule_start`, `schedule_end`, and `schedule_weekdays`.
- `--once` mode for one blink cycle.
- Idle user detection via `--idle-threshold`.
- Homebrew formula and install instructions.

## Metrics baseline

Current Blink usage metrics are persisted at `~/Library/Application Support/insomniac/metrics.json` with schema version `1`:

```json
{
  "schema_version": 1,
  "total_blinks": 0,
  "session_count": 0
}
```

The tray `Usage` submenu displays `Session Blinks`, `All-time Blinks`, and `Average per session`; `insomniac --status` prints `total_blinks`, `sessions`, and `avg_blinks_per_session`. The schema is intentionally extensible: readers ignore unknown fields, default a missing `schema_version` to the current version, and save via an atomic temporary-file rename. There is no cross-process metrics lock or merge; simultaneous writers may overwrite one another, with the last saved document winning.

## Safety and UX
- Add a dry-run startup banner that explains what would happen.
- Add an explicit confirmation prompt for first run unless `--yes` is provided.
- Add a max cursor displacement guard to avoid edge pinning.

## Packaging
- Add CI matrix for multiple macOS runner versions and Rust toolchains.
