---
id: TASK-92
title: Bundle the .app via cargo tauri build
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:28'
labels:
  - tauri
  - tooling
milestone: m-3
dependencies:
  - TASK-88
  - TASK-89
modified_files:
  - apps/menubar/src-tauri/src/lib.rs
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Produce a runnable .app via cargo tauri build. Note code-signing and notarization as a follow-up requiring an Apple Developer ID.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo tauri build produces a launchable .app
- [x] #2 Signing/notarization follow-up is recorded
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Isolated frontend assets under apps/menubar/ui/ so cargo tauri build passes. Added make menubar-build and menubar-build-nobundle. Verified bundle at target/release/bundle/macos/Insomniac.app. Signing/notarization documented as Apple Developer ID follow-up.

Fixed release launch: embed tray icons via include_bytes! instead of relative paths (icons were not bundled in .app). Verified make menubar-build produces Insomniac.app + Insomniac_0.0.0_aarch64.dmg; release binary launches without setup panic.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
cargo tauri build produces Insomniac.app + dmg; Makefile targets and README document bundling; code signing/notarization recorded as follow-up.
<!-- SECTION:FINAL_SUMMARY:END -->
