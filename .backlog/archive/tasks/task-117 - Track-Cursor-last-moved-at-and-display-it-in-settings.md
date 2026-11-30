---
id: TASK-117
title: Track 'Cursor last moved at' and display it in settings
status: To Do
assignee: []
created_date: '2026-06-29 03:16'
updated_date: '2026-06-29 03:16'
labels:
  - menubar
  - frontend
milestone: m-4
dependencies:
  - TASK-116
ordinal: 116000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Record when the cursor was last actually moved and show it in the settings view. Backend: on each live EngineEvent::Jittered, store a 'last moved at' timestamp in the menubar app state (state.rs); add it to the get_settings snapshot (commands.rs) and push it on the existing settings sync event so the view updates live. Frontend: display it in the settings UI as an absolute time and/or relative 'N seconds ago'. Show a sensible placeholder (e.g. dash) when the cursor has not moved yet, and note that dry-run does not move the cursor so it should not advance the timestamp (optionally label the dry-run case). Build the display in the new React settings UI (task 116). Optional: also add the field to runtime_status so the CLI --status can surface it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each live cursor jitter updates a 'last moved at' timestamp in app state
- [ ] #2 Settings view shows the last-moved time and refreshes live as jitters occur
- [ ] #3 A clear placeholder is shown when the cursor has not moved yet (fresh start or dry-run)
<!-- AC:END -->
