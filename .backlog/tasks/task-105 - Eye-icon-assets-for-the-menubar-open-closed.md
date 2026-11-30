---
id: TASK-105
title: Eye icon assets for the menubar (open/closed)
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:01'
labels:
  - menubar
  - assets
milestone: m-4
dependencies: []
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the scaffold-generic icons/tray-active.png and tray-inactive.png with an open-eye (active) and closed-eye (inactive) monochrome macOS template image at the required menubar sizes, plus the intermediate frames needed for the blink animation. Wire the active/inactive images into TrayIcons in state.rs. Implements production issue #7.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Active state shows an open-eye template icon, inactive shows a closed eye
- [x] #2 Icons render crisply as templates in light and dark menubars
- [x] #3 Intermediate blink frames are available as assets for the blink task
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced the menubar tray assets with 44x44 monochrome gray+alpha template eye PNGs: active uses an open eye, inactive uses a closed eye, and three intermediate blink frames are available for the blink animation task. Active/inactive tray loading uses embedded include_bytes! assets. Verified with file/sips asset inspection and mise exec -- cargo check -p insomniac-menubar.
<!-- SECTION:FINAL_SUMMARY:END -->
