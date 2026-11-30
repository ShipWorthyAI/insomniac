---
id: TASK-30
title: 'Rust: enforce strict digit-only integer grammar in CLI and config parsers'
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:18'
labels:
  - code-audit
  - bug
  - parity
  - rust
dependencies:
  - TASK-21
references:
  - 'crates/insomniac/src/cli.rs:79-85'
  - 'crates/insomniac/src/config.rs:261-263'
priority: high
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PARITY FIX (Rust). Make Rust's interval parsing reject leading '+' (and keep rejecting underscores) so it matches the canonical grammar from TASK-21 (and matches Zig). Today crates/insomniac/src/cli.rs parse_interval (value.parse::<u32>(), line 79-85) accepts '+5'=>5, and crates/insomniac/src/config.rs parse_unsigned (line 261-263) likewise — diverging from Zig.

Add a guard before .parse() in both: `if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) { return Err(...) }` using the existing error (cli: ParseError::InvalidValue; config: ConfigError::InvalidNumber). Keep the max-interval bound check in parse_interval.

DEPENDS ON TASK-21 (canonical grammar must be written into the contract first). Runs in parallel with the Zig fix (TASK-29).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 crates/insomniac/src/cli.rs parse_interval and crates/insomniac/src/config.rs parse_unsigned reject '+5','1_000',' 5','5 ', and empty, returning InvalidValue (CLI) / InvalidNumber (config); '1000' still parses to 1000 and overflow still errors
- [x] #2 Rust unit tests added in cli.rs and config.rs covering '1_000','1__0','+5',' 5','5 ','' all error and '1000' parses to 1000
- [x] #3 cargo test passes; cargo clippy emits no new warnings; cargo fmt --check passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented digit-only guards in parse_interval and parse_unsigned. Added CLI and config unit tests. cargo test: 39 passed. Changed files pass rustfmt --check. No new clippy warnings in cli.rs/config.rs.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added is_empty/ascii_digit guards before u32 parse in cli.rs parse_interval (InvalidValue) and config.rs parse_unsigned (InvalidNumber). Unit tests cover 1_000, 1__0, +5, whitespace, empty, and plain 1000. Verified with cargo test (39 pass).
<!-- SECTION:FINAL_SUMMARY:END -->
