---
id: TASK-51
title: >-
  Zig: reject a quoted-string JSON interval (parity bug — Zig coerces "5" and
  runs)
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - bug
  - parity
  - zig
dependencies: []
references:
  - 'zig/src/config.zig:104-121'
  - 'crates/insomniac/src/config.rs:158-183'
  - tools/comparison/compare.sh
priority: medium
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PARITY BUG (Zig). A JSON config with a quoted-numeric interval, e.g. {"interval": "5"}, diverges BEHAVIORALLY (not just by error label). Zig's std.json.parseFromSlice(JsonConfig, ...) into the `?u32` field (zig/src/config.zig:104-121) COERCES the string "5" to 5, so the config loads and the program ENTERS the jitter loop and runs. Rust's strict serde JsonConfig (crates/insomniac/src/config.rs:158-183, deny_unknown_fields, interval: Option<u32>) treats a string for a u32 field as a deserialize error -> ConfigError::JsonParse -> exits 1 before the loop.

VERIFIED: `insomniac --dry-run --config <{"interval":"5"}>` -> Zig prints "Starting insomniac (interval=5m ...)" and loops (exit 0 on SIGTERM); Rust prints "Error: JsonParse" and exits 1. Same file: one runs forever, the other refuses.

FIX (Zig side, to match Rust's reject): make the JSON loader reject a string for a numeric field — e.g. parse into std.json.Value and require interval/interval_minutes to be .integer (not .string), or otherwise disable implicit string->number coercion — surfacing a config parse error (exit 1) for quoted-numeric intervals. Bare numeric {"interval": 42} must still load and run unchanged in both impls. NOTE: per CLI_CONTRACT §6.3 the JSON error IDENTIFIER may stay implementation-defined; this task is about the BEHAVIOR (reject vs run), not matching the exact identifier string. This task also edits compare.sh + adds a fixture (shared file — see dependency chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `./zig/zig-out/bin/insomniac --dry-run --config <fixture {"interval":"5"}>` exits non-zero with an `Error:` line and does NOT print 'Starting insomniac'
- [ ] #2 Bare {"interval":42} still loads and runs in both impls (unchanged)
- [ ] #3 A new Zig test covers the quoted-string rejection; a new compare.sh scenario asserts both impls exit non-zero for a quoted-numeric JSON interval (fixture added under tools/comparison/fixtures/)
- [ ] #4 `make check` and `make compare` pass
<!-- AC:END -->
