---
id: TASK-21
title: Decide & document the canonical integer grammar for interval (CLI + config)
status: Done
assignee: []
created_date: '2026-06-27 21:36'
updated_date: '2026-06-27 23:15'
labels:
  - code-audit
  - docs
  - parity
dependencies: []
references:
  - docs/CLI_CONTRACT.md
  - 'zig/src/cli.zig:141-145'
  - 'crates/insomniac/src/cli.rs:79-85'
modified_files:
  - docs/CLI_CONTRACT.md
priority: high
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CONTRACT DECISION (docs only; gates the Zig and Rust parser fixes).

CLI_CONTRACT §2.1/§3.6 only says interval text "MUST be parseable as an unsigned 32-bit base-10 integer" without pinning the lexical grammar. This let the two stdlib parsers drift: Zig std.fmt.parseUnsigned accepts underscore digit separators ("1_000"=>1000, "1__0"=>10) and rejects a leading "+", while Rust str::parse::<u32>() rejects "_" and accepts "+5". Confirmed by running both toolchains. Same input => one binary runs, the other errors.

Pick ONE canonical grammar (recommended: one-or-more ASCII digits 0-9 only; no sign, no "+", no underscore/separators, no surrounding whitespace; empty is an error) and write it into the contract so both impl fixes (the Zig and Rust parser tasks that depend on this) share a single source of truth. Applies to BOTH --interval (CLI) and config-file integer values (TOML/YAML key/value and JSON numbers).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CLI_CONTRACT.md §2.1 and §3.6 state the exact accepted interval grammar (one or more ASCII digits 0-9; no leading sign, no underscore/digit separators, no surrounding whitespace; empty is a parse error) and that this grammar is identical for --interval and config integer values
- [x] #2 CLI_CONTRACT.md §7.1 edge-case table gains rows for '--interval 1_000', '--interval 1__0', and '--interval +5' all resolving to InvalidValue (CLI) / InvalidNumber (config)
- [x] #3 The doc names which error identifier is produced on grammar violation in each path (CLI: InvalidValue; config: InvalidNumber)
- [x] #4 No code changes in this task; only docs/CLI_CONTRACT.md is edited
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Document canonical integer grammar in §2.1 (--interval CLI path, InvalidValue). 2. Document same grammar in §3.6 (config integers, InvalidNumber). 3. Add §7.1 edge-case rows for 1_000, 1__0, +5. 4. Commit docs-only change and finalize task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Updated docs/CLI_CONTRACT.md §2.1 (CLI integer grammar + InvalidValue), §3.6 (config integer grammar + InvalidNumber), §7.1 (edge cases for 1_000, 1__0, +5 on CLI and config paths). Docs-only; no code changes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Documented the canonical interval integer grammar in CLI_CONTRACT.md: one-or-more ASCII digits 0-9 only, no sign/underscore/whitespace, empty is error. §2.1 names InvalidValue for CLI grammar violations; §3.6 names InvalidNumber for config violations and states the grammar is identical for --interval and config integers (TOML/YAML/JSON). §7.1 adds edge-case rows for --interval 1_000, 1__0, +5 and matching config forms. Committed docs-only change.
<!-- SECTION:FINAL_SUMMARY:END -->
