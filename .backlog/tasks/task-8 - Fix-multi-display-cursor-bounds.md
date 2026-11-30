---
id: TASK-8
title: Fix multi-display cursor bounds
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:56'
labels:
  - zig
  - macos
  - bug
dependencies:
  - TASK-3
  - TASK-4
  - TASK-7
modified_files:
  - zig/c/insomniac_cg.c
  - zig/c/insomniac_cg.h
  - zig/src/mouse.zig
  - zig/src/jitter.zig
  - zig/src/root.zig
  - zig/src/tests.zig
  - docs/CLI_CONTRACT.md
priority: medium
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Prevent cursor jitter on a secondary display from being clamped to the main display bounds and jumping unexpectedly.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Bounds are computed for the display containing the current cursor position, or the movement logic otherwise avoids cross-display clamping
- [x] #2 A cursor on a non-main display jitters locally and returns locally
- [x] #3 Tests cover at least one non-main-display coordinate scenario with fake display bounds
- [x] #4 The behavior is documented in the shared CLI contract if user-visible
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add C shim API for display bounds at point and cursor move on nearest display. 2. Change MouseApi.get_bounds to take cursor position. 3. Update jitter.perform and main/tests. 4. Add non-main-display test. 5. Update CLI_CONTRACT.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: zig build test passed (all module tests including secondary display scenario).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added insomniac_display_for_point() using CGGetDisplaysWithPoint in the C shim; cursor moves and bounds clamping now target the display containing the cursor. MouseApi.get_bounds takes the cursor position; jitter.perform passes original coords. Added secondary-display test with fake bounds. CLI contract already documents active-display bounds.
<!-- SECTION:FINAL_SUMMARY:END -->
