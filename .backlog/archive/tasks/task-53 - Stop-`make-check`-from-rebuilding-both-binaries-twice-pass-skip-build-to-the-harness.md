---
id: TASK-53
title: >-
  Stop `make check` from rebuilding both binaries twice (pass --skip-build to
  the harness)
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
labels:
  - code-audit-r2
  - tooling
dependencies: []
references:
  - 'Makefile:44-47'
  - 'tools/comparison/compare.sh:11'
priority: low
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TOOLING. The Makefile `check` target (line 47: `zig-fmt-check rust-fmt-check zig-build zig-test rust-build rust-test rust-clippy compare`) already builds both binaries via zig-build/rust-build, then the `compare` prerequisite runs tools/comparison/compare.sh with no --skip-build; SKIP_BUILD defaults to 0 (compare.sh:11) so build_binaries() runs `zig build` and `cargo build -q` a SECOND time. The duplicate builds are incremental but redundant in CI.

FIX: make `check` invoke the harness with --skip-build — add a `compare-skip-build:` target running `tools/comparison/compare.sh --skip-build` and use it in `check` in place of `compare`. Keep the standalone `compare` target building (it has no prior build step). NOTE: Makefile is also edited by the LICENSE-sync-guard task — serialized to avoid a conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 `make check` runs the comparison harness with --skip-build (no second zig/cargo build)
- [ ] #2 `make check` still passes all checks; standalone `make compare` still builds and passes
<!-- AC:END -->
