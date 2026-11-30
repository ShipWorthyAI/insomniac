---
id: TASK-127
title: Count a session on genuine engine start
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:29'
labels:
  - menubar
milestone: m-5
dependencies:
  - TASK-124
  - TASK-126
ordinal: 126000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Persist a session-count increment when a real new session begins (powers average per session). Must not increment on a config-change restart.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 start_engine_with_session_start calls core record_session_start() ONLY when session_started_at is None
- [x] #2 Persisted via the same Arc<Mutex<Metrics>> as R3; test asserts a restart does not increment
- [ ] #3 Optional: CLI records one session per run
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Persist session_count on genuine menubar engine starts only, reusing the metrics handle from TASK-126 and preserving config-change restart semantics. Commit TASK-127 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f1658-d38e-7b52-a146-0fd21c5c5520 (Ohm the 5th) to complete TASK-127 as one commit on main.

Implemented menubar session-start metrics via a focused state/session_metrics helper. Validation passed: mise exec -- cargo test -p insomniac-menubar session_start_metrics_increment_for_new_session_but_not_config_restart; mise exec -- cargo test -p insomniac-menubar; make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Menubar engine startup now records and persists one session only when start_engine_with_session_start receives no existing session start time; config-change restarts preserve the active session and do not increment session_count. Verified with targeted menubar session metrics test, full menubar tests, and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
