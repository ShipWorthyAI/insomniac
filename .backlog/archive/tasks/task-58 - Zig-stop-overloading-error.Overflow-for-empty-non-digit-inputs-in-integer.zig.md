---
id: TASK-58
title: 'Zig: stop overloading error.Overflow for empty/non-digit inputs in integer.zig'
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - robustness
  - zig
dependencies: []
references:
  - 'zig/src/integer.zig:5-16'
  - 'zig/src/cli.zig:143'
  - 'zig/src/config.zig:182-184'
priority: low
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROBUSTNESS / CLARITY (Zig). zig/src/integer.zig parseUnsignedDigits returns the single `error.Overflow` for three semantically distinct failures: empty string (line 6), non-digit byte (line 10), and genuine numeric overflow (lines 12-13) — so the identifier is misleading. Both current callers remap it (cli.zig:143 -> ParseError.InvalidValue; config.zig:182-184 parseUnsigned -> error.InvalidNumber), so there is NO user-facing leak today. The narrow risk: a future caller that forgets to remap would print `Error: Overflow` for an empty/non-numeric value.

FIX: make the error names match the failure — either return a single intentional error (e.g. error.InvalidInteger) for all rejection cases, or split into distinct errors (InvalidCharacter/Empty vs Overflow). Keep the callers mapping to InvalidValue (CLI) and InvalidNumber (config) so user-facing `Error:` strings are unchanged. NOTE: depends on TASK-51 (both edit config.zig) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 parseUnsignedDigits no longer returns error.Overflow for empty or non-digit inputs (renamed to a single intentional error, or split into distinct errors)
- [ ] #2 cli.zig still maps the failure to InvalidValue and config.zig to InvalidNumber; user-facing `Error:` strings for CLI and key/value config parsing are unchanged
- [ ] #3 `cd zig && mise exec -- zig build test` passes and `make compare` still passes
<!-- AC:END -->
