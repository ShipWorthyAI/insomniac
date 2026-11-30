---
id: TASK-46
title: 'Harness: lock cross-binary parity for ''_'' and ''+'' interval inputs'
status: Done
assignee: []
created_date: '2026-06-27 21:40'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
  - parity
dependencies:
  - TASK-29
  - TASK-30
  - TASK-44
references:
  - 'tools/comparison/compare.sh:452-465'
  - tools/comparison/fixtures/
priority: medium
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (comparison harness; locks the fixed integer-grammar parity bug). Add scenarios proving both binaries agree on the now-strict grammar (TASK-29 + TASK-30), covering both the CLI path (--interval) and the config-file path. Must land AFTER both impl fixes because the equality assertions fail while the divergence still exists.

DEPENDS ON TASK-29 (Zig fix) and TASK-30 (Rust fix) — semantic; and TASK-44 (file-contention: tail of the compare.sh serialization chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/comparison/compare.sh gains parity-required scenarios for '--interval 1_000' and '--interval +5' asserting identical exit code (1) and identical 'Error: InvalidValue' stderr across Zig and Rust
- [x] #2 A config fixture (e.g. fixtures/underscore_interval.toml with 'interval = 1_000') plus a scenario asserting both binaries emit identical 'Error: InvalidNumber' exit 1
- [x] #3 make compare passes end-to-end with the new scenarios
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added CLI --interval 1_000/+5 and underscore_interval.toml config scenarios locking strict integer grammar parity. Verified with make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
