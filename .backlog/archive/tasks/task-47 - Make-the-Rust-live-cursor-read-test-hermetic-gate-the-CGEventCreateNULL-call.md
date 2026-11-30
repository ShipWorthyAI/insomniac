---
id: TASK-47
title: >-
  Make the Rust live cursor-read test hermetic (gate the CGEventCreate(NULL)
  call)
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - ci
  - rust
dependencies: []
references:
  - 'crates/insomniac/src/mouse.rs:179-184'
  - .github/workflows/ci.yml
priority: medium
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CI ROBUSTNESS (Rust). Round 1 (TASK-34) converged the Rust cursor READ onto the shared C shim (insomniac_cg_event_create -> CGEventCreate(NULL)). The unit test `cursor_read_uses_null_source_c_shim` at crates/insomniac/src/mouse.rs:179-184 calls the LIVE get_cursor_position() and asserts via `.expect("NULL-source shim read")` with NO #[ignore] and no env gate, so it runs under `cargo test` -> `make rust-test` -> `make check` (the CI gate in .github/workflows/ci.yml on macos-latest). On a headless / no-window-server runner, CGEventCreate(NULL) returns NULL, get_cursor_position() returns Err(CGEventCreateFailed) (mouse.rs:92-94), and `.expect()` panics -> red CI. It is the ONLY test in either suite that touches a live OS GUI API (the Zig mouse suite is fully hermetic), so it is an asymmetric integration test masquerading as a unit test; it passes today only because GitHub macos-latest has a GUI session.

FIX: make the default suite hermetic without losing the documented parity fact (reads use the shared shim, not core-graphics CGEventSource): tolerate the NULL/Err case (match on get_cursor_position(): Ok => assert finite; Err => treated as "no window server"), OR add #[ignore] (run on demand), OR env-gate it. Keep the parity note in the test's doc comment.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 cursor_read_uses_null_source_c_shim no longer panics when CGEventCreate(NULL) returns NULL (the live call is gated/ignored, or its Err is tolerated)
- [ ] #2 No test in the default `cargo test` run calls a live OS GUI API unconditionally
- [ ] #3 `mise exec -- cargo test` and `make check` still pass on this dev machine
<!-- AC:END -->
