---
id: TASK-143
title: Start session when login item is enabled
status: Done
assignee:
  - '@codex'
created_date: '2026-07-03 19:03'
updated_date: '2026-07-03 19:09'
labels: []
dependencies: []
ordinal: 143000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the menubar app's Start at login setting is enabled, Insomniac should also begin an active session so the app's launch-at-login behavior matches the user's expectation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Enabling Start at login starts an active Insomniac session when one is not already running
- [x] #2 Disabling Start at login does not start a session
- [x] #3 Regression coverage proves the login toggle starts a session
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace the Start at login command, config persistence, and session lifecycle.\n2. Add a regression test proving enabling Start at login starts a session and disabling does not.\n3. Reuse the existing session-start pathway from the login toggle handler so UI state, metrics, keep-awake, and timers stay consistent.\n4. Run focused menubar tests/checks and finalize the Backlog task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented the Start at login toggle through a tested runtime helper. Enabling autostart now calls the existing session start path; disabling autostart only reapplies UI state. Validation passed: cargo test -p insomniac-menubar; cargo check -p insomniac-menubar; cargo fmt --all -- --check; make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Start at login now starts an active menubar session when enabled by reusing AppState::set_active(app, true), while disabling Start at login does not start a session. Added regression coverage for both enable and disable paths and verified with focused menubar checks plus make check.
<!-- SECTION:FINAL_SUMMARY:END -->
