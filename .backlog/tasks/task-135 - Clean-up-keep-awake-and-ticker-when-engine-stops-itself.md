---
id: TASK-135
title: Clean up keep-awake and ticker when engine stops itself
status: Done
assignee: []
created_date: '2026-06-30 18:44'
updated_date: '2026-06-30 18:57'
labels:
  - menubar
  - bug
dependencies: []
modified_files:
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/engine_lifecycle.rs
  - apps/menubar/src-tauri/src/state/tests.rs
  - apps/menubar/src-tauri/src/state/engine_events.rs
  - apps/menubar/src-tauri/src/state/countdown_ticker.rs
  - apps/menubar/src-tauri/src/state/keep_awake.rs
  - apps/menubar/src-tauri/src/state/status.rs
  - apps/menubar/src-tauri/src/state/blink.rs
priority: high
ordinal: 134000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Post-completion code review found that worker-originated EngineEvent::Error/Stopped only updates StatusDisplay and cancels tray blink, while keep_awake::stop and countdown_ticker.stop only run through AppState::stop_engine. If the engine exits on an error or other worker-side stop, Insomniac can leave the display-idle assertion held and the 1s ticker running. Route worker-originated stopped/error events through the same cleanup responsibilities without self-joining the worker thread.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 EngineEvent::Stopped/Error cleanup releases any active keep-awake assertion
- [x] #2 EngineEvent::Stopped/Error cleanup stops the countdown ticker and refreshes UI state on the main thread
- [x] #3 Cleanup does not deadlock or self-join the engine worker
- [x] #4 Tests cover worker-originated stop/error cleanup for keep-awake and ticker lifecycle
- [x] #5 make check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Route worker-originated engine stop/error through cleanup that releases keep-awake, stops ticker, refreshes UI on main thread, and avoids self-join. Commit TASK-135 independently on main after tests and make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19db-63b3-7a61-9b56-3c491d0dc41f (Rawls the 5th) to complete TASK-135 as one commit on main.

Validation passed: mise exec -- cargo test -p insomniac-menubar worker_ --lib; mise exec -- cargo test -p insomniac-menubar --lib; git diff --check; make check; mise exec -- cargo check -p insomniac-menubar.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Worker-originated EngineEvent::Stopped/Error now routes through main-thread lifecycle cleanup that releases keep-awake, stops the countdown ticker, clears the stale engine handle without joining the worker, cancels tray blink, clears runtime status, and reapplies UI state. Added worker stop/error lifecycle tests for keep-awake and ticker cleanup.
<!-- SECTION:FINAL_SUMMARY:END -->
