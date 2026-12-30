# Insomniac CLI Behavior Contract

Specification of user-visible CLI behavior for the Insomniac macOS cursor-blink utility.

**Scope:** Observable CLI behavior only (arguments, configuration, stdout/stderr, exit codes, timing, cursor movement). Internal APIs, module layout, and error types are out of scope unless they affect what a user sees.

**Platform:** macOS (Apple Silicon). Cursor movement uses the bounds of the display containing the current cursor position.

---

## 1. Invocation

```text
insomniac [OPTIONS]
```

The program runs until interrupted by `SIGINT` or `SIGTERM`, then shuts down gracefully.

---

## 2. Command-Line Flags

| Flag | Value | Effect |
|------|-------|--------|
| `--help`, `-h` | none | Print help to **stdout** and exit successfully. Do not load config or start the blink loop. |
| `--version`, `-V` | none | Print version (`insomniac <version>`) to **stdout** and exit successfully. Do not load config or start the blink loop. |
| `--interval` | `<minutes>` | Set blink interval in whole minutes (unsigned decimal integer, `1`–`307445734`). |
| `--interval=<minutes>` | embedded | Same as `--interval`. |
| `--dry-run` | none | Enable dry-run mode (log blink without moving the cursor). |
| `--verbose` | none | Enable debug-level logging. |
| `--config` | `<path>` | Load configuration overrides from a file. |
| `--config=<path>` | embedded | Same as `--config`. |
| `--idle-threshold` | `<seconds>` | Skip blink while user input occurred within N seconds (`0` = off). |
| `--idle-threshold=<seconds>` | embedded | Same as `--idle-threshold`. |
| `--schedule-start` | `<HH:MM>` | Daily blink window start (requires `--schedule-end`). |
| `--schedule-start=<HH:MM>` | embedded | Same as `--schedule-start`. |
| `--schedule-end` | `<HH:MM>` | Daily blink window end (requires `--schedule-start`). |
| `--schedule-end=<HH:MM>` | embedded | Same as `--schedule-end`. |
| `--schedule-weekdays` | `<mask>` | Weekday mask: `mon,tue` or `weekdays` (optional). |
| `--schedule-weekdays=<mask>` | embedded | Same as `--schedule-weekdays`. |
| `--once` | none | Perform exactly one blink cycle, then exit successfully. Do not enter the main loop or register signal handlers. |
| `--status` | none | Print effective configuration and runtime state to **stdout**, then exit successfully. Do not start the blink loop. |

### 2.1 Flag parsing rules

- Arguments are processed left to right.
- Repeated value flags (`--interval`, `--config`, `--idle-threshold`, `--schedule-start`, `--schedule-end`, `--schedule-weekdays`) are **last-occurrence-wins**: each later occurrence replaces the previous value (e.g. `--interval 3 --interval 5` yields `5`).
- Repeated boolean flags (`--help`, `-h`, `--version`, `-V`, `--dry-run`, `--verbose`, `--once`, `--status`) are **idempotent**: presence once or multiple times has the same effect.
- Boolean flags (`--help`, `-h`, `--version`, `-V`, `--dry-run`, `--verbose`, `--once`, `--status`) are presence-only; there is no negated form.
- Value flags accept either a separate next argument or an `=<value>` form.
- Any unrecognized argument is a **parse error**.
- Any value flag without a following value (when not using `=`) is a **parse error**.
- **Integer grammar (`--interval`):** Interval values MUST match this lexical grammar (identical to key/value integer values in §3.6):
  - One or more ASCII digits (`0`–`9`) only.
  - No leading sign (`+` or `-`).
  - No underscore or other digit separators.
  - No surrounding whitespace (the value is the raw argument token, or the substring after `=` in `--interval=<minutes>`).
  - An empty value is a **parse error**.
