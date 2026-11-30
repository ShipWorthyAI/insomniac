---
id: TASK-113
title: Enforce a single running instance of the menubar app
status: Done
assignee: []
created_date: '2026-06-29 00:51'
updated_date: '2026-06-29 01:00'
labels:
  - menubar
  - bug
milestone: m-4
dependencies: []
modified_files:
  - Cargo.lock
  - apps/menubar/src-tauri/Cargo.toml
  - apps/menubar/src-tauri/src/commands.rs
  - apps/menubar/src-tauri/src/lib.rs
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two Insomniac menubar apps can run at the same time, which should be impossible: the result is two tray icons, two engines both warping the cursor, and two writers of ~/Library/Application Support/insomniac/status.json. Add single-instance enforcement for the bundled .app (e.g. tauri-plugin-single-instance): a second launch must focus/no-op the existing instance and exit instead of starting a second tray+engine. Coordinate with the status.json ownership decision in TASK-108 (single-instance removes the menubar-vs-menubar clobbering). The separate CLI binary is out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Launching the app while it is already running does not create a second tray icon or engine
- [x] #2 The second launch exits cleanly (optionally resurfacing the existing instance)
- [x] #3 Only one menubar process writes status.json at a time
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add Tauri single-instance enforcement before menubar setup so second launches cannot create tray/app state.
2. Keep second-launch behavior clean by surfacing/focusing the existing settings window.
3. Verify with menubar build/checks and a bundled .app double-launch smoke.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: mise exec -- cargo check -p insomniac-menubar passed. make check passed (fmt, build, tests, clippy -D warnings). mise exec -- cargo tauri build --bundles app passed and rebuilt target/release/bundle/macos/Insomniac.app. Launch smoke: from zero Insomniac.app processes, open app created one process PID 65801; forced second launch with open -n returned 0; after 3s only PID 65801 remained; status.json changed to pid 65801, showing the surviving first instance as the only observed writer.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added tauri-plugin-single-instance to the menubar app and registered it before setup so a second launch no-ops into the existing instance instead of creating another tray/engine. The second-launch callback shows/focuses the settings window. Verified cargo check, full make check, release app bundling, and a forced double-launch smoke with a single surviving process/status writer.
<!-- SECTION:FINAL_SUMMARY:END -->
