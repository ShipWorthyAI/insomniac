---
id: TASK-4
title: Define the shared CLI behavior contract
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:46'
labels:
  - contract
  - docs
  - testing
dependencies: []
priority: high
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Write a language-neutral contract for the Insomniac CLI so the Zig and Rust implementations can be compared against the same behavior instead of drifting independently.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The contract covers flags, config precedence, help text expectations, errors, exit behavior, dry-run behavior, logging expectations, signal handling, and cursor-jitter semantics
- [x] #2 The contract explicitly defines edge cases for invalid intervals, unknown config keys, malformed config lines, and unsupported config formats
- [x] #3 Both implementation tasks can reference the contract without needing prior conversation context
- [x] #4 The contract avoids implementation-specific requirements unless they affect observable CLI behavior
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read cli.zig, config.zig, main.zig, jitter.zig, log.zig, signal.zig, mouse.zig, README.md 2. Write docs/CLI_CONTRACT.md covering all observable CLI behavior 3. Commit and finalize task
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Created docs/CLI_CONTRACT.md from reference Zig source (cli.zig, config.zig, main.zig, jitter.zig, log.zig, signal.zig, mouse.zig, README.md). Documented current behavior including silent-ignore edge cases for unknown keys and separator-less config lines. Committed as ba77139.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added docs/CLI_CONTRACT.md: a 391-line language-neutral contract covering flags, config precedence (defaults → file → CLI), help text, errors/exit codes, dry-run, logging, SIGINT/SIGTERM handling, and cursor-jitter semantics. Section 7 explicitly defines edge cases for invalid intervals, unknown config keys, malformed key/value lines, and unsupported config formats. Verified against Zig source; committed on main.
<!-- SECTION:FINAL_SUMMARY:END -->
