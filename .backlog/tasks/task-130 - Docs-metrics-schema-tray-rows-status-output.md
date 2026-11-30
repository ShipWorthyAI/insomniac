---
id: TASK-130
title: 'Docs: metrics schema, tray rows, --status output'
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:45'
labels:
  - docs
milestone: m-5
dependencies:
  - TASK-128
  - TASK-129
  - TASK-122
ordinal: 129000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Document metrics.json schema/versioning, the tray Blinks rows, and the new --status lines, in Blink terms.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 README/PLAN/FUTURE describe the feature and extensible schema (version field, forward-compat, atomic write, cross-process last-writer-wins caveat)
- [x] #2 docs/CLI_CONTRACT.md updated for the new --status lines; no stale 'jitter' wording introduced
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Document metrics.json schema/versioning, tray Blinks rows, and new --status metrics output in Blink terminology. Commit TASK-130 independently on main after docs verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f1668-af88-7a31-afc8-92e3fe7d24ec (Hume the 5th) to complete TASK-130 as one commit on main.

Validation passed: rg -n "jitter" README.md PLAN.md FUTURE.md docs/CLI_CONTRACT.md returned no matches; make check passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Documented the Blink metrics store, schema/versioning behavior, tray Blink metric rows, and --status metric lines in README.md, PLAN.md, FUTURE.md, and docs/CLI_CONTRACT.md. Verified the touched docs contain no stale jitter wording and the full make check gate passes.
<!-- SECTION:FINAL_SUMMARY:END -->
