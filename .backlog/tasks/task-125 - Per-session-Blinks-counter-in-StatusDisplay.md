---
id: TASK-125
title: Per-session Blinks counter in StatusDisplay
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:01'
labels:
  - menubar
milestone: m-5
dependencies: []
ordinal: 124000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add an ephemeral session blink counter to the menubar StatusDisplay, self-contained in status.rs. Pure state primitive; display wiring is a later task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 session_blinks: AtomicU64 with record_blink() and a getter
- [x] #2 Reset to 0 in set_running_with_session_start ONLY when session_started_at.is_none() (genuine new session); test asserts a config-change restart preserves the count
- [x] #3 No status-text change in this task
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add the per-session Blink counter to StatusDisplay only, with no status text changes. Commit this task independently on main after tests/checks pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f163e-a145-7101-819d-c89d1ac5547b (Avicenna the 5th) to complete TASK-125 as one commit on main.

Implemented the staged StatusDisplay session blink primitive in status.rs only. Validation passed: mise exec -- cargo test -p insomniac-menubar status; mise exec -- cargo clippy -p insomniac-menubar --all-targets -- -D warnings; make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added an ephemeral per-session Blink counter to StatusDisplay with record_blink() and session_blinks(), reset only on genuine new session starts, and tests proving config-change restarts preserve the count without changing status text. Verified with targeted menubar status tests, targeted clippy, and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
