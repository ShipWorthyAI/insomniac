---
id: TASK-111
title: Blink animation in the menubar icon on each cursor move
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:42'
labels:
  - menubar
milestone: m-4
dependencies:
  - TASK-104
  - TASK-105
ordinal: 110000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On each Jittered/DryRun engine event, play an approximately 800ms eye-blink animation (open -> closed -> open) by swapping the tray icon through the R4 frames, scheduled on the main thread so it is visible and does not touch UI off-thread. Implements production issue #8. Depends on R1 (main-thread scheduling) and R4 (frames).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A visible ~800ms blink plays when the cursor is jittered
- [x] #2 Animation frames are applied only on the main thread
- [x] #3 Rapid or overlapping jitters do not corrupt the icon state
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented menubar tray blink animation on Jittered/DryRun events using main-thread icon updates, 800ms frame timers, and generation-token overlap protection; loaded blink frame assets and added focused animation state tests. Verified with cargo fmt/check/test/clippy for insomniac-menubar, blink animation unit tests, and set_icon mutation-site inspection showing icon updates run through the main-thread blink/apply seam.
<!-- SECTION:FINAL_SUMMARY:END -->
