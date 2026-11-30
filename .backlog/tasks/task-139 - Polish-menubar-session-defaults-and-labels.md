---
id: TASK-139
title: Polish menubar session defaults and labels
status: Done
assignee:
  - '@codex'
created_date: '2026-06-30 20:49'
updated_date: '2026-06-30 21:02'
labels: []
dependencies: []
modified_files:
  - README.md
  - apps/menubar/README.md
  - apps/menubar/src-tauri/src/lib.rs
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/session_toggle.rs
  - apps/menubar/src-tauri/src/state/status.rs
  - apps/menubar/src-tauri/src/state/status_menu.rs
  - apps/menubar/src-tauri/src/state/tests.rs
  - apps/menubar/src-tauri/src/state/tray_items.rs
  - apps/menubar/src-tauri/src/tray_menu.rs
  - crates/insomniac-core/tests/config_defaults.rs
ordinal: 139000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update the Insomniac menubar experience so default dry-run state and inactive-session copy match the requested behavior.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dry Run is disabled by default for new/default configuration.
- [x] #2 The tray menu does not show Running for or Blinking in rows while no session is active.
- [x] #3 The session command labels are Start when inactive and Stop when active.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Lock requested defaults and labels with focused Rust tests.
2. Update session toggle labels to Start/Stop.
3. Hide inactive status rows by structurally inserting/removing the status group from the tray menu because Tauri MenuItem has no visibility setter.
4. Run targeted menubar/core tests, make check, release bundle build, and native tray smoke.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented Start/Stop label mapping, hidden inactive status-row state, and explicit dry-run default coverage. Docs updated for the new tray behavior.

Validation passed: make check; make menubar-build; codesign --verify --deep --strict for target and /Applications bundles; hdiutil verify for the rebuilt DMG; macOS Accessibility smoke confirmed inactive rows hidden, Start/Stop labels, active status rows, and unchecked Dry Run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated the menubar session UX so inactive menus hide status rows, the session command reads Start/Stop, and default dry-run behavior is covered by an integration test. Rebuilt and installed the signed app bundle, regenerated the DMG, and verified the live tray through macOS Accessibility.
<!-- SECTION:FINAL_SUMMARY:END -->
