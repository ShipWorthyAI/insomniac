---
id: TASK-78
title: Refactor the CLI to run on the shared Engine
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:16'
labels:
  - core
milestone: m-1
dependencies:
  - TASK-77
ordinal: 78000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rewrite crates/insomniac main.rs to parse+merge+validate config, spawn the Engine with a logging event sink that reproduces the exact contract stderr lines, and bridge the SIGINT/SIGTERM stop flag to EngineHandle.stop()+join() then log Shutting down. Keep cli.rs and signal.rs in the CLI crate.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CLI uses Engine instead of an inline loop
- [x] #2 Signal handling stops the engine and shuts down cleanly
- [x] #3 INFO/DEBUG log lines are byte-identical to current output
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: grep Engine::spawn in main.rs; cargo test -p insomniac (26 passed); cargo test (83 passed: 26 insomniac + 57 insomniac-core).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Refactored crates/insomniac/src/main.rs to spawn insomniac_core::Engine with CliEventSink for contract-identical INFO/DEBUG/Error stderr lines; main thread polls signal::stop_requested() and calls EngineHandle::stop()+join() before logging Shutting down. Verified with cargo test (83 passed).
<!-- SECTION:FINAL_SUMMARY:END -->
