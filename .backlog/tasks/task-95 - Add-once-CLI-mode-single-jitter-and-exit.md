---
id: TASK-95
title: Add --once CLI mode (single jitter and exit)
status: Done
assignee: []
created_date: '2026-06-28 13:52'
updated_date: '2026-06-28 15:30'
labels: []
dependencies: []
references:
  - FUTURE.md
documentation:
  - docs/CLI_CONTRACT.md
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a --once flag so insomniac performs one jitter cycle and exits successfully instead of looping until SIGINT/SIGTERM. Useful for scripts and quick sanity checks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 --once performs exactly one jitter cycle then exits with code 0
- [x] #2 CLI help and docs/CLI_CONTRACT.md document --once behavior
- [x] #3 Tests cover --once with and without --dry-run
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation passed: make check (fmt, build, 83 tests, clippy). --once parsed in cli.rs; main.rs runs single jitter::perform without signal handlers; startup log includes once=true; docs in CLI_CONTRACT.md §13 and help text; tests: parse_once_flag, contract_once_flag_is_parsed, contract_once_mode_performs_single_jitter_without_moving_in_dry_run, contract_once_mode_performs_single_live_jitter_with_two_moves, contract_once_mode_bypasses_idle_and_schedule_gates.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added --once CLI flag: parses in cli.rs, runs a single jitter::perform in main.rs without signal handlers, logs once=true in startup message. Updated docs/CLI_CONTRACT.md §13 and help text. Tests cover parsing and dry-run/live single-jitter behavior. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
