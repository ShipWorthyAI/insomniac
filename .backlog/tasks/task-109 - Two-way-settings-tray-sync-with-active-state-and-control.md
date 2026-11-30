---
id: TASK-109
title: Two-way settings/tray sync with active state and control
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:42'
labels:
  - menubar
milestone: m-4
dependencies:
  - TASK-104
  - TASK-106
ordinal: 108000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Sync is currently one-way (settings -> tray). Emit a state-changed event to the settings webview after any change (tray or command driven) so an open settings window live-refreshes. Add a set_active command plus an Active indicator and a Start/Stop control in settings. Ensure the core:event permission is present in capabilities/default.json. Fixes production issues #2 and #3. Build on R1's main-thread UI seam and R6's settings layout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Changing settings or tray updates the other surface live
- [x] #2 Settings window shows active/disabled state and can start/stop the engine
- [x] #3 An open settings window never shows stale state
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented two-way settings/tray sync by emitting a typed settings snapshot event from AppState::apply_ui_state, adding set_active IPC, wiring settings.html to listen/apply snapshots with Start/Stop control, adding explicit core:event permission, and resizing the settings window to avoid overflow. Verified with cargo fmt/check/test/clippy for insomniac-menubar, JS syntax check, static event/command wiring grep, and agent-browser mocked settings render/click QA at 320x360.
<!-- SECTION:FINAL_SUMMARY:END -->
