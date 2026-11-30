---
id: TASK-37
title: >-
  Zig: print 'Error: &lt;name&gt;' on runtime cursor failure instead of exiting
  silently
status: Done
assignee: []
created_date: '2026-06-27 21:39'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - bug
  - parity
  - zig
dependencies:
  - TASK-22
  - TASK-32
references:
  - 'zig/src/main.zig:11-15'
  - 'zig/src/main.zig:81-94'
  - 'crates/insomniac/src/main.rs:82-86'
priority: medium
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PARITY FIX (Zig). In zig/src/main.zig the jitter loop uses a bare `const result = try jitter.perform(api, rng, cfg.dry_run);` (line 82); on a CGEventCreateFailed/CursorMoveFailed the error bubbles to main()'s `run(init) catch { process.exit(1); }` (lines 11-15) which prints NOTHING, while Rust prints 'Error: CGEventCreateFailed'/'Error: CursorMoveFailed' (main.rs:83-86) before exiting 1. The underlying identifiers already match (Zig @errorName == Rust MouseError Display), so only the missing print causes the divergence. Wrap the perform() call with a catch that prints 'Error: {s}\n' via @errorName before returning the error (reuse a dedicated runtime-error printer like printSignalError).

DEPENDS ON TASK-22 (the contract decision mandating this print) and TASK-32 (file-contention: both edit main.zig; TASK-32 precedes in the main.zig chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 zig/src/main.zig prints exactly 'Error: <@errorName>\n' to stderr (then exits 1) when jitter.perform fails in the loop, matching Rust's 'Error: <MouseError>'
- [x] #2 A Zig unit test verifies the runtime-error printer writes 'Error: CursorMoveFailed\n' (and 'Error: CGEventCreateFailed\n') to an injected/captured writer
- [x] #3 zig build test passes and zig fmt --check passes
<!-- AC:END -->