- After a successful lexical match, the value MUST fit in an unsigned 32-bit integer; otherwise it is a **parse error**.
- Violations of the integer grammar (including empty, sign, underscore, or non-digit characters) are CLI **parse errors** with identifier **`InvalidValue`**.
- `--interval` values greater than the maximum allowed interval (§5.1) are a **parse error** (`InvalidValue`).

### 2.2 Help, version, and early-exit precedence

When `--help` or `-h` is present and parsing completes without error, the program prints help and exits **before** loading configuration or entering the main loop—even if other valid flags (including `--version`, `--status`, or `--once`) are also present.

When `--version` or `-V` is present and parsing completes without error (and `--help`/`-h` is not present), the program prints `insomniac <version>\n` to **stdout** and exits **before** loading configuration or entering the main loop—even if other valid flags (including `--status`, `--once`, or an invalid `--config` path) are also present.

When `--status` is present and parsing completes without error, the program prints status (§14) and exits **before** entering the main loop—even if other valid flags are also present (except `--help`/`-h` and `--version`/`-V`, which take precedence per §2.2).

When `--once` is present and parsing completes without error, the program performs a single blink cycle (§11) and exits **before** registering signal handlers or entering the repeating main loop.

---

## 3. Configuration

### 3.1 Effective settings

Settings that control runtime behavior:

| Setting | Type | Default |
|---------|------|---------|
| `interval_minutes` | unsigned integer (minutes) | `3` |
| `dry_run` | boolean | `false` |
| `verbose` | boolean | `false` |
| `allow_display_sleep` | boolean | `true` |
| `idle_threshold_seconds` | unsigned integer (seconds) | `0` (disabled) |
| `schedule_start` | time (`HH:MM`) or omitted | omitted |
| `schedule_end` | time (`HH:MM`) or omitted | omitted |
| `schedule_weekdays` | weekday mask or omitted | omitted (all days) |

`allow_display_sleep` is accepted through the shared config model for the menubar app's keep-awake policy. It has no CLI flag and does not change CLI blink-loop behavior.

### 3.2 Precedence (lowest → highest)

1. **Built-in defaults** (table above).
2. **Config file** overrides (when `--config` is provided).
3. **CLI flag** overrides.

Only settings explicitly provided at each layer override the merged result. Omitted settings leave the current merged value unchanged.

**Example:** `--config cfg.json` sets `dry_run: true`, then `--interval 5` on the CLI yields `interval_minutes=5`, `dry_run=true`, with `verbose` still defaulting to `false` unless set elsewhere.

### 3.3 Config file format detection

Format is determined **only** by file extension (case-sensitive):

| Extension | Format |
|-----------|--------|
| `.json` | JSON |
| `.toml` | TOML-style key/value |
| `.yaml`, `.yml` | YAML-style key/value |

Any other extension is an **unsupported config format** error.

### 3.4 Recognized config keys

Keys are matched case-insensitively where noted.

| Key aliases | Setting | Value type |
|-------------|---------|------------|
| `interval`, `interval_minutes` | `interval_minutes` | unsigned integer |
| `dry_run`, `dry-run` | `dry_run` | boolean |
| `verbose` | `verbose` | boolean |
| `allow_display_sleep`, `allow-display-sleep` | `allow_display_sleep` | boolean |
| `idle_threshold`, `idle_threshold_seconds` | `idle_threshold_seconds` | unsigned integer |
| `schedule_start` | `schedule_start` | time (`HH:MM`, 24h) |
| `schedule_end` | `schedule_end` | time (`HH:MM`, 24h) |
| `schedule_weekdays` | `schedule_weekdays` | weekday mask (`mon,tue`, `weekdays`, or `1`–`127`) |

JSON objects may use the field names in the table above that contain underscores, plus `interval`. If both `interval` and `interval_minutes` are present, **`interval_minutes` wins** (it is applied after `interval` during merge).

For TOML-style and YAML-style key/value files, duplicate keys follow **positional last-line-wins**: each later line for the same key replaces the earlier value as lines are processed top to bottom (e.g. `interval = 3` followed by `interval = 5` yields `5`). This matches the JSON rule that the later `interval_minutes` assignment wins when both `interval` and `interval_minutes` appear.

