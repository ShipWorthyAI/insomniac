---
id: TASK-59
title: Remove unused direct dependency core-foundation from the Rust crate
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - packaging
  - rust
dependencies: []
references:
  - 'crates/insomniac/Cargo.toml:18-20'
priority: low
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PACKAGING (Rust). crates/insomniac/Cargo.toml:20 declares `core-foundation = "0.10"` under [target.'cfg(target_os = "macos")'.dependencies], but no Rust source references it: `grep -rn core_foundation crates/insomniac/src` returns zero hits, and the C shim's CFRelease is satisfied by the explicit `framework=CoreFoundation` link in build.rs, not by this crate. It is already pulled transitively by core-graphics 0.25 (per Cargo.lock), so the binding remains available but is never imported directly.

FIX: remove the unused direct dependency line. NOTE: depends on TASK-52 (both edit crates/insomniac/Cargo.toml) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The `core-foundation` line is removed from crates/insomniac/Cargo.toml
- [ ] #2 `grep -rn core_foundation crates/insomniac/src` still returns no hits
- [ ] #3 `mise exec -- cargo build` and `mise exec -- cargo test` still pass (transitive dependency keeps it building)
<!-- AC:END -->
