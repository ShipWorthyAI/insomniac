---
id: TASK-123
title: Make the --status contract test hermetic (isolate from shared status.json)
status: Done
assignee: []
created_date: '2026-06-30 01:18'
updated_date: '2026-06-30 01:35'
labels:
  - cli
  - tests
  - bug
milestone: m-4
dependencies: []
ordinal: 122000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
crates/insomniac/src/tests.rs::contract_status_output_format_matches_section_14 calls runtime_status::format_status_lines and asserts 'running: false', but format_status_lines reads the real ~/Library/Application Support/insomniac/status.json. When a real Insomniac.app is running it writes that file with a live pid, so the test reads 'running: true' and fails locally (CI passes because no app runs). Make status reading hermetic/injectable (e.g. parameterize the status file path or the reader) so the test never depends on a live process. Relates to the TASK-108 status.json ownership work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The --status contract test passes regardless of any running Insomniac process
- [ ] #2 Status file path or reader is injectable / isolated in tests
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Made `contract_status_output_format_matches_section_14` hermetic.

Root cause: `format_status_lines` called `read_status()` which reads `~/Library/Application Support/insomniac/status.json`. When a live Insomniac.app was running (pid 77628), `is_process_alive` returned true and the test saw `running: true` instead of `running: false`, causing the assertion to fail.

Fix: added `pub fn format_status_lines_with_runtime(runtime: Option<RuntimeStatus>, cfg: &Config) -> Vec<String>` to `runtime_status.rs`. The existing `format_status_lines` delegates to it (no public API change). Tests pass `None` to always exercise the "not running" branch without touching the filesystem.

Updated `contract_status_output_format_matches_section_14` in `crates/insomniac/src/tests.rs` to call `format_status_lines_with_runtime(None, &cfg)` directly. Also updated the internal `format_status_lines_when_no_runtime_file` unit test in `runtime_status.rs` to use the same hermetic helper.

`make check` passes: 92 tests, clippy -D warnings clean, fmt clean. The test is now stable regardless of whether a live instance is running.
<!-- SECTION:FINAL_SUMMARY:END -->
