---
id: TASK-7
title: Replace fragile CoreGraphics header import
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:52'
labels:
  - zig
  - macos
  - bug
dependencies:
  - TASK-5
priority: high
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Avoid translating the full modern CoreGraphics headers from Zig. Use a stable minimal FFI boundary or C shim for only the cursor and display APIs Insomniac needs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Zig mouse module no longer depends on @cImport of the full CoreGraphics/CoreGraphics.h umbrella header
- [x] #2 Only the required CoreGraphics/CoreFoundation symbols and types are exposed across the FFI boundary
- [x] #3 Mouse module tests compile under the pinned Zig version and current macOS SDK
- [x] #4 The implementation documents any C shim build integration required by the monorepo layout
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add minimal C shim (insomniac_cg.c/h) exposing only cursor/display APIs. 2. Wire shim into zig/build.zig with addCSourceFile and framework links. 3. Replace @cImport in mouse.zig with @import of shim module. 4. Document shim integration in zig/README.md. 5. Verify mouse tests compile under Zig 0.16.0.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added c/insomniac_cg.{h,c} shim with 5 cursor/display wrappers. mouse.zig now @cImports insomniac_cg.h only. build.zig linkMousePlatform() attaches shim once to insomniac module. Verified: zig build test (5/5 steps), zig test src/mouse.zig (1/1 passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced mouse.zig CoreGraphics @cImport with minimal c/insomniac_cg.{h,c} shim exposing 5 cursor/display wrappers and InsomniacCG* types. build.zig linkMousePlatform() compiles and links the shim once on the insomniac module. Documented integration in zig/README.md. Verified zig build test (5/5) and zig test src/mouse.zig (1/1).
<!-- SECTION:FINAL_SUMMARY:END -->
