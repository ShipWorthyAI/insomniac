---
id: TASK-102
title: Deprecate replay-orchestrator-batch.sh
status: Done
assignee: []
created_date: '2026-06-28 14:58'
updated_date: '2026-06-28 15:36'
labels: []
dependencies: []
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The replay script resets already-Done tasks and was rejected as orchestration theater. Mark DEPRECATED and point to orchestrate-prep-task.sh + live subagent flow, or remove if unused.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Script has DEPRECATED header or is deleted
- [x] #2 orchestrate-prep-task.sh remains the supported prep path
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added DEPRECATED header to replay-orchestrator-batch.sh pointing to orchestrate-prep-task.sh as supported prep path.
<!-- SECTION:FINAL_SUMMARY:END -->
