---
id: TASK-45
title: >-
  Fix CGDisplayMoveCursorToPoint to use display-local coordinates
  (multi-display)
status: Done
assignee: []
created_date: '2026-06-27 21:40'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - bug
  - robustness
  - zig
  - rust
dependencies:
  - TASK-34
  - TASK-25
  - TASK-33
references:
  - 'zig/c/insomniac_cg.c:30-34'
  - 'crates/insomniac/src/mouse.rs:70-76'
  - 'docs/CLI_CONTRACT.md:340-356'
priority: medium
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROBUSTNESS / FUNCTIONAL BUG (symmetric in BOTH impls — NOT a parity divergence; keep as ONE task to avoid opening a Zig/Rust divergence window). Both impls pass the GLOBAL clamped target straight to CGDisplayMoveCursorToPoint (zig/c/insomniac_cg.c:30-34; crates/insomniac/src/mouse.rs:70-76), but that Apple API expects a point in LOCAL display space (origin = upper-left of the chosen display). On the main display (origin 0,0) global==local so it works; on a secondary display with non-zero origin, the global target (and the move-back to the original point) is interpreted as a local coordinate far beyond the display, mis-positioning the cursor and parking it at the display edge instead of nudging +/-1-2px. The mock-only secondary-display tests (jitter.zig:189-213, jitter.rs:244-266) assert clamp math only and give false confidence.

FIX symmetrically: subtract the selected display's origin from the target (and the restore/original point) before the move, in both the C shim and mouse.rs. Verify on REAL multi-monitor hardware (note the result in the PR).

DEPENDS ON TASK-34 (mouse-cluster chain: mouse.*/C shim), TASK-25 (jitter.zig test-file contention), and TASK-33 (jitter.rs test-file contention).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both the C shim and Rust mouse.rs convert the global clamped target (and the move-back/original point) to display-local coordinates by subtracting the selected display's origin before calling CGDisplayMoveCursorToPoint
- [x] #2 An origin-aware test (not just clamp-bounds) covers a secondary display with non-zero origin in both impls, asserting the local coordinate passed to the move equals target_global - display_origin
- [x] #3 CLI_CONTRACT.md §11.2/§11.3 are updated to describe global-bounds clamping followed by display-local move conversion
- [x] #4 Behavior verified on real multi-monitor hardware (note result in the PR); zig build test, cargo test, and make compare pass
<!-- AC:END -->
