---
id: TASK-81
title: Verify CLI contract behavior is unchanged after the refactor
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:18'
labels:
  - tests
milestone: m-1
dependencies:
  - TASK-78
ordinal: 81000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Spot-check the CLI against docs/CLI_CONTRACT.md sections 4/6/8/9: help, invalid args, config precedence across formats, and dry-run output. Confirm parity with pre-refactor behavior.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Help, error, dry-run, and config-precedence outputs match the contract
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified post-TASK-78 Engine refactor preserves CLI contract behavior. Help output matches §4; added regression tests locking help, parse errors, config precedence across formats, and dry-run/startup log messages. Verified with cargo test (83 passed) and cargo run -p insomniac -- --help.
<!-- SECTION:FINAL_SUMMARY:END -->
