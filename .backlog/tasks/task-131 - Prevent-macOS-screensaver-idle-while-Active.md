---
id: TASK-131
title: Prevent macOS screensaver idle while Active
status: Done
assignee: []
created_date: '2026-06-30 01:55'
updated_date: '2026-06-30 02:16'
labels:
  - menubar
  - macos
  - bug
milestone: m-4
dependencies: []
references:
  - 'https://developer.apple.com/documentation/iokit/iopmassertioncreatewithname'
modified_files:
  - Cargo.lock
  - apps/menubar/src-tauri/Cargo.toml
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/keep_awake.rs
  - apps/menubar/src-tauri/src/state/keep_awake/tests.rs
priority: high
ordinal: 130000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Insomniac currently blinks by warping the cursor with CGDisplayMoveCursorToPoint, but macOS does not treat that as user input for screensaver idle. Add a real macOS keep-awake mechanism while Insomniac is Active so a 3-minute Blink interval prevents a 5-minute screensaver from starting. Keep Blink as visible movement/status behavior, but do not rely on it as the idle-prevention mechanism.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When Insomniac is Active, macOS exposes an Insomniac-owned assertion or equivalent keep-awake state that prevents screensaver/display idle
- [x] #2 When Insomniac is inactive, stopped, or quitting, the keep-awake state is released
- [x] #3 Blink still runs on the configured interval and remains separate from the keep-awake mechanism
- [x] #4 Dry Run does not acquire the keep-awake state unless intentionally documented otherwise
- [x] #5 Manual QA verifies a 3-minute Blink interval prevents a 5-minute screensaver/idle trigger from activating
- [x] #6 Verification includes make check and a packaged menubar smoke test
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add a real macOS display-idle prevention assertion while Active, keep Blink movement separate, release on inactive/quit/error, and verify with pmset/manual menubar smoke. Commit this task independently on main after tests/checks pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f163e-f6f2-7693-b453-b3e9b6d753ba (Harvey the 5th) to complete TASK-131 as one commit on main.

Implemented a menubar-owned RAII IOKit PreventUserIdleDisplaySleep assertion, acquired only when Active with dry_run=false and released on inactive/restart/drop/quit. Blink remains in the existing engine/status path.

Verification passed: cargo test -p insomniac-menubar keep_awake; focused Miri strict-provenance/symbolic-alignment and Tree Borrows with Tauri isolation disabled; make check; cargo check -p insomniac-menubar; cargo tauri build. Packaged smoke showed pid 47933 and pid 72370 acquire PreventUserIdleDisplaySleep named 'Insomniac Active', Blink advanced after the 3-minute interval, inactive and quit released to PreventUserIdleDisplaySleep 0.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a macOS IOKit display-idle assertion for the menubar Active lifecycle while keeping Blink separate. The assertion is skipped for Dry Run, released on stop/restart/drop/quit, covered by fake-backed lifecycle tests, and verified with make check plus packaged pmset smoke.
<!-- SECTION:FINAL_SUMMARY:END -->
