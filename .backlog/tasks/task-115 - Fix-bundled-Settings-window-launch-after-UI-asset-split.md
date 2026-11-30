---
id: TASK-115
title: Fix bundled Settings window launch after UI asset split
status: Done
assignee: []
created_date: '2026-06-29 01:38'
updated_date: '2026-06-29 01:54'
labels:
  - menubar
  - bug
  - frontend
milestone: m-4
dependencies:
  - TASK-114
modified_files:
  - apps/menubar/src-tauri/src/lib.rs
ordinal: 114000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-112 smoke found the bundled app no longer exposes a visible Settings window after the settings UI was split into settings.html/settings.css/settings.js: tray Settings and second launch both left windows=0, while other tray menu items still worked. Fix the launch/visibility/load path so the built macOS app can be smoke-tested through Settings again.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Settings... from the tray opens a visible Insomniac Settings window in the bundled app
- [x] #2 A second launch while the app is already running surfaces the same Settings window without creating a second process
- [x] #3 Settings window loads external CSS/JS assets and no longer blocks TASK-112 manual smoke
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Root cause: LaunchServices duplicate open sends Tauri RunEvent::Reopen instead of spawning the duplicate executable path handled by tauri-plugin-single-instance. Added Reopen routing to surface the Settings window via the existing show_settings_window path. Validation: cargo fmt --check -p insomniac-menubar; cargo test -p insomniac-menubar --lib; cargo check -p insomniac-menubar; cargo clippy -p insomniac-menubar --all-targets -- -D warnings; cargo tauri build --bundles app; bundled open/open duplicate smoke produced one process and one Insomniac Settings window; direct executable duplicate also kept one process and one window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Handled macOS app reopen events for the menubar bundle so a second LaunchServices open surfaces the Settings window just like the tray/single-instance path. Verified the rebuilt app opens one visible Insomniac Settings window with one process, and the split settings assets are present/active.
<!-- SECTION:FINAL_SUMMARY:END -->