### 3.5 JSON config

- A single JSON object (not an array or scalar at the root).
- Only the recognized fields above are read; additional fields are a **config parse error** (`UnknownField`).
- Malformed JSON (invalid syntax, wrong root type, or values that cannot be decoded into the expected types) is a **config parse error** (`JsonParse`).

### 3.6 TOML-style and YAML-style key/value config

These are **line-oriented flat key/value** files, not full TOML or YAML document parsers.

**Line handling:**

- Trim leading/trailing whitespace and carriage returns on each line.
- Skip empty lines.
- Skip lines whose first non-whitespace character is `#`.
- Skip lines that start with `---` (YAML document separator).
- Strip inline comments: content after the first `#` or `;` on the line is removed, then the line is trimmed again. If nothing remains, skip the line.

**Key/value parsing:**

- TOML-style (`.toml`): separator is `=`.
- YAML-style (`.yaml`, `.yml`): separator is `:`.
- Key and value are trimmed of surrounding whitespace.
- Surrounding single or double quotes on the value are removed.

**Boolean values** (case-insensitive): `true`, `yes`, `on` → true; `false`, `no`, `off` → false.

**Integer values** (for `interval` / `interval_minutes` keys): MUST use the same lexical grammar as `--interval` in §2.1:

- One or more ASCII digits (`0`–`9`) only.
- No leading sign (`+` or `-`).
- No underscore or other digit separators.
- No surrounding whitespace after key/value trimming and quote removal (see above).
- An empty value is a **config parse error**.

Violations of this grammar in TOML/YAML key/value text are **config parse errors** with identifier **`InvalidNumber`**.

**Strictness:**

- A non-empty, non-comment line that lacks the expected separator (`=` for TOML-style, `:` for YAML-style) is a **config parse error** (`MalformedConfigLine`).
- Unrecognized keys are a **config parse error** (`UnknownConfigKey`). The error output MUST include the offending key name (e.g. `Error: UnknownConfigKey: intervall`).

---

## 4. Help Text

On `--help` / `-h`, or after a CLI parse error (see §6), print the following content. Line breaks and wording MUST match; minor trailing whitespace differences are acceptable.

```text
insomniac - macOS cursor blink to keep the machine awake

Usage:
  insomniac --interval 3 --dry-run --verbose
  insomniac --config config.json

Options:
  --interval <minutes>   Interval between blinks (default: 3)
  --dry-run              Log actions without moving the cursor
  --verbose              Enable debug logging
  --config <path>        Load config file (json, toml, yaml)
  --idle-threshold <sec> Skip blink while user active within N seconds (0=off)
  --schedule-start <HH:MM> Daily blink window start (requires --schedule-end)
  --schedule-end <HH:MM>   Daily blink window end (requires --schedule-start)
  --schedule-weekdays <d>  Weekday mask: mon,tue or weekdays (optional)
  --once                 Perform one blink cycle and exit
  --status               Print effective config and runtime state, then exit
  --version, -V          Show version
  --help, -h             Show this help

```

- Successful `--help`: write help to **stdout**.
- CLI parse error: write help to **stderr** (after the error line).

---

## 5. Validation

After merging defaults, config file, and CLI overrides:

- `interval_minutes` MUST NOT be `0`. Zero is an **invalid interval** error.
- `interval_minutes` MUST NOT exceed the maximum allowed interval. Values above the maximum are an **invalid interval** error when they reach validation via config merge (e.g. `interval: 0` in config, or a value within the unsigned 32-bit range but above the maximum).

### 5.1 Maximum interval

The maximum allowed `interval_minutes` is **`307445734`** (the largest whole-minute value whose conversion to nanoseconds fits in an unsigned 64-bit integer: `interval_minutes × 60 × 10^9`).

Invalid-interval error output SHOULD include a user-readable range hint, e.g. `Error: InvalidInterval: interval must be between 1 and 307445734 minutes`.

