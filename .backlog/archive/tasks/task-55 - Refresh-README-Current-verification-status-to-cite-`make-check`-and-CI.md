---
id: TASK-55
title: Refresh README 'Current verification status' to cite `make check` and CI
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
labels:
  - code-audit-r2
  - docs
dependencies: []
references:
  - 'README.md:159-167'
  - 'Makefile:47'
  - .github/workflows/ci.yml
priority: low
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS. README.md 'Current verification status' section (lines ~159-167, headed "As of the latest Backlog tasks:") lists only TASK-13 (Zig), TASK-14 (Rust), TASK-15 (comparison) and omits the round-1 canonical gate `make check` (zig-fmt-check, rust-fmt-check, build, test, rust-clippy, compare — Makefile:47) and the GitHub Actions workflow that runs it (.github/workflows/ci.yml). The backlog now goes well past TASK-15, so the "As of the latest Backlog tasks" framing mis-dates the surface.

FIX: update the section to reference the `make check` gate (fmt/clippy/build/test/compare) and CI, and drop/rephrase the TASK-13/14/15 pinning so it no longer presents those as "the latest" verification surface. NOTE: README.md is also edited by the tests/contract doc-accuracy task — serialized to avoid a conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The status section mentions `make check` (covering fmt/clippy/compare) and CI (.github/workflows/ci.yml)
- [ ] #2 It no longer presents TASK-13/14/15 as 'the latest' verification surface
<!-- AC:END -->
