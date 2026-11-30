---
id: TASK-10
title: Guard interval overflow and unreasonable intervals
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:55'
labels:
  - zig
  - config
  - bug
dependencies:
  - TASK-9
priority: medium
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add validation for interval values so converting minutes to nanoseconds cannot overflow or wrap under any optimization mode.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Interval validation rejects zero and values above a documented maximum
- [x] #2 intervalToNanos uses checked arithmetic or receives only a proven-safe interval type
- [x] #3 CLI/config errors for invalid intervals are user-readable
- [x] #4 Tests cover zero, maximum allowed, and overflow-sized values
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define max_interval_minutes constant (u64-safe). 2. Extend validate() and parseInterval/parseUnsigned with max check. 3. Use std.math.mul for checked intervalToNanos. 4. Add user-readable errors. 5. Add tests and update CLI_CONTRACT.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added max_interval_minutes=307445734 (u64-safe). validate() rejects 0 and overflow-sized values. intervalToNanos uses std.math.mul. CLI rejects >max at parse; main prints readable InvalidInterval message. Tests: zig test src/config.zig and zig test src/cli.zig (11+13 passed). Full zig build test blocked by pre-existing CGDisplayNearestToPoint C error.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Guarded interval overflow: max 307445734 minutes, checked nanosecond conversion, readable errors, tests for zero/max/overflow, CLI_CONTRACT.md updated.
<!-- SECTION:FINAL_SUMMARY:END -->
