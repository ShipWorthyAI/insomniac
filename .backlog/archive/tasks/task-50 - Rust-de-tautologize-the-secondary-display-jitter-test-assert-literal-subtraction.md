---
id: TASK-50
title: >-
  Rust: de-tautologize the secondary-display jitter test (assert literal
  subtraction)
status: To Do
assignee: []
created_date: '2026-06-28 00:19'
labels:
  - code-audit-r2
  - test
  - rust
dependencies: []
references:
  - 'crates/insomniac/src/jitter.rs:154-192'
  - 'crates/insomniac/src/jitter.rs:244-347'
priority: medium
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST QUALITY (Rust). Same tautology as the Zig jitter test, in the Rust suite. In crates/insomniac/src/jitter.rs (mock ~:171; secondary-display test assertions ~:338-347), the mock move_to records the local coordinate via global_to_display_local(...) and the test recomputes the EXPECTED local with the same global_to_display_local and origin, asserting f(x)==f(x) — proving nothing about the conversion's correctness.

FIX: rewrite the local-coordinate assertions to compare against the subtraction written as a literal independent of the conversion function (read the SECONDARY_DISPLAY_BOUNDS origin constants and use them: recorded local x == target.x - 1440.0, local y == target.y - 0.0), for both the jitter move and the restore move. Keep the clamp/bounds and move-count assertions. (mouse.rs:164-174 already concretely tests global_to_display_local, so this only removes false confidence.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Rust secondary-display jitter test no longer derives expected local values via global_to_display_local; it uses literal subtraction against the display origin constants
- [ ] #2 Existing clamp/bounds and move-count assertions are preserved
- [ ] #3 `mise exec -- cargo test` passes
<!-- AC:END -->
