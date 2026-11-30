---
id: TASK-42
title: 'Harness: tie help text to the CLI_CONTRACT §4 source of truth'
status: Done
assignee: []
created_date: '2026-06-27 21:40'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
dependencies:
  - TASK-40
references:
  - 'tools/comparison/compare.sh:48-60'
  - 'docs/CLI_CONTRACT.md:129-147'
priority: low
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (drift guard). Help text is duplicated in FOUR places (CLI_CONTRACT.md §4 block, zig cli.zig printHelp, rust HELP_TEXT, compare.sh HELP_TEXT). The harness already cross-checks zig==rust==compare.sh's copy, but nothing checks any of them against the contract's §4 block, so the contract and the binaries can silently drift apart. Add a guard (a small step run by make compare / CI, or have compare.sh derive HELP_TEXT by extracting the §4 fenced block) that diffs the contract's §4 help block against `insomniac --help` and fails on drift.

Part of the compare.sh serialization chain. DEPENDS ON TASK-40 (file-contention: prior harness task in the chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A guard extracts the help fenced block from docs/CLI_CONTRACT.md §4 and compares it (after normalization) against the binary --help output, failing on any divergence
- [x] #2 The guard is wired into make compare (and thus CI); it passes on the current tree
- [x] #3 If compare.sh keeps a hardcoded HELP_TEXT, the guard cross-checks it against the contract; otherwise HELP_TEXT is derived from the contract
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
HELP_TEXT now derived from CLI_CONTRACT.md §4 via load_contract_help(); assert_contract_help_guard cross-checks both binaries against contract. Wired through make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
