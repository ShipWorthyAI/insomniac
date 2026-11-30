---
id: TASK-44
title: 'Harness: add cross-impl scenarios for missing config file and malformed JSON'
status: Done
assignee: []
created_date: '2026-06-27 21:40'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
dependencies:
  - TASK-22
  - TASK-42
references:
  - 'tools/comparison/compare.sh:370-414'
  - 'docs/CLI_CONTRACT.md:193-208'
priority: low
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (comparison harness). The harness covers JSON unknown-field but never missing-file or malformed (syntax-error) JSON, and the existing assert_cross_impl helper is invoked NOWHERE. Add scenarios per the policy chosen in TASK-22. If divergence is accepted: a missing config file (valid extension) gives Zig 'Error: FileNotFound' and Rust 'Error: Io'; malformed JSON gives Zig 'SyntaxError' and Rust 'JsonParse' — use assert_cross_impl. If TASK-22 converges the identifiers, use exact-match instead. Tie the malformed-JSON fixture content to its expected Zig identifier.

DEPENDS ON TASK-22 (policy decision) and TASK-42 (file-contention: prior harness task in the compare.sh chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 compare.sh adds a missing-config-file scenario (--config to a nonexistent .json) asserting exit 1 and the per-decision identifiers (assert_cross_impl 'Error: FileNotFound' 'Error: Io' if divergence accepted)
- [x] #2 A fixtures/malformed.json (content yielding Zig 'SyntaxError', e.g. '{ this is not json') plus a scenario asserting exit 1 and the per-decision identifiers (assert_cross_impl 'Error: SyntaxError' 'Error: JsonParse')
- [x] #3 Neither binary leaks a runtime stack trace on these inputs (stderr is only the Error line)
- [x] #4 make compare passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added malformed.json fixture and assert_cross_impl scenarios for missing config (FileNotFound/Io) and malformed JSON (SyntaxError/JsonParse) with single-line stderr guard. Verified with make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
