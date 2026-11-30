---
id: TASK-26
title: >-
  Remove unused getMainDisplayBounds / insomniac_cg_main_display_bounds (both
  impls)
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:20'
labels:
  - code-audit
  - optimization
  - zig
  - rust
dependencies: []
references:
  - 'zig/src/mouse.zig:33-36'
  - 'zig/c/insomniac_cg.c:36-42'
  - 'crates/insomniac/src/mouse.rs:78-80'
priority: low
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OPTIMIZATION / DEAD CODE (symmetric in both impls; not a parity issue). mouse.getMainDisplayBounds() (zig/src/mouse.zig:33-36), the C function insomniac_cg_main_display_bounds (zig/c/insomniac_cg.h:27, insomniac_cg.c:36-42), and the Rust get_main_display_bounds (crates/insomniac/src/mouse.rs:78-80) are never called — the jitter path uses getDisplayBoundsAt / get_display_bounds_at (main.zig:74; mouse.rs:55). grep confirms only definition sites, no call sites (the jitter.zig `main_display_bounds` const is an unrelated test fixture). Remove the unused functions from Zig, the C shim, and Rust (or, if intentionally retained, add a comment explaining why). This is the head of the mouse-cluster serialization chain.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 getMainDisplayBounds, insomniac_cg_main_display_bounds, and get_main_display_bounds are removed from Zig, the C shim, and Rust (or a comment justifies retention)
- [x] #2 grep confirms no remaining references to the removed symbols
- [x] #3 zig build test, cargo test, and make compare pass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: zig build test, cargo test (39 passed), make compare (21 checks passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed unused getMainDisplayBounds / insomniac_cg_main_display_bounds / get_main_display_bounds from zig/src/mouse.zig, zig/c/insomniac_cg.{c,h}, and crates/insomniac/src/mouse.rs. Grep confirms no remaining references. Verified with zig build test, cargo test, and make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