---

## 6. Errors and Exit Behavior

### 6.1 Exit codes

| Outcome | Exit code |
|---------|-----------|
| Normal completion (help or version requested, `--once`, `--status`, or graceful shutdown after signal) | `0` |
| Any error (parse, config, validation, I/O, platform) | non-zero (`1` recommended) |

### 6.2 CLI parse errors

On CLI parse failure, before exiting:

1. Write to **stderr**: `Error: <ErrorName>\n` where `<ErrorName>` is the error identifier.
2. Print the help text (§4) to **stderr**.

Recognized CLI parse error identifiers:

| Identifier | Condition |
|------------|-----------|
| `UnknownArgument` | Unrecognized flag or positional argument |
| `MissingValue` | A value flag (`--interval`, `--config`, `--idle-threshold`, `--schedule-start`, `--schedule-end`, `--schedule-weekdays`) without a value |
| `InvalidValue` | `--interval` value is not a valid unsigned integer |

### 6.3 Config and runtime errors

Config load failures, validation failures, and runtime errors (e.g. unreadable config path, cursor API failure) MUST exit non-zero. The contract does not require help text on these errors.

Before exiting non-zero, each failure MUST write a single line to **stderr**: `Error: <ErrorName>\n` where `<ErrorName>` is the error identifier (see tables below). No additional error text is required.

**Runtime cursor API failures** (during the blink loop) MUST use this format. Recognized identifiers:

| Identifier | Condition |
|------------|-----------|
| `CGEventCreateFailed` | CoreGraphics event creation failed on the cursor **read** path (`CGEventCreate` returned null) |
| `CursorMoveFailed` | CoreGraphics cursor move/post failed |

Recognized config-related error identifiers:

| Identifier | Condition |
|------------|-----------|
| `UnknownConfigFormat` | Config path extension is not `.json`, `.toml`, `.yaml`, or `.yml` |
| `InvalidInterval` | Merged `interval_minutes` is `0` or exceeds `307445734` |
| `InvalidNumber` | A recognized key in TOML/YAML key/value config has a non-integer value |
| `InvalidBoolean` | A recognized boolean key (`dry_run`, `verbose`, or `allow_display_sleep`) in TOML/YAML key/value config has an unrecognized value |
| `MalformedConfigLine` | A non-empty, non-comment TOML/YAML-style line lacks the expected separator |
| `UnknownConfigKey` | A TOML/YAML-style line uses an unrecognized key (error output includes the key name) |
| `UnknownField` | JSON object contains an unrecognized field |
| `JsonParse` | Malformed JSON syntax, wrong root type, or a value that cannot be decoded into the expected type |
| `Io` | Config file I/O failure (unreadable or missing path with a valid extension) |

---

## 7. Edge Cases

This section defines behavior for inputs that are ambiguous or invalid.

### 7.1 Invalid intervals

| Input | Result |
|-------|--------|
| `--interval 0` | **Invalid interval** after merge (`InvalidInterval`) |
| `interval: 0` in config | **Invalid interval** after merge |
| `--interval 307445735` | CLI **parse error** (`InvalidValue`) — exceeds maximum |
| `interval: 307445735` in config | **Invalid interval** after merge (`InvalidInterval`) |
| `--interval abc` | CLI **parse error** (`InvalidValue`) |
| `--interval -1` | CLI **parse error** (`InvalidValue`) — leading sign is not accepted |
| `--interval +5` | CLI **parse error** (`InvalidValue`) — leading sign is not accepted |
| `--interval 1_000` | CLI **parse error** (`InvalidValue`) — underscore digit separators are not accepted |
| `--interval 1__0` | CLI **parse error** (`InvalidValue`) — underscore digit separators are not accepted |
| `--interval 1.5` | CLI **parse error** (`InvalidValue`) — fractional values are not accepted |
| `interval: 1_000` in TOML/YAML key/value config | **Config parse error** (`InvalidNumber`) — underscore digit separators are not accepted |
| `interval: +5` in TOML/YAML key/value config | **Config parse error** (`InvalidNumber`) — leading sign is not accepted |
| `interval: 1__0` in TOML/YAML key/value config | **Config parse error** (`InvalidNumber`) — underscore digit separators are not accepted |
| `"interval": 1_000` in JSON config | **Config parse error** (`JsonParse`) — invalid JSON syntax |
| `"interval": 1.5` in JSON config | **Config parse error** (`JsonParse`) — value cannot be decoded as unsigned integer |
| `"interval": "five"` in JSON config | **Config parse error** (`JsonParse`) — value cannot be decoded as unsigned integer |
| `--interval 307445734` | Accepted (maximum allowed) |
| Omitted interval | Defaults to `3` |

