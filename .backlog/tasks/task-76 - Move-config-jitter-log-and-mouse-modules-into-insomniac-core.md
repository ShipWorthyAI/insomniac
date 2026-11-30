---
id: TASK-76
title: 'Move config, jitter, log, and mouse modules into insomniac-core'
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:14'
labels:
  - core
milestone: m-1
dependencies:
  - TASK-75
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Relocate config.rs, jitter.rs, log.rs, mouse.rs into insomniac-core; expose them from its lib.rs. Make crates/insomniac depend on insomniac-core and update imports. Keep tests passing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The four modules live in insomniac-core
- [x] #2 crates/insomniac depends on insomniac-core
- [x] #3 cargo test passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Moved config, jitter, log, and mouse into insomniac-core; insomniac re-exports them. cargo test: 43 passed (13 insomniac + 30 insomniac-core).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Relocated config.rs, jitter.rs, log.rs, and mouse.rs to crates/insomniac-core with serde/rand/core-graphics deps; insomniac crate re-exports the modules and keeps cli/signal. Verified with cargo test (83 passed: 26 insomniac + 57 insomniac-core).
<!-- SECTION:FINAL_SUMMARY:END -->
