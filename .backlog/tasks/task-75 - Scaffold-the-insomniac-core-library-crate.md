---
id: TASK-75
title: Scaffold the insomniac-core library crate
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:13'
labels:
  - core
milestone: m-1
dependencies:
  - TASK-64
ordinal: 75000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create crates/insomniac-core (lib), add it to workspace members, and move the C shim plus its build.rs into the new crate. Remove the unused direct core-foundation dependency (still linked as a framework). Supersedes former task-59.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 crates/insomniac-core exists and builds as a library
- [x] #2 C shim compiles from inside insomniac-core
- [x] #3 core-foundation is no longer a direct Cargo dependency
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Create crates/insomniac-core (Cargo.toml, src/lib.rs). 2. Move csrc/ and build.rs from insomniac. 3. Add insomniac-core to workspace; insomniac depends on it for shim linking. 4. Remove core-foundation and insomniac build.rs/cc. 5. cargo build and finalize.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Created crates/insomniac-core with build.rs, csrc/, and links=insomniac_cg. Moved shim from insomniac; added workspace member and path dependency. Added #[link] on mouse extern block for static lib propagation. Verified: cargo build and cargo test -p insomniac (43 passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Scaffolded insomniac-core library crate with the C shim and build.rs, added it to the workspace, and pointed insomniac at it for linking. Removed direct core-foundation from insomniac Cargo.toml (framework still linked via shim build.rs). Verified cargo build and 43 tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
