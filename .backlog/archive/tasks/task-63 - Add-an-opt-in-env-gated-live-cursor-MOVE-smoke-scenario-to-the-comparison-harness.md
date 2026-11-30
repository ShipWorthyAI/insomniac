---
id: TASK-63
title: >-
  Add an opt-in, env-gated live cursor-MOVE smoke scenario to the comparison
  harness
status: To Do
assignee: []
created_date: '2026-06-28 00:21'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - test
  - harness
dependencies: []
references:
  - 'tools/comparison/compare.sh:648-665'
  - 'zig/c/insomniac_cg.c:31-40'
  - 'crates/insomniac/src/mouse.rs:111-125'
priority: low
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP. Every long-running (sigterm) scenario in tools/comparison/compare.sh passes --dry-run (lines ~606, 650, 653, 656, 659, 661, 665; the --config scenarios resolve to fixtures with dry_run:true), so neither binary's production cursor-MOVE path — including the display-local conversion (zig/c/insomniac_cg.c:31-40 and crates/insomniac/src/mouse.rs:111-125) — is ever exercised by `make compare`; the harness only verifies the dry-run log line. So the entire live-move path (and the multi-display fix) has ZERO integration coverage.

FIX: add an OPT-IN live smoke scenario, gated by an env var (e.g. INSOMNIAC_LIVE=1) and SKIPPED by default and in CI, that runs each binary WITHOUT --dry-run under sigterm and asserts the live "Jittered cursor by (dx,dy) px" log line plus cross-impl parity. It should capture and restore the cursor position so it is non-destructive on a dev GUI session. Keep the default check count unchanged when the gate is unset. NOTE: depends on TASK-62 (tail of the compare.sh edit chain) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A live (non-dry-run) move scenario exists in compare.sh but is skipped unless the gating env var (e.g. INSOMNIAC_LIVE) is set
- [ ] #2 Default `make compare` with the gate unset has the same check count and still passes
- [ ] #3 When the gate is set on a GUI session, the scenario asserts the live 'Jittered cursor' line for both impls and restores the cursor
<!-- AC:END -->
