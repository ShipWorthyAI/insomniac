---
id: TASK-36
title: 'Rust: add regression test pinning JSON UnknownField classification'
status: Done
assignee: []
created_date: '2026-06-27 21:39'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - test
  - rust
dependencies:
  - TASK-30
references:
  - 'crates/insomniac/src/config.rs:67-79'
  - 'tools/comparison/compare.sh:457'
priority: low
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROBUSTNESS / TEST (Rust). crates/insomniac/src/config.rs distinguishes a JSON unknown-field error from other parse errors via `json_err.to_string().contains("unknown field")` (config.rs:67-79) — it depends on serde_json's human-readable wording. If that wording ever changes, unknown-field configs would surface as JsonParse instead of UnknownField, diverging from Zig's structural error.UnknownField and breaking the harness's exact-match requirement (compare.sh:457). The integration harness guards this end-to-end, but there is no cargo-level unit test. Add one so a serde wording change fails fast at `cargo test`.

DEPENDS ON TASK-30 (file-contention: also edits config.rs; land after the integer-grammar fix).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Rust unit test in config.rs asserts that loading JSON with an unknown field (e.g. '{"foo":1}') yields ConfigError::UnknownField (not JsonParse)
- [x] #2 cargo test passes; cargo clippy stays clean
<!-- AC:END -->
