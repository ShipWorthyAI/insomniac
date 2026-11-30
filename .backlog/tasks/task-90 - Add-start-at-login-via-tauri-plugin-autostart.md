---
id: TASK-90
title: Add start-at-login via tauri-plugin-autostart
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:25'
labels:
  - tauri
milestone: m-3
dependencies:
  - TASK-88
modified_files:
  - apps/menubar/src-tauri/Cargo.toml
  - apps/menubar/src-tauri/src/lib.rs
  - apps/menubar/src-tauri/src/commands.rs
  - apps/menubar/src-tauri/capabilities/default.json
  - apps/menubar/ui/settings.html
ordinal: 90000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Integrate tauri-plugin-autostart and expose a Start at login toggle in the settings window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Toggling Start at login registers/unregisters a login item
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added tauri-plugin-autostart with MacosLauncher::LaunchAgent. Settings toggle calls set_autostart/get_autostart Tauri commands; capabilities grant autostart permissions.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated tauri-plugin-autostart; Start at login toggle in settings registers/unregisters a LaunchAgent login item.
<!-- SECTION:FINAL_SUMMARY:END -->