### 7.2 Unknown config keys

| Format | Unknown key present | Result |
|--------|---------------------|--------|
| JSON | e.g. `"foo": 1` | **Config parse error** (`UnknownField`) |
| TOML/YAML key/value | e.g. `foo = 1` | **Config parse error** (`UnknownConfigKey`; error output includes `foo`) |
| TOML/YAML key/value | Typo on recognized key, e.g. `intervall: 5` | **Config parse error** (`UnknownConfigKey`; error output includes `intervall`) |

### 7.3 Malformed config lines (TOML/YAML key/value)

| Line | Result |
|------|--------|
| `not_a_key_value_line` (no `=` or `:`) | **Config parse error** (`MalformedConfigLine`) |
| `# comment only` | Skipped (comment) |
| `interval: 5 # inline comment` | Parsed as `interval = 5` |
| `interval =` (empty value) | **Invalid number** (`InvalidNumber`) when the key is recognized |
| `dry_run = maybe` | **Invalid boolean** (`InvalidBoolean`) |
| `interval: five` | **Invalid number** (`InvalidNumber`) |

### 7.4 Unsupported config formats

| Config path | Result |
|-------------|--------|
| `config.txt` | **Unsupported config format** (`UnknownConfigFormat`) |
| `config.JSON` (wrong case) | **Unsupported config format** — extension matching is case-sensitive |
| Valid extension but file missing | Non-zero exit; **stderr** `Error: Io\n` |
| Valid extension but file unreadable (e.g. permission denied, path is a directory) | Non-zero exit; **stderr** `Error: Io\n` |
| Malformed JSON (invalid syntax, wrong root type) | Non-zero exit; **stderr** `Error: JsonParse\n` |

---

## 8. Dry-Run Behavior

When `dry_run` is `true`:

- The program MUST compute the blink offset and clamped target position exactly as in live mode.
- The cursor MUST **not** move (no calls that change the on-screen cursor position).
- Each blink cycle logs at INFO level: `Dry run: would blink cursor by (<dx>,<dy>) px` where `<dx>` and `<dy>` are the computed pixel offsets (signed integers).

When `dry_run` is `false`:

- The cursor moves to the clamped target, then **back to the original position** (two moves per blink).
- Each blink cycle logs at INFO level: `Blinked cursor by (<dx>,<dy>) px`.

Dry-run does not change the sleep interval or signal handling.

---

## 9. Logging

All log output goes to **stderr**. A line that can't be written, for example to a pipe that nobody reads any more, is dropped, and the session goes on until a signal stops it (§10).

### 9.1 Levels

| Level | When emitted |
|-------|----------------|
| `ERROR` | Error-level messages (reserved; startup path uses INFO) |
| `INFO` | Normal operational messages (always on unless only ERROR-only mode—current behavior uses INFO as the default floor) |
| `DEBUG` | Detailed diagnostics; emitted only when `verbose` is `true` |

When `verbose` is `false`, DEBUG messages MUST NOT appear. When `verbose` is `true`, DEBUG, INFO, and ERROR messages MUST appear.

### 9.2 Message format

Each line:

```text
<LEVEL> <message>\n
```

