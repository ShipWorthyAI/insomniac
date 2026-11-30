---
id: TASK-96
title: Pause jittering while user is active (idle detection)
status: Done
assignee: []
created_date: '2026-06-28 13:52'
updated_date: '2026-06-28 15:31'
labels: []
dependencies: []
references:
  - FUTURE.md
documentation:
  - crates/insomniac-core/src/engine.rs
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Detect recent keyboard/mouse input and skip jitter cycles while the user is actively using the machine. Reduces distraction during real work while still preventing sleep during idle periods.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Engine skips jitter when user input occurred within a configurable idle threshold
- [x] #2 Idle threshold is configurable via CLI flag and config file
- [x] #3 Menubar Active mode respects the same idle pause behavior
- [x] #4 Tests cover idle vs active input gating (mocked or env-gated as needed)
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added idle.rs with SystemIdle (CGEventSourceSecondsSinceLastEventType) and IdleApi trait. Engine skips jitter when input is within idle_threshold_seconds (0=disabled). Config/CLI --idle-threshold and menubar engine pass SystemIdle. Tests use MockIdle for active/idle gating. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
