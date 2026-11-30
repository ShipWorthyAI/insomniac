---
id: TASK-84
title: Build the native tray icon and menu skeleton
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:20'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-82
ordinal: 84000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Use TrayIconBuilder + a muda Menu with: status line (disabled), Active (CheckMenuItem), Dry run (CheckMenuItem), Interval submenu (1/3/5/10/15 CheckMenuItems), Settings..., and Quit. Wire on_menu_event with stub handlers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tray menu shows all items
- [x] #2 on_menu_event dispatches per item
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
TrayIconBuilder with full menu skeleton and on_menu_event dispatch verified via cargo tauri dev.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built native tray via TrayIconBuilder with status, Active, Dry run, Interval submenu, Settings, and Quit items; on_menu_event dispatches per item.
<!-- SECTION:FINAL_SUMMARY:END -->
