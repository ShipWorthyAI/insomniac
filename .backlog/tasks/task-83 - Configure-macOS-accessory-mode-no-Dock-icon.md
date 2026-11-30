---
id: TASK-83
title: Configure macOS accessory mode (no Dock icon)
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:20'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-82
ordinal: 83000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Set ActivationPolicy::Accessory in setup() (cfg macos) and activationPolicy accessory in tauri.conf.json so there is no Dock icon and the app stays alive via the tray with no window open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No Dock icon or Cmd-Tab entry appears
- [x] #2 App keeps running with no window open
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Accessory mode via setup() set_activation_policy(Accessory)+set_dock_visibility(false); bundled app uses Info.plist LSUIElement. Tauri 2.11 has no activationPolicy tauri.conf.json key.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Configured macOS accessory mode in setup() and Info.plist LSUIElement so the app has no Dock icon and stays alive via the tray with no startup window.
<!-- SECTION:FINAL_SUMMARY:END -->
