---
id: TASK-87
title: Persist config to Application Support via core config types
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:23'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-82
  - TASK-76
ordinal: 87000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Load and save ~/Library/Application Support/insomniac/config.json using insomniac-core config serde types so CLI and app share one config format.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Settings persist across app restarts
- [x] #2 Config uses core config types
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Core added load_config_from_path/save_config_to_path with JsonConfig; menubar persists to ~/Library/Application Support/insomniac/config.json.

Verified: config_store loads on startup and saves on update_config; insomniac-core save_and_load_config_round_trip + 20 other config tests pass; cargo check -p insomniac-menubar OK.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Persisted settings to Application Support using core config load/save helpers and shared JSON config format.
<!-- SECTION:FINAL_SUMMARY:END -->
