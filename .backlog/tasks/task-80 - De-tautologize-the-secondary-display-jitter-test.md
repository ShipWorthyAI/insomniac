---
id: TASK-80
title: De-tautologize the secondary-display jitter test
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:17'
labels:
  - tests
milestone: m-1
dependencies:
  - TASK-76
ordinal: 80000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the tautological assertion in the secondary-display jitter test with literal expected values for the global->display-local subtraction. Supersedes former task-50.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Test asserts concrete expected coordinates, not a restated computation
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced tautological global_to_display_local re-derivation in secondary_display_jitters_within_local_bounds with literal expected local coordinates (58,498) and (60,500) for seed 12345 at global (1500,500) on origin (1440,0); added global_to_display_local_for_secondary_display unit test in mouse.rs. Verified with mise exec -- cargo test -p insomniac-core secondary_display (2 passed) and jitter (11 passed).
<!-- SECTION:FINAL_SUMMARY:END -->
