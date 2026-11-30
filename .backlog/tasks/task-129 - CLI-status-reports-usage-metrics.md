---
id: TASK-129
title: CLI --status reports usage metrics
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:10'
labels:
  - cli
milestone: m-5
dependencies:
  - TASK-124
ordinal: 128000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Surface all-time metrics in 'insomniac --status'; optionally have the CLI sink contribute to the shared totals (that optional part lands after TASK-122).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 --status prints total_blinks, sessions, and avg_blinks_per_session from core Metrics
- [x] #2 Renders correctly with an empty/zero metrics file (no panic)
- [ ] #3 Optional: CliEventSink increments shared metrics so CLI and menubar share one metrics.json
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Read metrics from core in insomniac --status and render total_blinks, sessions, and avg_blinks_per_session. Commit TASK-129 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f1644-12aa-70e2-8f5a-6ccef6dece47 (Chandrasekhar the 5th) to complete TASK-129 as one commit on main.

Implemented status metrics rendering via insomniac_core::metrics::load() in the existing status formatter. Left optional CliEventSink metrics increments for later to avoid expanding scope into runtime event handling.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented all-time metrics in insomniac --status: total_blinks, sessions, and avg_blinks_per_session now render from the shared metrics.json with zero defaults when missing. Verified with targeted CLI/status tests and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
