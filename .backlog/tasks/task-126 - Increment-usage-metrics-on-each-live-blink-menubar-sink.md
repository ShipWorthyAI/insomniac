---
id: TASK-126
title: Increment usage metrics on each live blink (menubar sink)
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:23'
labels:
  - menubar
milestone: m-5
dependencies:
  - TASK-124
  - TASK-125
  - TASK-122
ordinal: 125000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On a live-move engine event, increment the per-session counter (R2) and persist the all-time total (R1) from the worker thread. Dry-run does NOT count.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 TrayEventSink live-move arm calls record_blink() and persists via core under an Arc<Mutex<Metrics>> owned by AppState; DryRun does not count
- [x] #2 AppState loads Metrics at startup and hands the shared handle to the sink
- [x] #3 Test verifies a live move increments and dry-run does not
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Wire live Blink events to the per-session StatusDisplay counter and persistent Metrics store in the menubar sink. Keep DryRun uncounted. Commit TASK-126 independently on main after verification.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f1652-09e5-7643-8261-036b8bfd36b3 (Boole the 5th) to complete TASK-126 as one commit on main.

Implemented live Blink metrics wiring in the menubar sink: AppState now loads a shared Metrics handle, TrayEventSink increments session and total counts for live Blinked events, and DryRun remains uncounted. Validation passed: mise exec -- cargo test -p insomniac-menubar; mise exec -- make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
AppState now loads core Metrics into an Arc<Mutex<_>> and gives the shared handle to TrayEventSink. Live Blinked events record the per-session StatusDisplay counter, update the all-time Metrics total, and persist via core metrics::save; DryRun events keep the existing countdown/status behavior without counting. Verified with mise exec -- cargo test -p insomniac-menubar and mise exec -- make check.
<!-- SECTION:FINAL_SUMMARY:END -->
