---
id: TASK-43
title: Add a GitHub Actions CI workflow running the full verification gate
status: Done
assignee: []
created_date: '2026-06-27 21:40'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - tooling
  - ci
dependencies:
  - TASK-41
references:
  - .mise.toml
  - Makefile
priority: medium
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TOOLING. There is no .github/workflows directory, yet README/TODO assert a "Current verification status" and FUTURE.md wants CI. Nothing automatically enforces fmt/build/test/compare, and for a Zig/Rust parity project an unenforced `make compare` is the highest-risk regression surface. Add a minimal macOS CI workflow (jdx/mise-action to install the pinned zig 0.16.0 + rust 1.96.0 from .mise.toml) that invokes the aggregate gate target from TASK-41. Keep it to one job to start.

DEPENDS ON TASK-41 (the aggregate `make check` target it invokes).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 .github/workflows/ci.yml runs on a macOS runner, installs pinned zig 0.16.0 and rust 1.96.0 via mise, and invokes the aggregate make target (zig fmt-check/build/test, cargo build/test/clippy, make compare)
- [x] #2 The workflow is valid YAML and uses the same pinned toolchain versions as .mise.toml
- [x] #3 Workflow triggers on push and pull_request
<!-- AC:END -->
