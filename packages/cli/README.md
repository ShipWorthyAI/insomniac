# insomniac

The `insomniac` command, written in [Blood](https://blood-lang.org/). [`docs/CLI_CONTRACT.md`](../../docs/CLI_CONTRACT.md) specifies everything a user can see it do.

## Build and run

From the repository root:

```bash
mise run build                          # target/release/insomniac
mise run test                           # tests for the core, the command and the menubar app
mise run run -- --help
mise run run -- --dry-run --interval 3
```

These also work on Linux, except that there is no cursor to read there, so a session ends with `CGEventCreateFailed`.

To check the built command on a Mac, with a temporary home:

```bash
mise run cli-verify
```

This moves the cursor by a pixel or two and puts it back, so leave the mouse alone while it runs.

## Layout

| File | Responsibility |
|------|----------------|
| `src/command.blood` | Arguments and help text |
| `src/log.blood` | Leveled, coloured log on standard error |
| `src/main.blood` | Entry point, the blink loop, signals and `--status` |

The rest is in the core, [`packages/core`](../core/), which the menubar app uses too:

| File | Responsibility |
|------|----------------|
| `src/config.blood` | Defaults, config files (JSON, TOML, YAML) and validation |
| `src/schedule.blood` | Which hours and weekdays allow a blink |
| `src/engine.blood` | One blink, and when the next one is |
| `src/desktop.blood` | The cursor, the displays and idle time, from CoreGraphics |
| `src/metrics.blood` | Blink counts in `metrics.json` |
| `src/running.blood` | The running session in `status.json` |

Tests are in the `test/` folder of each package, in `*_tests.blood` files. `packages/core/test/fakes_tests.blood` has the cursor, files and clock in memory that they run on.

## macOS permissions

The command must run in a graphical login session. Insomniac moves the cursor with `CGDisplayMoveCursorToPoint` and never posts clicks or keystrokes. On current macOS versions this typically works **without** granting **Accessibility**, and no prompt is expected for the command or the menubar app.

If the cursor doesn't move, the command ends with `CursorMoveFailed`, or the app's menu keeps saying "Couldn't blink", check **System Settings → Privacy & Security → Accessibility** and **Input Monitoring**, and allow your terminal (for the command) or **Insomniac** (for the app). Behavior varies by macOS version.
