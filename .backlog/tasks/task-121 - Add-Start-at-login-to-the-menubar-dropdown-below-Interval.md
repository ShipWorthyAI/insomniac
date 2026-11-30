---
id: TASK-121
title: Add 'Start at login' to the menubar dropdown below Interval
status: Done
assignee: []
created_date: '2026-06-29 22:53'
updated_date: '2026-06-30 01:18'
labels:
  - menubar
milestone: m-4
dependencies: []
ordinal: 120000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a 'Start at login' toggle (CheckMenuItem) to the menubar dropdown, positioned directly below the Interval submenu, wired to the autostart plugin (reuse the existing set_autostart/get_autostart logic). Reflect the actual autostart state when the menu opens. Edits lib.rs menu + state.rs/commands.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dropdown shows a 'Start at login' toggle directly below Interval
- [ ] #2 Toggling registers/unregisters the login item
- [ ] #3 Checkbox reflects the real autostart status
<!-- AC:END -->
