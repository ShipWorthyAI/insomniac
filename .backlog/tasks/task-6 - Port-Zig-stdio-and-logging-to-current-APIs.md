---
id: TASK-6
title: Port Zig stdio and logging to current APIs
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:51'
labels:
  - zig
  - bug
  - logging
dependencies:
  - TASK-2
  - TASK-3
priority: high
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update stderr/stdout writer usage in the Zig CLI and logger to the APIs available in the pinned Zig toolchain.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 src/main.zig writes parse errors and help output using current stdio APIs
- [x] #2 src/log.zig compiles and preserves info/debug/error gating
- [x] #3 Logger tests assert observable behavior or are replaced with meaningful coverage
- [x] #4 No logging format changes are made unless documented in the shared CLI contract
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update main.zig to std.process.Init + std.Io.File stdio APIs\n2. Update log.zig Logger to hold io and use Io.File.stderr().writer(io, buffer)\n3. Add logTo helper and tests with Writer.Allocating for observable gating\n4. Run zig test on log.zig; note build.zig failures in task notes
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated main.zig to std.process.Init + std.Io.File stdout/stderr writers. Updated log.zig Logger to hold io, use Io.File.stderr().writer(io, buffer), and added logTo() with Allocating writer tests for gating. zig test src/log.zig: 3/3 passed. zig build still fails on cli.zig argsWithAllocator (out of TASK-6 scope; likely TASK-7).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ported Zig stdio/logging to 0.16 APIs: main uses std.process.Init and Io.File writers; Logger stores io and exposes logTo for testable output; three unit tests verify info/debug/error gating without format changes.
<!-- SECTION:FINAL_SUMMARY:END -->
