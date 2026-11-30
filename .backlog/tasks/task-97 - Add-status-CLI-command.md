---
id: TASK-97
title: Add --status CLI command
status: Done
assignee: []
created_date: '2026-06-28 13:52'
updated_date: '2026-06-28 15:32'
labels: []
dependencies: []
references:
  - FUTURE.md
documentation:
  - docs/CLI_CONTRACT.md
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a --status flag that prints current effective config and engine state (running/stopped, next jitter time when running) to stdout and exits without starting the loop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 --status prints effective interval, dry_run, and verbose settings
- [x] #2 When another insomniac instance is running, --status reports running state and next jitter ETA if available
- [x] #3 CLI help and docs/CLI_CONTRACT.md document --status output format
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added runtime_status module writing status.json under Application Support. CLI --status prints key/value lines per contract §14; live instances report next_jitter_in via pid check. CLI and menubar update/clear status on start, jitter, and stop. Tests cover output format. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
