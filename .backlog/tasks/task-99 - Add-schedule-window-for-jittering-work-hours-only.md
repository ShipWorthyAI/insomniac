---
id: TASK-99
title: Add schedule window for jittering (work-hours only)
status: Done
assignee: []
created_date: '2026-06-28 13:52'
updated_date: '2026-06-28 15:34'
labels: []
dependencies: []
references:
  - FUTURE.md
documentation:
  - docs/CLI_CONTRACT.md
ordinal: 99000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Allow restricting jitter to a daily time window (e.g. 09:00–17:00 weekdays) so the machine stays awake only during configured hours. Applies to CLI and menubar engine.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Config accepts start/end times and optional weekday mask
- [x] #2 Engine does not jitter outside the configured window
- [x] #3 CLI and menubar surfaces document schedule configuration
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added daily schedule window support: config keys schedule_start, schedule_end, and optional schedule_weekdays (named days, weekdays/weekends, or bitmask 1–127); CLI flags --schedule-start, --schedule-end, --schedule-weekdays; new insomniac-core schedule module with HH:MM parsing, weekday mask, overnight windows, and is_within_window; engine cycle_gates_allow skips jitter outside the window (1-minute poll) while idle gating still takes precedence; menubar inherits schedule via EngineConfig::from_config and documents config.json keys in apps/menubar/README.md; CLI_CONTRACT §15, README, and contract tests updated. Verified with make check (83 tests) and engine_skips_jitter_outside_schedule_window.
<!-- SECTION:FINAL_SUMMARY:END -->
