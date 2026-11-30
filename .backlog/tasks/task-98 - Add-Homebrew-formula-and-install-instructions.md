---
id: TASK-98
title: Add Homebrew formula and install instructions
status: Done
assignee: []
created_date: '2026-06-28 13:52'
updated_date: '2026-06-28 15:33'
labels: []
dependencies: []
references:
  - FUTURE.md
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Publish a Homebrew formula so users can install the CLI (and optionally the menubar .app) with brew install. Document install steps in README.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Formula builds and installs the insomniac CLI binary
- [x] #2 README documents brew tap/install commands
- [x] #3 Formula version tracks workspace package version
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: make check passed (fmt, build, test, clippy). Formula/insomniac.rb present; version 0.0.0 matches workspace Cargo.toml. README documents local formula install and future tap workflow. cargo install --path crates/insomniac produces insomniac CLI with expected --help output.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added Formula/insomniac.rb (cargo install crates/insomniac, version 0.0.0 matching workspace Cargo.toml). README documents local formula install and future tap workflow. Verified with make check.
<!-- SECTION:FINAL_SUMMARY:END -->
