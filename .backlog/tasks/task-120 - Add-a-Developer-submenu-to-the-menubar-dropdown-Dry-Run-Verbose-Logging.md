---
id: TASK-120
title: 'Add a Developer submenu to the menubar dropdown (Dry Run, Verbose Logging)'
status: Done
assignee: []
created_date: '2026-06-29 22:53'
updated_date: '2026-06-30 01:18'
labels:
  - menubar
milestone: m-4
dependencies: []
ordinal: 119000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the menubar dropdown add a 'Developer' submenu containing 'Dry Run' and 'Verbose Logging' toggles (CheckMenuItems). Move the existing top-level Dry run item into this submenu and add a new Verbose Logging toggle wired to the existing verbose config (set_verbose path). Place 'Developer' in its OWN section (separators) directly above 'Quit'. Edits menu construction in lib.rs and handlers in state.rs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dropdown has a Developer submenu with Dry Run and Verbose Logging toggles
- [ ] #2 The old top-level Dry run item is gone; Developer sits in its own section just above Quit
- [ ] #3 Toggles update config and the running engine as before
<!-- AC:END -->
