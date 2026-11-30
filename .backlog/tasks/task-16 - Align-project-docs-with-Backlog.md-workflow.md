---
id: TASK-16
title: Align project docs with Backlog.md workflow
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 20:03'
labels:
  - docs
  - backlog
dependencies:
  - TASK-13
  - TASK-15
modified_files:
  - README.md
  - PLAN.md
  - TODO.md
  - AGENTS.md
  - Makefile
priority: low
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update README/TODO/PLAN style docs so they reflect the Backlog.md workflow, the monorepo layout, and the current verified state instead of stale completed-task claims.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Docs point contributors to Backlog.md for open work
- [x] #2 Stale claims that all phases are complete are removed or replaced with current verification status
- [x] #3 Build, test, and comparison commands match the final monorepo layout
- [x] #4 Docs mention the Zig and Rust implementations and their intended comparison purpose
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated README, PLAN, TODO, AGENTS, and Makefile help. Verified make zig-build/zig-test/rust-build/rust-test pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Aligned contributor docs with Backlog workflow: README/PLAN/TODO/AGENTS now point to backlog CLI for open work, removed stale all-phases-complete checklist, documented Zig+Rust dual-implementation comparison purpose, and matched build/test commands to monorepo layout. Makefile help no longer calls Rust a placeholder. Verified make zig-build, zig-test, rust-build, rust-test.
<!-- SECTION:FINAL_SUMMARY:END -->
