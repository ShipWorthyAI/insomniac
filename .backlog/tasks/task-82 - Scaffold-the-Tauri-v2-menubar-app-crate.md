---
id: TASK-82
title: Scaffold the Tauri v2 menubar app crate
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:19'
labels:
  - tauri
milestone: m-2
dependencies:
  - TASK-75
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Create apps/menubar with a src-tauri crate as a workspace member, depending on insomniac-core. macOS-only. Minimal frontend. App launches in dev.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 apps/menubar/src-tauri is a workspace member
- [x] #2 It depends on insomniac-core
- [x] #3 cargo tauri dev launches the app
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified: cargo check -p insomniac-menubar passes; cargo tauri dev from apps/menubar launches and logs insomniac-core default interval. Added cargo:tauri-cli to .mise.toml.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Scaffolded apps/menubar Tauri v2 menubar crate (insomniac-menubar) as workspace member depending on insomniac-core, with macOS-only compile guard and minimal static ui/index.html frontend. Configured tauri.conf.json for macOS bundle targets and pinned cargo-tauri via mise. Verified cargo check -p insomniac-menubar and cargo tauri dev launch with config load log.
<!-- SECTION:FINAL_SUMMARY:END -->
