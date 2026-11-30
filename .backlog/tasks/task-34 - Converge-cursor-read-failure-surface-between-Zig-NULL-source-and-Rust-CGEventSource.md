---
id: TASK-34
title: >-
  Converge cursor-read failure surface between Zig (NULL source) and Rust
  (CGEventSource)
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:41'
labels:
  - code-audit
  - parity
  - zig
  - rust
dependencies:
  - TASK-26
references:
  - 'zig/c/insomniac_cg.c:17-19'
  - 'crates/insomniac/src/mouse.rs:59-68'
priority: low
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PARITY (edge-case, low). Zig reads the cursor via CGEventCreate(NULL) (zig/c/insomniac_cg.c:17-19) — a single fallible call — while Rust does CGEventSource::new(CombinedSessionState) then CGEvent::new(source) (crates/insomniac/src/mouse.rs:59-68), both folded into CGEventCreateFailed. In restricted contexts where building an explicit source state fails but a NULL-source CGEventCreate still returns a valid event, Rust reports CGEventCreateFailed and aborts while Zig keeps jittering — a genuine success/failure divergence for the same environment. Pick ONE canonical read path and mirror it in both (simplest: change Rust to read position through a NULL-source CGEventCreate FFI to match Zig; alternatively change the C shim to create a CGEventSource like Rust).

Part of the mouse-cluster serialization chain. DEPENDS ON TASK-26 (file-contention: both edit mouse.* / the C shim).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both implementations use the same cursor-read path so they share identical success/failure conditions (either both NULL-source or both explicit-source)
- [x] #2 A unit test (mock or FFI-level) documents the chosen read path in the changed impl; existing cursor tests still pass
- [x] #3 cargo test, zig build test, and make compare all pass; jitter behavior unchanged in a normal GUI session
<!-- AC:END -->



## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Rust get_cursor_position now calls shared insomniac_cg C shim (CGEventCreate(NULL)), matching Zig. Added build.rs to link shim, cursor_read_uses_null_source_c_shim test. Verified cargo test, zig build test, make compare.
<!-- SECTION:NOTES:END -->