The implementation MAY prefix the level with ANSI color codes when writing to a terminal:

- ERROR: red (`\x1b[31m`)
- INFO: green (`\x1b[32m`)
- DEBUG: cyan (`\x1b[36m`)
- Reset after level: `\x1b[0m`

Example with color: `\x1b[32mINFO\x1b[0m Starting insomniac ...`

### 9.3 Required messages

| When | Level | Message pattern |
|------|-------|-----------------|
| After validation, before main loop | INFO | `Starting insomniac (interval=<n>m dry_run=<bool> verbose=<bool>)` — `<bool>` is `true` or `false` |
| After each blink (live) | INFO | `Blinked cursor by (<dx>,<dy>) px` |
| After each blink (dry-run) | INFO | `Dry run: would blink cursor by (<dx>,<dy>) px` |
| After each blink, verbose only | DEBUG | `Cursor from (<ox>,<oy>) to (<tx>,<ty>)` — coordinates with two decimal places |
| After signal shutdown | INFO | `Shutting down.` |

---

## 10. Signal Handling

- Register handlers for `SIGINT` (Ctrl+C) and `SIGTERM`.
- On either signal, stop requesting new blink cycles and exit the main loop cleanly.
- Sleep between blinks MUST be interruptible: a signal SHOULD end it within a second, so that shutdown is responsive.
- After the loop ends, emit the shutdown INFO log (§9.3) and exit `0`.
- Do not leave the cursor displaced from its original pre-blink position on shutdown (each live blink already restores position).

---

## 11. Cursor Blink Semantics

### 11.1 Offset generation

Each blink cycle independently samples:

- `dx`: magnitude uniformly from `{1, 2}` pixels, sign chosen uniformly (positive or negative).
- `dy`: magnitude uniformly from `{1, 2}` pixels, sign chosen uniformly.

Thus `|dx|` and `|dy|` are each in `1..=2`, and neither axis offset is zero.

### 11.2 Position update

1. Read the current cursor position `(ox, oy)` in global coordinates.
2. Compute raw target `(ox + dx, oy + dy)` in global coordinates.
3. Clamp the target to the **active display** bounds in global coordinates (see §11.3).
4. If not dry-run: convert the clamped target and the restore point `(ox, oy)` from global to **display-local** coordinates (subtract the active display origin), then move to the local clamped target, then move back to the local restore point.

`CGDisplayMoveCursorToPoint` expects display-local coordinates (origin = upper-left of the chosen display). Global clamping alone is insufficient on secondary displays whose origin is not `(0, 0)`.

### 11.3 Active display bounds

Bounds are the rectangle of the display containing the current cursor position, in global coordinates:

- `min_x`, `min_y` from the display origin.
- `max_x = origin.x + width - 1`
- `max_y = origin.y + height - 1`

Clamp each axis into `[min, max]`.

Before calling the platform cursor-move API, subtract the active display origin `(min_x, min_y)` from global coordinates to obtain display-local coordinates for the move.

### 11.4 Timing

- Convert `interval_minutes` to nanoseconds: `interval_minutes × 60 × 10^9`.
- Perform the **first blink immediately** upon entering the main loop (no initial sleep).
- After each blink (and its logs), sleep for the full interval before the next blink, unless a stop signal is received.

---

## 12. Reference Config Examples

These examples MUST parse successfully and produce the stated effective settings when no CLI overrides are present.

**JSON** (`config.json`):

