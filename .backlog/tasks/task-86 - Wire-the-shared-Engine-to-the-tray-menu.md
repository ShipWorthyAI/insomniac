---
id: TASK-86
title: Wire the shared Engine to the tray menu
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:23'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-84
  - TASK-77
ordinal: 86000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Hold an EngineHandle in Tauri State (Mutex). Active toggles start/stop; Dry run and Interval reconfigure via stop+respawn with a new EngineConfig. The engine event sink updates the tray status text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Active starts and stops the jitter engine
- [x] #2 Dry run and Interval changes take effect
- [x] #3 Tray status reflects running state
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
AppState holds EngineHandle in Mutex; Active toggles start/stop; dry-run/interval reconfigure via stop+respawn; TrayEventSink updates status text.

Validation passed: make check (fmt, build, 83 tests, clippy); mise exec -- cargo check -p insomniac-menubar; grep Engine::spawn in apps/menubar/src-tauri/src/state.rs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Wired insomniac_core::Engine into tray menu via AppState: Active start/stop, dry-run and interval changes restart the engine, and tray status reflects running state.
<!-- SECTION:FINAL_SUMMARY:END -->
