---
id: TASK-79
title: Make the live cursor-read test hermetic and env-gated
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:16'
labels:
  - tests
milestone: m-1
dependencies:
  - TASK-76
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The mouse.rs test that calls the real CGEventCreate(NULL) shim should be skipped unless an opt-in env var is set, so the suite is hermetic in CI/headless. Supersedes former task-47.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Default cargo test does not call the live CG shim
- [x] #2 An env gate opts into the live read test
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Gated cursor_read_uses_null_source_c_shim behind INSOMNIAC_LIVE_CURSOR=1; default cargo test returns early without calling get_cursor_position.
<!-- SECTION:FINAL_SUMMARY:END -->
