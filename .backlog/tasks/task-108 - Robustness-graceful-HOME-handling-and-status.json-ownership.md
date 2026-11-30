---
id: TASK-108
title: 'Robustness: graceful HOME handling and status.json ownership'
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:05'
labels:
  - cleanup
milestone: m-4
dependencies: []
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the HOME .expect panics in config_store.rs:6 and runtime_status.rs:18 with graceful fallback (return an error or use a sane default) so a missing HOME cannot crash the app/CLI. Decide and document/namespace the shared ~/Library/Application Support/insomniac/status.json so a running CLI and menubar do not report each other via --status.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Missing HOME does not panic the CLI or the menubar app
- [x] #2 status.json ownership is namespaced or single-instance behavior is documented
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced HOME-dependent runtime status and menubar config path builders with graceful Result-based handling so missing HOME no longer panics; status reads degrade to no runtime status and menubar config load falls back to defaults. Documented shared status.json as the CLI/menubar single-instance status file. Verified with mise exec -- cargo test -p insomniac-core runtime_status, mise exec -- cargo check -p insomniac-menubar, mise exec -- cargo test -p insomniac-menubar config_store, mise exec -- cargo build -p insomniac, and env -u HOME ./target/debug/insomniac --status.
<!-- SECTION:FINAL_SUMMARY:END -->
