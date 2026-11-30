---
id: TASK-57
title: >-
  Reconcile CLI_CONTRACT JSON numeric-error claims and the CGEventCreateFailed
  read/move label
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - docs
  - parity
dependencies: []
references:
  - 'docs/CLI_CONTRACT.md:141'
  - 'docs/CLI_CONTRACT.md:224'
  - tools/comparison/KNOWN_DIFFERENCES.md
priority: low
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS (contract accuracy; no code behavior change). Three fixes:
1. docs/CLI_CONTRACT.md (§6.3, ~line 224) labels CGEventCreateFailed as "(read or move path)", but in BOTH impls CGEventCreate is only on the READ path; move failures surface as CursorMoveFailed (zig/src/mouse.zig:37; crates/insomniac/src/mouse.rs:124). Change to "(cursor read path)".
2. docs/CLI_CONTRACT.md (§3.6, ~line 141) overstates JSON integer-grammar enforcement: it claims JSON +5, 1_000, 1.5 yield InvalidNumber, but +5 and 1_000 are not valid JSON tokens (both impls emit SyntaxError/JsonParse) and 1.5 yields InvalidNumber only in Zig (Rust -> JsonParse). Reword to scope the InvalidNumber guarantee to TOML/YAML key/value integer values; for JSON numeric VALUE errors, state they are implementation-defined per §6.3 with a cross-ref to KNOWN_DIFFERENCES.md.
3. KNOWN_DIFFERENCES.md: list the Zig/Rust identifier pairs for at least the JSON 1.5, negative, and overflow interval cases.

NOTE: depends on TASK-51 (shares compare.sh, and the quoted-string-interval behavior this documents lands there). Edits KNOWN_DIFFERENCES.md, which the stderr-narrative task also edits — that task is serialized after this one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 CLI_CONTRACT.md §6.3 reads '(cursor read path)' for CGEventCreateFailed (move failures attributed to CursorMoveFailed)
- [ ] #2 CLI_CONTRACT.md §3.6 no longer claims JSON +5 / 1_000 / 1.5 uniformly produce InvalidNumber; JSON numeric-value error identifiers are scoped as implementation-defined per §6.3 with a cross-ref to KNOWN_DIFFERENCES.md
- [ ] #3 KNOWN_DIFFERENCES.md lists the Zig/Rust identifier pairs for at least the 1.5, negative, and overflow JSON interval cases
- [ ] #4 `make check` passes
<!-- AC:END -->
