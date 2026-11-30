---
id: TASK-15
title: Add Zig/Rust comparison harness
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 20:10'
labels:
  - rust
  - zig
  - testing
dependencies:
  - TASK-4
  - TASK-13
  - TASK-14
priority: medium
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add a comparison workflow that runs both implementations through the same observable CLI scenarios and reports differences.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The harness exercises help output, invalid CLI arguments, config precedence, dry-run behavior, and representative config files against both binaries
- [x] #2 The harness can be run from a documented root-level command
- [x] #3 Expected implementation differences, if any, are explicitly documented
- [x] #4 The comparison passes in a fresh shell using mise-managed Zig and Rust toolchains
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented tools/comparison/compare.sh with 18 CLI scenarios, fixtures, KNOWN_DIFFERENCES.md, and make compare target. Verified with mise exec -- make compare in fresh minimal env (all checks passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added cross-implementation comparison harness under tools/comparison/: shell script exercises help, CLI errors, config files/precedence, and dry-run logs against zig/zig-out/bin/insomniac and target/debug/insomniac; documents Zig stderr capture, runtime trailers, and relaxed checks for randomized jitter. Root command: make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
