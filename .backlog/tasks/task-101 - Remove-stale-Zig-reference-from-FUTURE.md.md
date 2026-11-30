---
id: TASK-101
title: Remove stale Zig reference from FUTURE.md
status: Done
assignee: []
created_date: '2026-06-28 14:58'
updated_date: '2026-06-28 15:35'
labels: []
dependencies: []
modified_files:
  - FUTURE.md
ordinal: 100000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After Rust-only consolidation (TASK-65), FUTURE.md still mentions CI against multiple Zig versions. Remove or replace with Rust-relevant packaging CI ideas.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 FUTURE.md has no Zig toolchain references
- [x] #2 make check still passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced stale Zig CI bullet in FUTURE.md with Rust/macOS matrix wording. Verified make check passes.
<!-- SECTION:FINAL_SUMMARY:END -->
