---
id: TASK-12
title: Fix CLI option ownership and leak checks
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:59'
labels:
  - zig
  - cli
  - cleanup
dependencies:
  - TASK-4
  - TASK-6
priority: low
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Clean up allocated CLI option data and make allocator leak checks meaningful for the Zig executable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CliOptions owns and releases duplicated config path data when parseProcessArgs allocates it
- [x] #2 main handles GeneralPurposeAllocator deinit status instead of discarding leak information silently
- [x] #3 parseArgs for tests remains allocation-free or clearly documents borrowed input semantics
- [x] #4 Tests cover config path parsing without introducing leaks
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add CliOptions.deinit to free duplicated config_path. 2. Defer options.deinit in main after parseProcessArgs. 3. Document parseArgs borrowed semantics. 4. Add leak-free config path tests. 5. Fix Zig 0.16 API issues in cli.zig if needed.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: zig test src/cli.zig — 16/16 passed (includes 3 new leak/ownership tests). zig fmt applied. zig build still blocked by pre-existing config.zig std.fs.cwd() API issue (outside TASK-12 scope).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CliOptions.deinit frees heap-duplicated config_path; parseProcessArgs uses Args.iterateAllocator (Zig 0.16); parseArgs documents borrowed input; main defers options.deinit so process-level DebugAllocator leak checks are meaningful. Verified with zig test src/cli.zig (16/16).
<!-- SECTION:FINAL_SUMMARY:END -->
