---
id: TASK-24
title: 'Rust: clear all clippy warnings and relocate misplaced import in main.rs'
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:19'
labels:
  - code-audit
  - tooling
  - rust
dependencies: []
references:
  - 'crates/insomniac/src/jitter.rs:41-48'
  - 'crates/insomniac/src/log.rs:65-67'
  - 'crates/insomniac/src/main.rs:162'
priority: low
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TOOLING (Rust only; lint cleanliness, parity-neutral). `cargo clippy` reports 6 warnings, all cosmetic:
- 4x clippy::unnecessary_cast in crates/insomniac/src/jitter.rs:41,43,46,48 — mag_x/mag_y are already inferred i32, so `mag_x as i32` / `-(mag_x as i32)` are no-op casts.
- 2x clippy::write_with_newline in crates/insomniac/src/log.rs:65,67 — `write!(..., "...\n")?` should be `writeln!` (output bytes unchanged).
Also move the stray `use rand::SeedableRng;` from the bottom of main.rs (line 162) into the import block near the top.

Required so `cargo clippy -- -D warnings` can be gated in CI (see the make-gate task). Output bytes/offsets are unchanged, so Rust still matches Zig and the comparison harness.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 jitter.rs compute_offset uses mag_x/-mag_x/mag_y/-mag_y directly (no 'as i32'); log.rs uses writeln! with the trailing '\n' removed from the format strings, producing byte-identical log output
- [x] #2 'use rand::SeedableRng;' is relocated to the top-of-file import block of main.rs
- [x] #3 'cargo clippy --all-targets' produces zero warnings; 'cargo test' and 'cargo fmt --check' pass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified: cargo clippy --all-targets -- -D warnings (zero warnings), cargo test (39 passed), cargo fmt --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed unnecessary i32 casts in jitter.rs compute_offset, switched log.rs to writeln!, moved SeedableRng import to main.rs top. Ran cargo fmt for trailing-newline and test formatting. Verified with clippy -D warnings, 39 tests, and fmt --check.
<!-- SECTION:FINAL_SUMMARY:END -->
