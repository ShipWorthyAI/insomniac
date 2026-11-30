---
id: TASK-HIGH.1
title: Prevent stale menubar metrics from overwriting CLI metrics
status: Done
assignee: []
created_date: '2026-06-30 19:13'
updated_date: '2026-06-30 19:20'
labels:
  - menubar
  - metrics
  - bug
dependencies: []
modified_files:
  - apps/menubar/src-tauri/src/state/session_metrics.rs
  - apps/menubar/src-tauri/src/state/engine_events.rs
  - crates/insomniac-core/src/metrics.rs
parent_task_id: TASK-HIGH
ordinal: 138000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit found AppState loads metrics.json once and later menubar session/blink saves can write that stale snapshot back to disk. If the CLI updates shared metrics.json while the menubar is running, the next menubar metrics save can erase those CLI increments. Update menubar metrics writes so they merge with or atomically update the current on-disk metrics before saving.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Menubar session-start metrics writes preserve external/CLI increments made after AppState was created
- [x] #2 Menubar live-blink metrics writes preserve external/CLI increments made after AppState was created
- [x] #3 All-time metrics shown in tray/status remain consistent after preserving external increments
- [x] #4 Regression tests cover stale AppState metrics plus an external metrics.json update before menubar session and blink saves
- [x] #5 make check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Replace stale in-memory menubar metrics persistence with disk-merged/atomic update behavior, add regression tests for external CLI updates preserved across session-start and blink writes, run make check, then commit TASK-HIGH.1 on main.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Created from final code-quality audit after TASK-137. Blocking finding: menubar AppState cached all-time metrics can overwrite CLI metrics contributions made while the menubar is running.

Spawned GPT-5.5 high worker 019f19f5-2e81-71c2-9162-fd8dad2a63be (Jason the 5th) to complete TASK-HIGH.1 as one commit on main.

Implemented menubar metrics writes through the core disk-current update helpers so session-start and live-blink writes preserve metrics.json updates made after AppState was created. Refreshed the cached menubar Metrics from the persisted post-update snapshot after successful writes. Verification passed: mise exec -- cargo test -p insomniac-menubar session_metrics --lib; mise exec -- cargo test -p insomniac-menubar engine_events --lib; mise exec -- cargo test -p insomniac-menubar --lib; make check; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Menubar session-start and live-blink metrics now update the current on-disk metrics.json and refresh cached all-time Metrics from the persisted snapshot, preserving external CLI increments while keeping dry-run and config-restart behavior unchanged. Added stale-AppState regression tests for both session and blink writes, verified with targeted menubar tests, make check, and git diff --check.
<!-- SECTION:FINAL_SUMMARY:END -->
