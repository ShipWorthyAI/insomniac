---
id: TASK-60
title: Add a guard that LICENSE and zig/LICENSE stay byte-identical
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - packaging
  - tooling
dependencies: []
references:
  - LICENSE
  - zig/LICENSE
  - zig/build.zig.zon
  - 'Makefile:47'
priority: low
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PACKAGING / HYGIENE. Two byte-identical LICENSE files exist: ./LICENSE and ./zig/LICENSE (both 1078 bytes, same md5). zig/LICENSE is required because zig/build.zig.zon `.paths` lists "LICENSE" relative to the zig build root, so the Zig package needs its own copy. They are currently in sync, but nothing verifies it, so editing one (e.g. the copyright year) would silently diverge.

FIX: add a lightweight sync guard — a Makefile target (e.g. `license-check:` running `diff -q LICENSE zig/LICENSE`) wired into the `check` gate. Keep it minimal. NOTE: depends on TASK-53 (both edit the Makefile, including the `check` target) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A check fails when LICENSE and zig/LICENSE differ (verify by temporarily editing one)
- [ ] #2 The guard runs as part of `make check`; `make check` passes while the two files match
<!-- AC:END -->
