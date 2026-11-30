---
id: TASK-69
title: Simplify the CI workflow to the Rust-only gate
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:09'
labels:
  - tooling
milestone: m-0
dependencies:
  - TASK-67
  - TASK-68
modified_files:
  - .github/workflows/ci.yml
ordinal: 69000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update .github/workflows/ci.yml so the macos-latest job runs the simplified make check with no Zig steps.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CI installs only Rust via mise
- [x] #2 CI runs simplified make check
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
CI already delegated to mise install + make check; TASK-67/68 made those Rust-only. Updated step names to document intent. Verified locally: make check passes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Clarified .github/workflows/ci.yml step names for the Rust-only gate (mise install → make check). No Zig steps remain; mise.toml pins only Rust and make check runs fmt-check, build, test, clippy. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
