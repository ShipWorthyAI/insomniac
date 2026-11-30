---
id: TASK-66
title: Delete the comparison harness and contract scenarios
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:08'
labels:
  - consolidation
milestone: m-0
dependencies: []
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Remove tools/comparison/ (compare.sh, fixtures, KNOWN_DIFFERENCES.md) and tests/contract/. These existed only for Zig-Rust parity. Supersedes former task-61.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/comparison/ is removed
- [x] #2 tests/contract/ is removed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: mise exec -- cargo test — 43 tests passed.

Verified: tools/comparison/ and tests/contract/ absent; Makefile/AGENTS.md/README.md/docs/CLI_CONTRACT.md have no compare references; cargo test passed (83 unit tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed tools/comparison/ (compare.sh, fixtures, KNOWN_DIFFERENCES.md) and tests/contract/. Dropped make compare from Makefile and check gate. Cleaned stale references in AGENTS.md, README.md, and docs/CLI_CONTRACT.md (full doc refresh deferred to TASK-67/73). Verified with cargo test (43 passed).
<!-- SECTION:FINAL_SUMMARY:END -->
