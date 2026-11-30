---
id: TASK-88
title: Add the settings webview window and Tauri commands
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:24'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-84
  - TASK-87
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On Settings..., show an on-demand WebviewWindow with a small form. Add #[tauri::command] get/set for interval and dry_run, persisted via the config store and applied to the engine.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Settings... opens the webview window
- [x] #2 Changing settings updates config and the running engine
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
settings.html with invoke commands get_settings/set_interval/set_dry_run/set_verbose; on-demand WebviewWindow from tray Settings...

Verified: settings.html + commands.rs present; Settings... menu calls show_settings_window (on-demand WebviewWindow from tauri.conf); set_interval/set_dry_run/set_verbose use update_config -> config_store::save + restart_engine_if_running. cargo check -p insomniac-menubar passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added on-demand settings webview and Tauri commands for interval/dry-run/verbose that persist config and restart the running engine when needed.
<!-- SECTION:FINAL_SUMMARY:END -->
