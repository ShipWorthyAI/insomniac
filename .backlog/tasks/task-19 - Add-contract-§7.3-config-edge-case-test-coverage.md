---
id: TASK-19
title: Add contract §7.3 config edge-case test coverage
status: Done
assignee: []
created_date: '2026-06-27 20:13'
updated_date: '2026-06-27 20:16'
labels:
  - testing
  - contract
dependencies: []
priority: medium
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CLI_CONTRACT §7.3 defines InvalidNumber/InvalidBoolean cases without tests in Zig, Rust, or compare harness.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Zig and Rust unit tests cover empty interval value, invalid boolean, non-numeric interval
- [x] #2 Optional: compare harness scenarios for representative cases
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added Zig/Rust unit tests for empty interval, invalid boolean, and non-numeric interval (TOML+YAML). Added compare harness fixtures and 3 parity scenarios. Verified: zig build test, cargo test (34 passed), compare.sh --skip-build (21 checks passed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added §7.3 config edge-case tests in zig/src/config.zig and crates/insomniac/src/config.rs covering InvalidNumber (empty interval, non-numeric interval) and InvalidBoolean (dry_run=maybe). Extended comparison harness with fixtures and parity checks for all three contract cases. Verified with zig build test, cargo test, and make compare scenarios.
<!-- SECTION:FINAL_SUMMARY:END -->
