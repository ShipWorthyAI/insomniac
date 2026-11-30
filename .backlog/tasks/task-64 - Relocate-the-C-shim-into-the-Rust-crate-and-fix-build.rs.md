---
id: TASK-64
title: Relocate the C shim into the Rust crate and fix build.rs
status: Done
assignee: []
created_date: '2026-06-28 06:27'
updated_date: '2026-06-28 15:07'
labels:
  - consolidation
  - tooling
milestone: m-0
dependencies: []
ordinal: 64000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Move zig/c/insomniac_cg.{c,h} into crates/insomniac/csrc/ and update build.rs to compile from the crate-local path (including rerun-if-changed). Must land before zig/ is deleted. Supersedes former task-52.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 C shim sources live under crates/insomniac/csrc/
- [x] #2 build.rs no longer references ../../zig/c
- [x] #3 cargo build compiles and links the shim
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Relocated insomniac_cg.{c,h} to crates/insomniac/csrc/; build.rs now uses manifest_dir.join("csrc"). Verified: cargo build -p insomniac and cargo test -p insomniac (43 tests, including cursor_read_uses_null_source_c_shim).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Moved C shim sources into crates/insomniac/csrc/ and pointed build.rs at the crate-local path with rerun-if-changed. Removed ../../zig/c dependency from Rust build. Verified cargo build and cargo test -p insomniac (43 passed).
<!-- SECTION:FINAL_SUMMARY:END -->
