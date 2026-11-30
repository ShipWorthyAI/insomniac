---
id: TASK-40
title: >-
  Harness: assert DEBUG is suppressed at the binary level without --verbose
  (§9.1)
status: Done
assignee: []
created_date: '2026-06-27 21:39'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
dependencies:
  - TASK-38
references:
  - 'tools/comparison/compare.sh:491-493'
  - 'docs/CLI_CONTRACT.md:281-288'
priority: low
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (comparison harness). The harness verifies DEBUG appears WITH --verbose (dry_run_verbose_debug) and unit tests cover the Logger gating function, but NOTHING verifies end-to-end that DEBUG is ABSENT when --verbose is not passed. A regression that defaults the Logger to Debug would still pass every existing test. Add an assert_not_contains-style helper (or negated grep) and a scenario running --dry-run (no --verbose) that asserts stderr contains 'INFO Dry run:' but NOT 'DEBUG Cursor from', for both binaries (parity).

Part of the compare.sh serialization chain. DEPENDS ON TASK-38 (file-contention: prior harness task in the chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 compare.sh gains an assert_not_contains-style capability and a non-verbose dry-run scenario asserting 'DEBUG Cursor from' is absent while 'INFO Dry run:' is present, for both binaries
- [x] #2 make compare passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added assert_not_contains helper with --no-parity and dry_run_no_verbose scenarios locking DEBUG suppression without --verbose. Verified with make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
