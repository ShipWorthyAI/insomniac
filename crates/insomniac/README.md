# insomniac (Rust)

Rust CLI for the Insomniac macOS cursor-blink utility.

The user-visible CLI contract lives at [`docs/CLI_CONTRACT.md`](../../docs/CLI_CONTRACT.md). Core logic (config, blink, logging, mouse) is in the sibling [`insomniac-core`](../insomniac-core/) crate.

## Build and run

From the repository root:

```bash
mise exec -- cargo build
mise exec -- cargo test
mise exec -- cargo run -p insomniac -- --help
mise exec -- cargo run -p insomniac -- --version
mise exec -- cargo run -p insomniac -- --dry-run --interval 3
```

Or via mise tasks (see [`mise.toml`](../../mise.toml)):

```bash
mise run build
mise run test
mise run run -- --help
```

## macOS cursor APIs

Cursor reads and moves both route through the **`insomniac_cg` C shim** in [`../insomniac-core/csrc/`](../insomniac-core/csrc/):

- **Read:** `insomniac_cg_event_create` → `CGEventCreate(NULL)`
- **Move:** `insomniac_cg_display_move_cursor` → display-local conversion + `CGDisplayMoveCursorToPoint`
- **Bounds:** `core-graphics` (`CGGetDisplaysWithPoint` / `CGDisplayBounds`) for multi-display clamping

The shim is compiled into `insomniac-core` via `build.rs` and linked statically. See [`../insomniac-core/csrc/insomniac_cg.c`](../insomniac-core/csrc/insomniac_cg.c).

### macOS permissions

The process must run in an interactive graphical session. Insomniac uses **cursor warping** (`CGDisplayMoveCursorToPoint`), not synthetic click events. On current macOS versions this typically works **without** granting **Accessibility** — no prompt is expected for the CLI or menubar app under normal conditions.

If cursor moves fail silently or the engine reports `CursorMoveFailed`, check **System Settings → Privacy & Security → Accessibility** and **Input Monitoring** and ensure Terminal (for CLI dev runs) or **Insomniac** (for the bundled `.app`) is allowed. Behavior varies by macOS version; treat permission prompts as environment-specific rather than guaranteed.

Opt-in live verification (nudges the cursor 1 px and restores it):

```bash
INSOMNIAC_LIVE_CURSOR=1 mise exec -- cargo test -p insomniac-core cursor_move_uses_c_shim -- --nocapture
```

## Module layout

| Module          | Responsibility                                      |
|-----------------|-----------------------------------------------------|
| `cli`           | Argument parsing, version flag, and help text       |
| `signal`        | `SIGINT` / `SIGTERM` graceful shutdown              |
| `usage_metrics` | CLI session/blink metric reporting helpers          |
| `main`          | Entry point, config merge, blink loop               |

Shared modules live in `insomniac-core`:

| Module           | Responsibility                                      |
|------------------|-----------------------------------------------------|
| `config`         | Defaults, file loading (JSON/TOML/YAML), validation |
| `blink`          | Offset generation, bounds clamping, perform cycle   |
| `mouse`          | macOS Core Graphics cursor APIs                     |
| `log`            | Colored stderr logging with verbose gating          |
| `engine`         | Controllable blink loop and event callbacks         |
| `metrics`        | Versioned Blink usage metrics persistence           |
| `runtime_status` | Single-instance status file shared with the menubar |
| `schedule`       | Daily and weekday blink window evaluation           |
| `idle`           | User input idle threshold detection                 |
