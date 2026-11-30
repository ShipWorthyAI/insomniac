---
id: TASK-25
title: 'Zig: add distribution property test for computeOffset magnitude and sign'
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - test
  - zig
dependencies: []
references:
  - 'zig/src/jitter.zig:64-72'
  - 'docs/CLI_CONTRACT.md:329-338'
priority: low
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (Zig; preventive, no current bug). zig/src/jitter.zig's 'compute offset within range' test draws a SINGLE sample and only asserts dx!=0,dy!=0,|dx|<=2,|dy|<=2 — it would not catch a gen-range(1..=3), always-positive-sign, or magnitude-0 regression. Add a many-draw property test (seeded RNG, e.g. 1000 iterations) that per-sample asserts @abs(dx),@abs(dy) in {1,2} and both nonzero, and post-loop asserts that across the run all of {+dx,-dx,+dy,-dy,|d|==1,|d|==2} were observed. Locks the §11.1 offset contract on the Zig side. (A mirror task exists for Rust.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new Zig test in jitter.zig loops over a seeded RNG asserting per-sample @abs(dx),@abs(dy) in {1,2} and nonzero
- [x] #2 Post-loop it asserts both signs and both magnitudes occurred on each axis
- [x] #3 zig build test passes and zig fmt --check passes
<!-- AC:END -->
