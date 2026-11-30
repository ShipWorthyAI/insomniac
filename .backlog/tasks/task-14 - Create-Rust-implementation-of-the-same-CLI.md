---
id: TASK-14
title: Create Rust implementation of the same CLI
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 20:00'
labels:
  - rust
  - feature
  - cli
dependencies:
  - TASK-1
  - TASK-3
  - TASK-4
priority: high
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Build a Rust version of Insomniac with the same user-visible CLI and behavior as the Zig implementation so the two implementations can be compared directly.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Rust package lives in the monorepo beside the Zig implementation
- [x] #2 The Rust CLI supports the same flags, config formats, precedence rules, dry-run behavior, help surface, and signal behavior defined by the shared contract
- [x] #3 The Rust implementation uses macOS cursor APIs safely and documents any platform-specific permissions or limitations
- [x] #4 Rust tests cover the same behavior classes as the Zig tests
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Implement Rust modules (cli, config, jitter, mouse, signal, log) matching Zig/contract\n2. Wire main.rs with precedence, validation, jitter loop, signals\n3. Add tests mirroring Zig test classes\n4. Verify cargo build/test/help, update README, commit
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: mise exec -- cargo build (clean), cargo test (26 passed), cargo run -- --help (matches contract).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented full Rust CLI in crates/insomniac with modules cli, config, jitter, mouse (core-graphics), signal, log. Matches CLI_CONTRACT for flags, config formats/precedence, dry-run, help, signals, logging, and jitter semantics. 26 tests cover CLI parsing, config edge cases, jitter/clamp/multi-display, logging, signals, integration flow, and mouse rect conversion. Documented macOS cursor API permissions in crate README.
<!-- SECTION:FINAL_SUMMARY:END -->
