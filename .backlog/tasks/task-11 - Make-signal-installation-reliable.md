---
id: TASK-11
title: Make signal installation reliable
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:51'
labels:
  - zig
  - signals
  - bug
dependencies:
  - TASK-3
  - TASK-4
modified_files:
  - zig/src/signal.zig
priority: medium
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace ignored signal registration results with reliable signal setup that reports installation failures and preserves graceful shutdown behavior.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SIGINT and SIGTERM registration failures are detected and returned
- [x] #2 The implementation uses sigaction or an equivalently reliable platform API
- [x] #3 Signal tests cover request/reset behavior and installation error handling where feasible
- [x] #4 The main loop still exits promptly after a stop request
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Replace c.signal with sigaction and return errors on failure. 2. Add tests for request/reset and install error paths. 3. Verify zig build test and commit.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Replaced c.signal with sigaction; registerSignal returns SignalInstallFailed on non-zero result. Added tests for install success, invalid signum, and reset. zig build test passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced unreliable c.signal registration with sigaction in zig/src/signal.zig. SIGINT/SIGTERM install failures now return SignalInstallFailed. Added tests for request/reset, successful install, and invalid signum error path. Verified with zig build test. main.zig unchanged — try signal.install() already propagates errors and sleepWithStop polls stop flag every second.
<!-- SECTION:FINAL_SUMMARY:END -->
