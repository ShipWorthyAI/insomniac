---
id: TASK-110
title: Session timer showing how long Insomniac has been active
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:42'
labels:
  - menubar
milestone: m-4
dependencies:
  - TASK-104
  - TASK-106
ordinal: 109000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Record the session start time when the engine starts; display elapsed active time (Active for h:mm:ss) in the tray status line and the settings window; reset/clear it when the engine stops. Implements production issue #6. Build on R1's main-thread UI seam and R6's settings layout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tray and settings show elapsed active session time
- [x] #2 Timer resets when the engine stops and starts
- [x] #3 Timer updates are applied on the main thread
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented active session elapsed timer: tray status and settings now show Active for h:mm:ss, reset on stop/restart, update through the existing main-thread UI apply path, and include focused status formatting/reset tests. Verified with cargo fmt, cargo check -p insomniac-menubar, cargo test -p insomniac-menubar, cargo clippy -p insomniac-menubar --all-targets -- -D warnings, static settings UI evidence, and agent-browser active-state render QA.
<!-- SECTION:FINAL_SUMMARY:END -->
