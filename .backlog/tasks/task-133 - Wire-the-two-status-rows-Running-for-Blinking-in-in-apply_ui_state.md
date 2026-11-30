---
id: TASK-133
title: Wire the two status rows (Running for / Blinking in) in apply_ui_state
status: Done
assignee: []
created_date: '2026-06-30 18:12'
updated_date: '2026-06-30 18:30'
labels:
  - menubar
milestone: m-4
dependencies:
  - TASK-132
modified_files:
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/status.rs
  - apps/menubar/src-tauri/src/state/countdown_ticker.rs
  - apps/menubar/src-tauri/src/state/tray_items.rs
  - apps/menubar/src-tauri/src/tray_menu.rs
ordinal: 132000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In apply_ui_state (apps/menubar/src-tauri/src/state.rs), populate the two new status rows, replacing the old single combined status line: MENU_RUNNING_FOR -> 'Running for <h:mm:ss>' from the existing session-duration/StatusDisplay state; MENU_BLINKING_IN -> 'Blinking in <m:ss>' from the existing next-blink countdown. Refresh via the existing 1s ticker and per-blink apply, on the main thread. Show a clear inactive placeholder when stopped.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 While active, 'Running for' counts up (session duration) and 'Blinking in' shows the next-blink countdown, refreshed every ~1s
- [x] #2 When stopped, both rows show a clear inactive placeholder
- [x] #3 All updates happen on the main thread (no off-main UI mutation)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Populate the two status rows from StatusDisplay/session duration and next-blink countdown in apply_ui_state, preserving main-thread UI updates. Commit TASK-133 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19c6-c303-7ea0-befd-957850a48e49 (Arendt the 5th) to complete TASK-133 as one commit on main.

Implemented status row labels from StatusDisplay, retained Running for/Blinking in menu item handles, and kept 1s ticker updates routed through request_apply_ui_state/run_on_main_thread. Validation passed: cargo test -p insomniac-menubar status; mise exec -- cargo build -p insomniac-menubar; make check. Native smoke blocker: /Applications/Insomniac.app was already running, so cargo tauri dev built the debug binary but exited under the single-instance guard before updated menu text could be inspected.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Wired TASK-133 tray status rows: Running for now shows StatusDisplay session duration, Blinking in shows the next-blink countdown, and stopped rows show inactive placeholders. Updates remain funneled through apply_ui_state via the existing main-thread request path and 1s ticker.
<!-- SECTION:FINAL_SUMMARY:END -->
