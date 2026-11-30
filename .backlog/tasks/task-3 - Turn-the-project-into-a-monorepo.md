---
id: TASK-3
title: Turn the project into a monorepo
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:49'
labels:
  - foundation
  - monorepo
dependencies:
  - TASK-1
priority: high
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Restructure the repository so the existing Zig implementation and the planned Rust implementation can live side by side under one root with shared docs, tooling, and verification commands.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The repo has a clear monorepo layout with separate package/app directories for Zig and Rust implementations
- [x] #2 Existing Zig source, build metadata, and docs are moved or referenced without losing behavior
- [x] #3 Root-level commands document how to build and test each implementation
- [x] #4 The layout leaves room for shared contract tests and comparison tooling
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Move Zig package to zig/ (build.zig, build.zig.zon, src/). 2. Add crates/insomniac Rust placeholder. 3. Add tests/contract and tools/comparison placeholders. 4. Update root README, .gitignore, mise if needed. 5. Verify zig build/test from zig/.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Moved build.zig, build.zig.zon, and src/ to zig/. Added crates/insomniac Rust placeholder with workspace Cargo.toml. Added tests/contract/ and tools/comparison/ placeholders. Updated README, Makefile, .gitignore, PLAN.md. Verified: cargo build/test pass; zig build fails on 0.16.0 build-script APIs (pre-existing, TASK-5).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Restructured repo into monorepo: zig/ (Zig impl), crates/insomniac/ (Rust placeholder), tests/contract/, tools/comparison/, docs/CLI_CONTRACT.md at root. Root README and Makefile document make zig-build, make zig-test, make rust-build, make rust-test. Zig sources unchanged under zig/src/; Rust placeholder builds. Zig build still blocked by TASK-5 compatibility.
<!-- SECTION:FINAL_SUMMARY:END -->
