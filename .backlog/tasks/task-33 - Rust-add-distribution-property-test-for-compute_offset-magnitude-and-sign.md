---
id: TASK-33
title: 'Rust: add distribution property test for compute_offset magnitude and sign'
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - test
  - rust
dependencies:
  - TASK-24
references:
  - 'crates/insomniac/src/jitter.rs:188-196'
  - 'docs/CLI_CONTRACT.md:329-338'
priority: low
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (Rust; preventive, no current bug). crates/insomniac/src/jitter.rs's compute_offset_within_range test draws a SINGLE sample and only asserts dx!=0,dy!=0,|dx|<=2,|dy|<=2. Add a many-draw property test (seeded RNG, e.g. 1000 iterations) asserting every sample has |dx| in {1,2} and |dy| in {1,2} and both nonzero, and that across the run all of {+dx,-dx,+dy,-dy,|d|==1,|d|==2} are observed on each axis. Locks the §11.1 offset contract so a gen_range(1..=3), always-positive-sign, or magnitude-0 regression is caught. (Mirror of the Zig test task.)

DEPENDS ON TASK-24 (file-contention: TASK-24 also edits jitter.rs to remove the unnecessary casts; do that first).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new Rust test in jitter.rs loops over a seeded RNG asserting per-sample |dx|,|dy| in {1,2} and nonzero
- [x] #2 Post-loop it asserts both signs and both magnitudes were observed on each axis
- [x] #3 cargo test passes; cargo clippy stays clean
<!-- AC:END -->
