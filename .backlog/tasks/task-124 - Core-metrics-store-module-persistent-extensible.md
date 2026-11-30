---
id: TASK-124
title: 'Core metrics store module (persistent, extensible)'
status: Done
assignee: []
created_date: '2026-06-30 01:26'
updated_date: '2026-06-30 02:01'
labels:
  - core
milestone: m-5
dependencies: []
ordinal: 123000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
New insomniac-core 'metrics' module owning a versioned Metrics struct + metrics.json persistence, mirroring runtime_status.rs. Pure file IO + methods + average helper; no global mutable state (callers own serialization).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Metrics { schema_version: u32, total_blinks: u64, session_count: u64 }, every field #[serde(default)], NO deny_unknown_fields; load() returns defaults on missing/corrupt; save() is crash-safe atomic write (temp + rename)
- [x] #2 record_blink(), record_session_start(), average_blinks_per_session() (guards div-by-zero), metrics_file_path_from_home(Option<OsString>) for testable paths
- [x] #3 Unit tests in temp dir (never real HOME): missing-file defaults, round-trip, forward-compat unknown field, average math
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Implement core metrics persistence as the base usage-metrics primitive. Commit this task independently on main after tests/checks pass.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f163e-6dac-7650-8cf9-79bf9f67dfdf (Descartes the 5th) to complete TASK-124 as one commit on main.

Implemented insomniac-core metrics persistence with versioned serde defaults, tolerant missing/corrupt loads, atomic temp-file rename saves, HOME-derived path helper, and hermetic unit coverage. Verified with mise exec -- cargo test -p insomniac-core metrics; mise exec -- cargo test -p insomniac-core; make check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the insomniac-core metrics module with versioned persistent Metrics, record helpers, average calculation, HOME-derived metrics path, tolerant load defaults, and crash-safe temp-file rename saves. Verified targeted metrics tests, full insomniac-core tests, and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
