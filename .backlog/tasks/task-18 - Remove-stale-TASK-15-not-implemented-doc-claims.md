---
id: TASK-18
title: Remove stale TASK-15 not-implemented doc claims
status: Done
assignee: []
created_date: '2026-06-27 20:13'
updated_date: '2026-06-27 20:14'
labels:
  - docs
dependencies:
  - TASK-16
priority: low
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-16 left TODO.md, PLAN.md, and README intro claiming comparison harness is unimplemented or TASK-15 To Do.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 TODO.md lists make compare as verified (TASK-15 Done)
- [x] #2 PLAN.md comparison section documents make compare, not future tense
- [x] #3 README intro no longer says tools/comparison is reserved/unimplemented
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated TODO.md, PLAN.md, README.md. Verified mise exec -- make compare (18 checks passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed stale TASK-15 not-implemented claims from TODO.md, PLAN.md, and README intro/architecture sections. Comparison harness now documented as implemented via make compare (TASK-15 Done). Verified with mise exec -- make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
