---
id: TASK-48
title: >-
  Zig: route global→display-local conversion through the tested helper on the
  production move path
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - test
  - zig
dependencies: []
references:
  - 'zig/src/mouse.zig:34-38'
  - 'zig/c/insomniac_cg.c:31-40'
  - 'crates/insomniac/src/mouse.rs:111-125'
priority: medium
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP / STRUCTURE (Zig). The contract (§11.2/§11.3) requires "clamp to display bounds, then convert to display-local before the move." On the Zig production path, moveCursorTo (zig/src/mouse.zig:34-38) passes GLOBAL coordinates into the C shim, and the global->display-local subtraction happens entirely inside C (zig/c/insomniac_cg.c:35-38), which has NO test at any level. The tested Zig helper globalToDisplayLocal (mouse.zig:27, unit-tested with concrete 62/502 at mouse.zig:71-77) is NEVER called on the production path (grep confirms only test references), so Zig's one real conversion test exercises dead code. Rust is structured oppositely: move_cursor_to (crates/insomniac/src/mouse.rs:111-125) calls global_to_display_local on the prod path, guarded by a concrete-value test.

FIX: restructure Zig so the conversion runs in Zig via the tested helper — in moveCursorTo, resolve the target display, fetch its bounds, compute local = globalToDisplayLocal(point, {bounds.min_x, bounds.min_y}), and pass the already-local point to a thinned C move. CRITICAL: the move must target the SAME display whose bounds were used; do NOT let C re-resolve the display from the local point (local coords like (62,502) would map to the wrong display). Change the C shim to take/keep a consistent display id (e.g. insomniac_cg_display_id_for_point + a move-on-display(display_id, local)). Rust does NOT call insomniac_cg_display_move_cursor (it moves via the core-graphics crate and only declares the 3 read shim fns at mouse.rs:25-29), so this C-signature change is Zig-only. Keep observable behavior identical.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 globalToDisplayLocal is invoked on the Zig production move path (grep shows a non-test caller in moveCursorTo)
- [ ] #2 The cursor move targets the display whose bounds were used for the conversion (no display re-resolution from already-local coordinates)
- [ ] #3 `cd zig && mise exec -- zig build && mise exec -- zig build test` pass; the existing `make compare` checks still pass
<!-- AC:END -->
