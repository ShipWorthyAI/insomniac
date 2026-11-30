---
id: TASK-27
title: 'Add MIT LICENSE file and fix build.zig.zon .paths (add c/, uncomment LICENSE)'
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - packaging
  - zig
dependencies: []
references:
  - 'zig/build.zig.zon:73-80'
  - 'zig/build.zig:131'
  - Cargo.toml
priority: low
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PACKAGING (low; no runtime/parity impact, no effect on local builds). Two defects:
1. zig/build.zig.zon .paths lists only {"build.zig","build.zig.zon","src"}, OMITTING the c/ shim directory that build.zig requires: addIncludePath(b.path("c")) at build.zig:131,164,178 and addCSourceFile b.path("c/insomniac_cg.c") at :180. Per the .zon comment, only files listed in .paths are kept on disk / hashed when the package is consumed via the Zig package manager — a downstream consumer would receive a tree without c/ and the build would hard-fail. Local builds only work because the files happen to exist on disk.
2. Cargo declares license = "MIT" (workspace, inherited by the crate) but there is NO LICENSE file anywhere, so the MIT claim is unbacked.

Add a top-level MIT LICENSE with a copyright line; add "c" to .paths; uncomment "LICENSE" in .paths.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A top-level LICENSE file with full MIT text and a copyright line exists
- [x] #2 zig/build.zig.zon .paths includes both "c" and "LICENSE"
- [x] #3 zig build still succeeds; a sanity check confirms c/insomniac_cg.c, c/insomniac_cg.h, and LICENSE are all covered by .paths
<!-- AC:END -->
