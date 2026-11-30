---
id: TASK-41
title: Add fmt-check / clippy / aggregate check targets to the Makefile
status: Done
assignee: []
created_date: '2026-06-27 21:39'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - tooling
dependencies:
  - TASK-39
  - TASK-24
references:
  - Makefile
  - 'README.md:93-103'
priority: medium
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TOOLING. README/PLAN/TODO document `zig fmt --check build.zig src/*.zig` as part of the verification gate, but the Makefile (.PHONY: zig-build zig-test zig-run rust-build rust-test rust-run compare help) has no wrapper for it, no `cargo fmt --check`, no `cargo clippy`, and no aggregate target to run the full gate in one command. Add targets: zig-fmt-check, rust-fmt-check, rust-clippy (`cargo clippy -- -D warnings`), and an aggregate `check`/`ci` that runs zig-build, zig-test, rust-build, rust-test, both fmt checks, clippy, and compare. Update the README quick-reference to point at them. Provides a single reproducible verification command (also consumed by the CI task).

DEPENDS ON TASK-39 (zig fmt) and TASK-24 (clippy clean) so that `make check` is GREEN on the current tree when this lands — the aggregate gate uses `-D warnings` and `--check`, which fail until those fixes are in.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Makefile gains zig-fmt-check, rust-fmt-check, rust-clippy, and an aggregate check (or ci/all) target wiring build+test+fmt+clippy+compare, all added to .PHONY and to `make help`
- [x] #2 `make check` runs green on the current tree and fails if any sub-step fails
- [x] #3 README quick-reference is updated to reference the new targets
<!-- AC:END -->
