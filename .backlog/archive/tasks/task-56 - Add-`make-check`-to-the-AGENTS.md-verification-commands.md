---
id: TASK-56
title: Add `make check` to the AGENTS.md verification commands
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
labels:
  - code-audit-r2
  - docs
dependencies: []
references:
  - 'AGENTS.md:24-35'
  - 'Makefile:47'
priority: low
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS (agent guide). AGENTS.md 'Verification commands' block (lines ~24-35) lists only `make zig-build && make zig-test`, `make rust-build && make rust-test`, the two `--help` runs, and `make compare`. It omits `make check` (the canonical gate CI runs), plus `make rust-clippy`, `make zig-fmt-check`, `make rust-fmt-check` — all added/centralized in round 1 (Makefile:47; .github/workflows/ci.yml runs `make check`). An agent following AGENTS.md would skip the fmt/lint/clippy checks the gate enforces and risk a red CI on push.

FIX: add `make check` to the verification block, noted as covering fmt/clippy and matching exactly what CI runs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The AGENTS.md 'Verification commands' block includes `make check`, noted as covering fmt/clippy and matching the CI gate
<!-- AC:END -->
