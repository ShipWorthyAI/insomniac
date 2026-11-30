---
id: TASK-132
title: Restructure tray menu into Status / Session / Settings sections
status: Done
assignee: []
created_date: '2026-06-30 18:12'
updated_date: '2026-06-30 18:22'
labels:
  - menubar
  - ux
milestone: m-4
dependencies: []
ordinal: 131000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rebuild the tray menu in apps/menubar/src-tauri/src/lib.rs setup() to this top-to-bottom layout (disabled 'Session' and 'Settings' section-header items, separators between sections):
  Running for: <…>            (disabled status row, new MENU_RUNNING_FOR)
  Blinking in: <…>            (disabled status row, new MENU_BLINKING_IN)
  ----
  Session                     (disabled header)
  Activate / Disable          (MENU_ACTIVE, now a plain MenuItem; label set dynamically later)
  Usage ▸                     (new Submenu wrapping the 3 existing blink-metric items)
  ----
  Settings                    (disabled header)
  Blink Interval ▸            (existing interval submenu, title renamed 'Interval'->'Blink Interval')
  Start at login
  ----
  Developer ▸ (Dry Run, Verbose)   (unchanged)
  Quit
Replace the single status item with the two new disabled rows. Move MENU_SESSION_BLINKS/MENU_TOTAL_BLINKS/MENU_AVERAGE_BLINKS into the new 'Usage' submenu. Change MENU_ACTIVE from CheckMenuItem to MenuItem (the existing handler already toggles correctly for a plain item; dynamic label is a later task). Add the new menu-id constants in state.rs. Pure structure; behavior wiring is separate. Leaves a slot in Settings for 'Keep awake with display closed' (added by that feature).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dropdown order and sections match the spec, with disabled 'Session' and 'Settings' headers and separators
- [x] #2 The 3 blink-metric items live under a 'Usage' submenu; the interval submenu reads 'Blink Interval'; Start at login is under Settings
- [x] #3 cargo build -p insomniac-menubar passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Restructure the tray menu into Status, Session, Settings, Developer, and Quit sections per the task spec. Keep behavior wiring for status row content and dynamic toggle label to TASK-133/TASK-134. Commit TASK-132 independently on main after cargo build/checks pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19bd-d098-7dd0-9364-efbbbb04bfc0 (Ampere the 5th) to complete TASK-132 as one commit on main.

Validation passed: mise exec -- cargo build -p insomniac-menubar; make check. Native tray smoke not run because an installed Insomniac app instance is already active and the single-instance guard prevents reliably opening this checkout's dev app without disturbing it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Restructured the menubar tray menu into disabled status rows, Session, Settings, Developer, and Quit sections. Moved blink metrics under Usage, renamed Interval to Blink Interval, converted MENU_ACTIVE to a plain menu item, and extracted tray menu construction into a focused module. Verified with cargo build -p insomniac-menubar and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
