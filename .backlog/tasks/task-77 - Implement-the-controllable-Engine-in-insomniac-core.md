---
id: TASK-77
title: Implement the controllable Engine in insomniac-core
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:15'
labels:
  - core
milestone: m-1
dependencies:
  - TASK-76
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add an engine module: EngineConfig, Engine::spawn -> EngineHandle (stop/join/is_running), a per-engine Arc<AtomicBool> stop flag, interruptible 1s-slice sleep, and an event sink (EngineEvent: Jittered/DryRun/Error/Stopped). Reuse jitter::perform and config::interval_to_nanos. Extract the loop currently inline in the CLI main.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Engine runs the jitter loop on a background thread
- [x] #2 EngineHandle can stop and join cleanly
- [x] #3 Consumers receive jitter/dry-run/error/stopped events
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added engine.rs with EngineConfig, Engine::spawn, EngineHandle (stop/join/is_running), per-engine Arc<AtomicBool> stop flag, 1s-slice interruptible sleep, EventSink trait, and EngineEvent (Jittered/DryRun/Error/Stopped). Six engine tests added. cargo test: 49 passed (13 insomniac + 36 insomniac-core).

Verified 2026-06-28: all 11 engine tests pass; AC #1–#3 satisfied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented controllable Engine in insomniac-core: background jitter loop via Engine::spawn, EngineHandle stop/join/is_running with per-engine stop flag, interruptible 1s-slice sleep, and EventSink/EngineEvent for consumers. CLI loop unchanged (TASK-78). Verified with cargo test (83 passed: 26 insomniac + 57 insomniac-core).
<!-- SECTION:FINAL_SUMMARY:END -->
