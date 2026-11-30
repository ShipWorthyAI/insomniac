---
id: TASK-128
title: Tray dropdown Blinks display rows
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:38'
labels:
  - menubar
milestone: m-5
dependencies:
  - TASK-124
  - TASK-125
  - TASK-127
ordinal: 127000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add disabled tray menu rows showing session blinks, all-time total, and average per session, updated on the main thread. Ordered after the session-count work since it shares apply_ui_state/state.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 New disabled MenuItem(s) with stable IDs in lib.rs setup, added to the menu layout, stored on AppState/TrayMenuItems
- [x] #2 apply_ui_state sets their text from StatusDisplay session count + core Metrics (total + average); refreshed via the 1s ticker and per-blink apply, all on the main thread
- [x] #3 Formatting unit test for the rendered Blinks line(s)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add disabled tray menu rows for session, all-time total, and average Blinks, refreshed from StatusDisplay and Metrics on the main thread. Commit TASK-128 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f165d-8eac-7070-aaf4-1193386f7143 (Hypatia the 5th) to complete TASK-128 as one commit on main.

Implemented disabled tray metric rows for session Blinks, all-time Blinks, and average per session. Validation passed: mise exec -- cargo test -p insomniac-menubar; make check. Native smoke: cd apps/menubar && mise exec -- cargo tauri dev, then System Events tray inspection showed Stopped, Session Blinks: 0, All-time Blinks: 0, Average per session: 0.00.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added disabled tray menu rows for session, total, and average Blinks, refreshed from StatusDisplay and Metrics through apply_ui_state and per-blink/ticker hooks. Verified with menubar tests, make check, and System Events native tray inspection.
<!-- SECTION:FINAL_SUMMARY:END -->