```json
{
  "interval": 3,
  "dry_run": false,
  "verbose": true,
  "allow_display_sleep": true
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

---

## 13. Once Mode

When `--once` is set:

1. Merge configuration (§3) and validate (§5) as in normal mode.
2. Emit the startup INFO log (§9.3) with `once=true` appended in parentheses, e.g. `Starting insomniac (interval=3m dry_run=false verbose=false once=true)`.
3. Perform exactly **one** blink cycle (§11) immediately.
4. Emit the per-blink INFO log (§9.3) for that cycle.
5. Exit `0` without registering signal handlers and without sleeping for the interval.

`--once` with `--dry-run` follows dry-run semantics (§8) for the single cycle.

Schedule window (§15) and idle gating (§16) apply only to the repeating main loop (§11.4), not to `--once`. A once invocation always performs its single cycle when validation succeeds, even if a schedule or idle threshold is configured.

---

## 14. Status Output

When `--status` is set:

1. Merge configuration (§3) and validate (§5).
2. Print one key/value line per field to **stdout**, in this order:

```text
running: <bool>
interval_minutes: <n>
dry_run: <bool>
verbose: <bool>
```

3. When another insomniac instance is running and publishes runtime state (see implementation), append:

```text
next_blink_in: <minutes>:<seconds>
```

where `<minutes>` and `<seconds>` are zero-padded decimal integers (e.g. `next_blink_in: 2:05`).

4. Append Blink usage metrics from `~/Library/Application Support/insomniac/metrics.json`:

```text
total_blinks: <n>
sessions: <n>
avg_blinks_per_session: <n.nn>
```

`avg_blinks_per_session` is formatted with exactly two digits after the decimal point. When the metrics file is missing or unreadable, all three metric lines are still printed with zero values.

5. Runtime state is a single-instance status file shared by the CLI and menubar app at `~/Library/Application Support/insomniac/status.json`; if both are run at the same time, `--status` reports whichever instance most recently wrote that file.

6. Blink usage metrics are stored separately in `~/Library/Application Support/insomniac/metrics.json`. Schema version `1` contains `schema_version`, `total_blinks`, and `session_count`; readers ignore unknown fields, default a missing schema version to the current version, and writers replace the file atomically with a temporary-file rename. The menubar engine and CLI blink runs both contribute to this file. A validated CLI invocation that starts blink work counts one session, including `--once` and `--dry-run`; only live cursor moves increment `total_blinks`, so dry-run blink events are excluded from the all-time blink total. Metrics writes are not cross-process locked or merged, so simultaneous writers are last-writer-wins.

7. Exit `0` without starting the blink loop.

When no other instance is running, `running: false` and `next_blink_in` is omitted.

---

## 15. Schedule Window

Optional daily schedule restricts blink cycles to configured hours (and optionally weekdays). Applies to the CLI main loop and menubar engine.

- `schedule_start` and `schedule_end` must both be set or both omitted (`HH:MM`, 24-hour, zero-padded).
- `schedule_weekdays` is optional; when omitted or empty, all days are allowed.
- Outside the window, the engine does not blink (it polls once per minute until the window opens or stop is requested).
- Overnight windows are supported when `schedule_start` is later than `schedule_end` (e.g. `22:00`–`06:00`).

CLI flags: `--schedule-start`, `--schedule-end`, `--schedule-weekdays` (same semantics as config keys).

---

## 16. Idle Gating

When `idle_threshold_seconds` is greater than `0`, the main loop skips blink cycles while user input occurred within the threshold. The engine polls once per second until the user is idle long enough or stop is requested.

- `0` disables idle gating (default).
- CLI flag: `--idle-threshold <seconds>` (same semantics as config keys `idle_threshold` / `idle_threshold_seconds`).

Idle gating does not apply to `--once` (§13).

When both idle gating and schedule window block a cycle, idle gating takes precedence for polling: the engine re-checks every second while the user is within the idle threshold, then every minute if still outside the schedule window.

---

## 17. Contract Compliance

The CLI satisfies this contract when:

1. All flags, precedence rules, and defaults in §2–§3 match.
2. Help text and error surfaces in §4 and §6 match.
3. Edge cases in §7 match (including strict rejection of unknown keys and separator-less lines).
4. Dry-run, logging, signal, and blink semantics in §8–§11 match.
5. Once and status behavior in §13–§14 match.
6. Schedule window behavior in §15 matches.
7. Idle gating behavior in §16 matches.
8. No additional flags or config keys are required beyond those defined here.
