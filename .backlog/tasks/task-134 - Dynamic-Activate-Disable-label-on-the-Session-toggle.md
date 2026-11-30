---
id: TASK-134
title: Dynamic Activate/Disable label on the Session toggle
status: Done
assignee: []
created_date: '2026-06-30 18:12'
updated_date: '2026-06-30 18:37'
labels:
  - menubar
milestone: m-4
dependencies:
  - TASK-133
modified_files:
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/session_toggle.rs
  - apps/menubar/src-tauri/src/state/tray_items.rs
  - apps/menubar/src-tauri/src/tray_menu.rs
ordinal: 133000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In apply_ui_state (apps/menubar/src-tauri/src/state.rs), set the MENU_ACTIVE MenuItem label to 'Disable' when the engine is running and 'Activate' when stopped. Clicking already toggles via the existing MENU_ACTIVE handler in menu.rs. Depends on the status-rows task because both edit apply_ui_state (serialize to avoid conflicts).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The item reads 'Activate' when inactive and 'Disable' when active
- [x] #2 The label updates immediately when the engine is toggled, on the main thread
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Set the Session toggle label to Activate when stopped and Disable when active from apply_ui_state, preserving main-thread updates. Commit TASK-134 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19cd-c6fa-7582-a51d-6487d9cd4feb (Carver the 5th) to complete TASK-134 as one commit on main.

Implemented MENU_ACTIVE as a retained MenuItem updated from apply_ui_state via session_toggle_label(active). Validation passed: mise exec -- cargo test -p insomniac-menubar session_toggle_label_reflects_active_state; mise exec -- cargo build -p insomniac-menubar; make check. Native tray smoke attempted with cd apps/menubar && mise exec -- cargo tauri dev, but an existing /Applications/Insomniac.app single instance was already running and the dev binary exited immediately, so live menu inspection was blocked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated the Session toggle to show Activate while inactive and Disable while active through the existing apply_ui_state main-thread path. Added a focused label-mapping test and verified with the targeted menubar test, required menubar build, and make check; native dev smoke was blocked by an already-running installed single-instance app.
<!-- SECTION:FINAL_SUMMARY:END -->
