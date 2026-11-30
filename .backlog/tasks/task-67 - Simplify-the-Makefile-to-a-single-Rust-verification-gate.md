---
id: TASK-67
title: Simplify the Makefile to a single Rust verification gate
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:43'
labels:
  - tooling
milestone: m-0
dependencies:
  - TASK-65
  - TASK-66
modified_files:
  - Makefile
  - crates/insomniac/src/lib.rs
  - crates/insomniac-core/build.rs
  - crates/insomniac-core/src/lib.rs
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Drop zig-* and compare targets. make check becomes fmt-check, build, test, clippy over the Rust workspace (no double build). Supersedes former task-53.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No zig or compare targets remain
- [x] #2 make check runs the Rust-only gate and passes
<!-- AC:END -->



## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed zig-* targets and compare references from Makefile. Renamed rust-* targets to fmt-check, build, test, clippy, run. check runs fmt-check → build → test → clippy (single explicit build). Fixed trailing-newline fmt drift in insomniac and insomniac-core. Verified with make check (43 tests, clippy clean).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Makefile is Rust-only: fmt-check, build, test, clippy, run, and check (no zig or compare targets). make check passes end-to-end.
<!-- SECTION:FINAL_SUMMARY:END -->
