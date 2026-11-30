---
id: TASK-93
title: Document the final workspace layout and menubar app
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:29'
labels:
  - docs
milestone: m-3
dependencies:
  - TASK-88
  - TASK-71
  - TASK-72
ordinal: 93000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update README.md and PLAN.md to describe the final workspace (insomniac-core + CLI + apps/menubar) and how to run/build the menubar app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Docs describe core+cli+menubar layout
- [x] #2 Docs explain running and building the menubar app
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified: apps/menubar/README.md exists; README.md and PLAN.md describe insomniac-core + CLI + apps/menubar layout; all three docs document menubar dev/build commands (cargo tauri dev, make menubar-build).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated README.md and PLAN.md with core+CLI+menubar workspace layout; added apps/menubar/README.md with build/run/config details.
<!-- SECTION:FINAL_SUMMARY:END -->
