---
id: TASK-136
title: Harden metrics.json persistence
status: Done
assignee: []
created_date: '2026-06-30 18:44'
updated_date: '2026-06-30 18:55'
labels:
  - core
  - security
  - hardening
dependencies: []
modified_files:
  - crates/insomniac-core/src/metrics.rs
  - crates/insomniac-core/src/metrics/tests.rs
priority: medium
ordinal: 135000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Security review found low-risk metrics persistence hardening gaps: metrics.json is read with read_to_string without a size cap, and save uses a predictable metrics.json.tmp path that can collide across processes or follow a preexisting symlink in a compromised same-user Application Support directory. Keep the current forgiving behavior for missing/corrupt metrics, but make oversized reads and temp-file writes safer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Loading an oversized metrics.json returns default Metrics without excessive memory use or panic
- [x] #2 Saving metrics uses a safer same-directory temporary file strategy that avoids fixed-name collisions
- [x] #3 Existing missing/corrupt/forward-compatible metrics behavior remains unchanged
- [x] #4 Unit tests cover oversized metrics input and concurrent/repeated save temp-file behavior where practical
- [x] #5 make check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Harden Metrics load/save with bounded reads and safer same-directory temp files while preserving forgiving defaults. Commit TASK-136 independently on main after tests and make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19db-acb7-7331-bea2-8d42fa70a943 (Ramanujan the 5th) to complete TASK-136 as one commit on main.

Implemented bounded metrics.json loading and random create_new same-directory temp files. Verification passed: mise exec -- cargo test -p insomniac-core metrics::tests:: -- --nocapture; git diff --check; make check in a clean temporary worktree containing only TASK-136 files. The shared worktree currently has unrelated TASK-135/TASK-138 dirty files that block make check formatting before this task's code is reached.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardened metrics persistence by capping metrics.json reads, preserving default-on-missing/corrupt/oversized behavior, and replacing the fixed metrics.json.tmp write path with random same-directory create_new temp files. Added direct metrics tests for oversized input, repeated saves with an existing fixed temp sentinel, and concurrent saves without temp leftovers. Verified targeted metrics tests, git diff --check, and make check in an isolated clean worktree with only TASK-136 changes.
<!-- SECTION:FINAL_SUMMARY:END -->
