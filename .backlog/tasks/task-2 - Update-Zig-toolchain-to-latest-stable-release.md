---
id: TASK-2
title: Update Zig toolchain to latest stable release
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:49'
labels:
  - foundation
  - zig
  - tooling
dependencies:
  - TASK-1
references:
  - 'https://ziglang.org/download/'
priority: high
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update the repository's Zig toolchain target to the latest stable Zig release. As of 2026-06-27, the official Zig download index lists 0.16.0 as the latest stable release; verify this again at implementation time before pinning.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Official Zig release metadata is checked before changing the pin
- [x] #2 mise and Zig package metadata agree on the chosen stable Zig version
- [x] #3 The update task documents any build failures that remain blocked by follow-up compatibility tasks
- [x] #4 No unrelated source behavior changes are bundled into the version pin update
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified latest stable Zig via https://ziglang.org/download/ and https://ziglang.org/download/index.json on 2026-06-27: 0.16.0 (released 2026-04-13). Master is 0.17.0-dev and is not used.

Toolchain alignment:
- .mise.toml: zig = "0.16.0" (from TASK-1, unchanged)
- zig/build.zig.zon: minimum_zig_version updated from 0.15.2 to 0.16.0
- mise exec -- zig version => 0.16.0

Expected build failures on Zig 0.16.0 (out of scope for TASK-2; blocked on follow-up tasks):
- TASK-5: build.zig API breakage (linkFramework, getEnvVarOwned, openDirAbsolute)
- TASK-6: src/main.zig and src/log.zig stdio API breakage

Validation: cd zig && mise exec -- zig build exits 2 with build.zig errors above; no source compatibility fixes applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned Zig toolchain to latest stable 0.16.0: verified official release metadata, aligned .mise.toml and zig/build.zig.zon, committed 3f23874. Documented expected build.zig failures deferred to TASK-5/TASK-6; no source compatibility changes.
<!-- SECTION:FINAL_SUMMARY:END -->
