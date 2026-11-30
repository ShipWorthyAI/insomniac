---
id: TASK-5
title: Fix Zig build script compatibility
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:51'
labels:
  - zig
  - build
  - bug
dependencies:
  - TASK-2
  - TASK-3
priority: high
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repair the Zig build script so the project can be built with the pinned current Zig toolchain and current macOS SDK discovery flow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Framework linking uses the current Zig Build API for modules
- [x] #2 SDKROOT discovery uses APIs available in the pinned Zig version
- [x] #3 Framework search path existence checks use current filesystem APIs
- [x] #4 zig build --help reaches the normal build help instead of failing inside build.zig
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Fix linkFramework to use module API\n2. Fix getEnvVarOwned for SDKROOT discovery\n3. Fix openDirAbsolute for dir existence checks\n4. Verify zig build --help and zig build
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated build.zig for Zig 0.16.0: module.linkFramework, environ_map SDKROOT, process.run with graph.io, Io.Dir.openDirAbsolute. Verified zig build --help exits 0; zig build parses build.zig and reaches compile (source errors remain outside scope).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed zig/build.zig for Zig 0.16.0 by moving framework linking to root_module.linkFramework, SDKROOT discovery to b.graph.environ_map.get with xcrun via std.process.run(b.allocator, b.graph.io, ...), and directory existence checks to std.Io.Dir.openDirAbsolute with b.graph.io. Verified with mise exec -- zig build --help from zig/ (normal help output, exit 0).
<!-- SECTION:FINAL_SUMMARY:END -->
