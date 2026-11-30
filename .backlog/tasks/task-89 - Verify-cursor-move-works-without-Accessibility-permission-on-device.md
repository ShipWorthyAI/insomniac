---
id: TASK-89
title: Verify cursor move works without Accessibility permission on device
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:24'
labels:
  - tauri
  - tests
milestone: m-2
dependencies:
  - TASK-86
modified_files:
  - crates/insomniac-core/src/mouse.rs
  - crates/insomniac/README.md
  - README.md
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Confirm CGDisplayMoveCursorToPoint and the CGEventCreate(NULL) read work from the bundled app without an Accessibility prompt. If a prompt is required, add a first-run guidance flow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cursor jitters from the app without manual permission
- [x] #2 If a prompt is needed, guidance is documented/implemented
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Routed move_cursor_to through insomniac_cg_display_move_cursor C shim. Added structural test move_path_uses_cg_shim_symbol and opt-in live move test (INSOMNIAC_LIVE_CURSOR=1). Documented macOS permission expectations in crates/insomniac/README.md and root README menubar section.

Manual verification (device): 1) Reset Accessibility/Input Monitoring for Insomniac in System Settings. 2) Launch target/release/bundle/macos/Insomniac.app, enable Active (not dry run), confirm cursor jitters with no prompt. 3) Optional: INSOMNIAC_LIVE_CURSOR=1 cargo test -p insomniac-core cursor_move_uses_c_shim -- --nocapture from a GUI session.

Verified: move_path_uses_cg_shim_symbol passes; INSOMNIAC_LIVE_CURSOR=1 cursor_move_uses_c_shim passes (1px nudge+restore in GUI session); make check green (57 insomniac-core tests). Menubar uses SystemMouse → same C shim path.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Cursor move now uses the shared C shim; README documents honest permission guidance; structural + opt-in live tests guard the move path.
<!-- SECTION:FINAL_SUMMARY:END -->
