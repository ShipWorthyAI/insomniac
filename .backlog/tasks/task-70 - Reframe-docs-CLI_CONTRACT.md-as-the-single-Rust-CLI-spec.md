---
id: TASK-70
title: Reframe docs/CLI_CONTRACT.md as the single Rust CLI spec
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:11'
labels:
  - docs
milestone: m-0
dependencies: []
ordinal: 70000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Strip cross-implementation / parity language; keep it as the Rust CLI behavior spec. Reconcile the JSON-numeric error wording and the CGEventCreateFailed read/move label. Supersedes former task-57.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No Zig-vs-Rust parity language remains
- [x] #2 JSON numeric error and CGEventCreateFailed wording match the Rust impl
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Reframed CLI_CONTRACT.md as the Rust CLI spec: removed Zig/parity language, split JSON (JsonParse) vs TOML/YAML (InvalidNumber) numeric errors, and scoped CGEventCreateFailed to the cursor read path.
<!-- SECTION:FINAL_SUMMARY:END -->
