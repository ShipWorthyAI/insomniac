---
id: TASK-140
title: Allow manual screensaver and lock while Active
status: Done
assignee:
  - '@codex'
created_date: '2026-07-01 21:24'
updated_date: '2026-07-01 21:35'
labels:
  - menubar
  - macos
  - bug
dependencies: []
references:
  - TASK-131
modified_files:
  - apps/menubar/src-tauri/src/state/keep_awake.rs
  - apps/menubar/src-tauri/src/state/keep_awake/tests.rs
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/engine_lifecycle.rs
  - apps/menubar/src-tauri/src/state/tests.rs
priority: high
ordinal: 140000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Insomniac's menubar Active mode currently acquires a PreventUserIdleDisplaySleep assertion from TASK-131. That blocks display idle and prevents a user-triggered screensaver hot corner from starting. The intended behavior is narrower: while Active, Insomniac should keep the Mac awake, but manual screensaver start and screen lock should still work without allowing the computer to sleep.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When Insomniac is Active, macOS exposes an Insomniac-owned assertion that prevents user-idle system sleep without using PreventUserIdleDisplaySleep
- [x] #2 Manual screensaver start and screen lock are not blocked by Insomniac's keep-awake assertion
- [x] #3 When Insomniac is inactive, stopped, errors, or quits, the keep-awake assertion is released
- [x] #4 Dry Run still does not acquire the keep-awake assertion
- [x] #5 Tests cover the assertion type and lifecycle release behavior
- [x] #6 Verification includes focused tests, make check or an explained blocker, and a live pmset assertion smoke test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Confirm macOS assertion semantics from the local SDK/manpage and current source.
2. Add a regression test proving Insomniac requests PreventUserIdleSystemSleep, not PreventUserIdleDisplaySleep.
3. Rename keep-awake code and messages from display-idle to system-idle where behavior changed.
4. Run focused tests, make check, and live pmset smoke against the installed app.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented system-idle keep-awake policy: menubar Active now requests PreventUserIdleSystemSleep instead of PreventUserIdleDisplaySleep, renamed lifecycle types/messages to system-idle, and added a regression test for the assertion type.

Validation passed: red test first showed PreventUserIdleDisplaySleep vs PreventUserIdleSystemSleep; focused keep_awake tests passed; cargo test -p insomniac-menubar passed; Miri strict-provenance/symbolic-alignment and Tree Borrows passed for keep_awake tests with Tauri isolation disabled; make check passed; cargo tauri build produced Insomniac.app and Insomniac_0.0.0_aarch64.dmg. Installed /Applications/Insomniac.app was updated and live pmset smoke showed pid 49539(insomniac-menubar) owning PreventUserIdleSystemSleep named 'Insomniac Active' while PreventUserIdleDisplaySleep stayed 0. Stop released the Insomniac assertion.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Changed menubar Active keep-awake from display-idle prevention to system-idle prevention so manual screensaver/lock can work while the Mac stays awake. Added an assertion-type regression test, kept dry-run/release lifecycle coverage, verified with make check, Miri keep_awake passes, Tauri release build, and installed-app pmset smoke.
<!-- SECTION:FINAL_SUMMARY:END -->
