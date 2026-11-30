---
id: TASK-52
title: >-
  Mark the insomniac crate publish=false (build.rs reaches outside the crate
  root)
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - packaging
  - rust
dependencies: []
references:
  - 'crates/insomniac/build.rs:11-13'
  - crates/insomniac/Cargo.toml
priority: low
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PACKAGING (Rust). crates/insomniac/build.rs:11-13 resolves the C shim via manifest_dir.join("../../zig/c") — files OUTSIDE the crate root — then compiles ../../zig/c/insomniac_cg.c (also compiled by `zig build`, a second compile). Because the source lives outside the crate dir, `cargo package` omits it: `cargo package -p insomniac --list` shows build.rs but no zig/c sources, and `cargo package -p insomniac` fails its verify build (clang: no such file or directory: .../target/package/insomniac-0.0.0/../../zig/c/insomniac_cg.c). The crate is an internal v0.0.0 workspace member never intended to be published, so the simplest correct fix is to declare it non-publishable so tooling/CI doesn't attempt packaging.

FIX: add `publish = false` to crates/insomniac/Cargo.toml [package]. (Alternative, if standalone publishing is ever desired: vendor the C shim into the crate and adjust build.rs — out of scope here.) NOTE: Cargo.toml is also edited by the core-foundation removal task — those two are serialized to avoid a conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 crates/insomniac/Cargo.toml declares `publish = false`
- [ ] #2 `mise exec -- cargo build` and `make check` still pass
<!-- AC:END -->
