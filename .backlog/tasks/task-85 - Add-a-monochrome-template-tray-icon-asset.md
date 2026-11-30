---
id: TASK-85
title: Add a monochrome template tray icon asset
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:22'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-82
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Provide a macOS menubar template image (active/inactive states) and reference it from the tray builder.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tray shows a crisp template icon in light and dark menubars
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added tray-inactive.png and tray-active.png template icons at 44x44; referenced from TrayIconBuilder with icon_as_template(true).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added monochrome template tray icons (active/inactive) under icons/ and wired them into the tray builder with template rendering.
<!-- SECTION:FINAL_SUMMARY:END -->
