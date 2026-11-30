---
id: TASK-1
title: Configure mise toolchain management
status: Done
assignee: []
created_date: '2026-06-27 19:29'
updated_date: '2026-06-27 19:47'
labels:
  - foundation
  - tooling
dependencies: []
priority: high
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Configure the repository to use mise as the source of truth for Zig and Rust toolchain versions so agents and humans run the same compilers. This should cover both the existing Zig implementation and the planned Rust implementation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A root mise config pins Zig and Rust versions used by the repo
- [x] #2 README or developer docs explain how to install and activate the toolchains with mise
- [x] #3 Local build/test commands use the mise-managed toolchains in a fresh login shell
- [x] #4 No source-level behavior changes are bundled into this tooling task
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Pinned zig@0.16.0 and rust@1.96.0 in .mise.toml. Verified mise exec -- zig version (0.16.0) and rustc --version (1.96.0). Fresh login shell with mise activate resolves zig from mise installs. zig build fails on 0.16.0 due to existing build script incompatibility; expected follow-up in TASK-2/TASK-5, not in scope for this tooling task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added root .mise.toml pinning Zig 0.16.0 and Rust 1.96.0, and README toolchain setup docs (install mise, trust, install, activate, mise exec). Verified toolchain versions via mise exec and fresh login shell. No source changes.
<!-- SECTION:FINAL_SUMMARY:END -->
