---
id: TASK-29
title: 'Zig: enforce strict digit-only integer grammar in CLI and config parsers'
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:17'
labels:
  - code-audit
  - bug
  - parity
  - zig
dependencies:
  - TASK-21
references:
  - 'zig/src/cli.zig:141-145'
  - 'zig/src/config.zig:181-183'
priority: high
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
PARITY FIX (Zig). Make Zig's interval parsing reject underscores and leading '+' so it matches the canonical grammar from TASK-21 (and matches Rust). Today zig/src/cli.zig parseInterval (std.fmt.parseUnsigned base 10, line 142) and zig/src/config.zig parseUnsigned (line 181-183) accept '1_000'=>1000 and '1__0'=>10 and reject '+5' — different exit code/behavior from Rust for identical input.

Replace the raw std.fmt.parseUnsigned calls with a shared strict helper: return an error unless the string is non-empty and every byte is '0'..'9' (accumulate with std.math.mul/add; overflow maps to the same identifier). Preserve existing error identifiers: CLI path -> ParseError.InvalidValue; config path -> error.InvalidNumber. Keep the max-interval bound check in cli.parseInterval.

DEPENDS ON TASK-21 (canonical grammar must be written into the contract first).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 zig/src/cli.zig parseInterval and zig/src/config.zig parseUnsigned both reject any input containing '_' or a leading '+' (and any non-digit byte or empty string), returning the existing CLI InvalidValue / config InvalidNumber errors respectively
- [x] #2 Plain digit strings still parse: '1000' => 1000; max '307445734' still validates; overflow still maps to InvalidValue/InvalidNumber
- [x] #3 Zig unit tests added in cli.zig and config.zig asserting '1_000','1__0','+5',' 5','5 ','' all error and '1000' parses to 1000
- [x] #4 zig build test passes and zig fmt --check passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added zig/src/integer.zig with parseUnsignedDigits (strict ASCII digits only, mul/add accumulation). Updated cli.parseInterval and config.parseUnsigned to use it. Added unit tests for 1_000, 1__0, +5, whitespace, and empty in cli.zig; config tests cover post-trim invalid tokens. Verified with zig fmt --check and zig build test (47 pass).
<!-- SECTION:FINAL_SUMMARY:END -->
