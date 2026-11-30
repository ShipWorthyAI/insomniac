---
id: TASK-20
title: Expand Rust CLI and jitter tests to match Zig behavior classes
status: Done
assignee: []
created_date: '2026-06-27 20:13'
updated_date: '2026-06-27 20:16'
labels:
  - rust
  - testing
dependencies:
  - TASK-14
priority: medium
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-14 AC#4: Rust has fewer CLI parse-error and jitter dry-run/live tests than Zig.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rust cli tests cover help flags, unknown args, missing interval
- [x] #2 Rust jitter tests cover dry-run skip-move and live restore-position
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added parse_help_flags, reject_unknown_arguments, reject_missing_interval_value in cli.rs; dry_run_skips_cursor_movement and live_jitter_moves_cursor_twice_and_restores_position in jitter.rs. cargo test: 31 passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Expanded Rust unit tests to mirror Zig cli.zig and jitter.zig behavior classes: CLI now covers --help/-h, unknown args, and missing --interval; jitter now covers dry-run skip-move and live restore-position via mock MouseApi. Verified with cargo test (31 passed).
<!-- SECTION:FINAL_SUMMARY:END -->
