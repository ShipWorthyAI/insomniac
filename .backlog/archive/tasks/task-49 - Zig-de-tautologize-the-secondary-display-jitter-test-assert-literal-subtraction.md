---
id: TASK-49
title: >-
  Zig: de-tautologize the secondary-display jitter test (assert literal
  subtraction)
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - test
  - zig
dependencies: []
references:
  - 'zig/src/jitter.zig:241-278'
priority: medium
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST QUALITY (Zig). The test "secondary display jitters within local bounds" (zig/src/jitter.zig:241-278) verifies real clamping (259-263) and restore (265-266), but its local-coordinate assertions are TAUTOLOGICAL. The mock secondaryTestMoveTo (jitter.zig:149-159) records the local point via mouse.globalToDisplayLocal(point, origin), and the assertions (272-277) recompute the EXPECTED local with the SAME mouse.globalToDisplayLocal and the same origin — so they only prove globalToDisplayLocal(x)==globalToDisplayLocal(x) and would pass even if the conversion were wrong.

FIX: rewrite those four assertions to compare against the subtraction written as a literal independent of the helper — read the secondary_display_bounds origin constants and assert e.g. secondary_first_local_move.?.x == result.target.x - 1440 and .y == result.target.y - 0, and likewise for the restore move using result.original. Keep the existing clamp/bounds/move-count/restore assertions. (mouse.zig:71-77 already concretely tests globalToDisplayLocal, so this only removes false confidence.) Independent of the production-path restructure task (the mock move_to is separate).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The secondary-display jitter test no longer calls globalToDisplayLocal to compute expected local values; expected locals are literal subtractions against the display origin constants
- [ ] #2 The clamp/bounds and move-count/restore assertions are preserved
- [ ] #3 `cd zig && mise exec -- zig build test` passes
<!-- AC:END -->
