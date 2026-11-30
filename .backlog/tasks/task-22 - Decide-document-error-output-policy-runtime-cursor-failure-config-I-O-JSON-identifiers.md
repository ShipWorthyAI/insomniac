---
id: TASK-22
title: >-
  Decide & document error-output policy: runtime cursor failure + config I/O &
  JSON identifiers
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:15'
labels:
  - code-audit
  - docs
  - parity
dependencies: []
references:
  - 'docs/CLI_CONTRACT.md:193-208'
  - tools/comparison/KNOWN_DIFFERENCES.md
  - 'zig/src/main.zig:99-131'
  - 'crates/insomniac/src/config.rs:44-58'
priority: medium
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CONTRACT DECISION (docs only; gates the Zig runtime-error fix and the cross-impl config harness scenarios).

Three currently-unspecified, divergent error-output behaviors share CLI_CONTRACT §6.3/§7.4 and are decided together to avoid conflicting edits:
1. Runtime cursor-API failure (CGEventCreateFailed/CursorMoveFailed): Rust prints "Error: <name>" then exits 1; Zig exits 1 SILENTLY (bare `try` in main.zig:82 bubbles to a silent process.exit(1)). Identifiers already match, so MANDATE that both print "Error: <name>" to stderr.
2. Missing/unreadable config file: Zig prints the raw OS error name ("Error: FileNotFound", and "IsDir"/"AccessDenied" for other failures) while Rust collapses all read failures to "Error: Io". Decide: converge on one identifier (recommended "Io") or accept the divergence.
3. Malformed (non-unknown-field) JSON: Zig emits content-dependent std.json identifiers (SyntaxError/UnexpectedToken/...) while Rust emits "JsonParse". Per §6.3 this is ALREADY permitted (JSON decoder errors may be implementation-specific), so the likely decision is "accept + document", not a code change.

Record the decisions in CLI_CONTRACT §6.3/§7.4 and list any accepted divergences in KNOWN_DIFFERENCES.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CLI_CONTRACT.md §6.3 states runtime cursor-API failures MUST print a single 'Error: <identifier>' line (CGEventCreateFailed or CursorMoveFailed) to stderr before exiting non-zero, for both implementations
- [x] #2 CLI_CONTRACT.md §7.4 (and §6.3 for JSON) states the chosen policy for missing/unreadable config files and malformed JSON: a mandated shared identifier, or 'implementation-defined' with the specific Zig vs Rust values named
- [x] #3 If divergence is accepted, KNOWN_DIFFERENCES.md gains explicit bullets: missing-file (Zig FileNotFound/IsDir/AccessDenied vs Rust Io) and malformed-JSON (Zig content-dependent vs Rust JsonParse)
- [x] #4 Docs only; no code or harness changes in this task
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Mandate runtime cursor errors print Error: <name> in §6.3. 2. Document config I/O divergence (Zig OS errors vs Rust Io) as implementation-defined. 3. Document malformed JSON as implementation-defined (Zig std.json vs Rust JsonParse). 4. Add KNOWN_DIFFERENCES bullets for accepted divergences.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions: (1) runtime cursor errors MUST print Error: <name> for both impls; (2) config I/O divergence accepted as implementation-defined (Zig OS errors vs Rust Io); (3) malformed JSON divergence accepted (Zig std.json vs Rust JsonParse), UnknownField exact match mandated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Documented error-output policy in CLI_CONTRACT §6.3/§7.4 and KNOWN_DIFFERENCES.md: mandated runtime cursor Error lines, accepted implementation-defined config I/O and malformed JSON identifiers with Zig/Rust values named. Docs only; committed as 30c633f.
<!-- SECTION:FINAL_SUMMARY:END -->
