---
id: TASK-118
title: Make Insomniac menubar-only
status: Done
assignee: []
created_date: '2026-06-29 04:01'
updated_date: '2026-06-29 04:17'
labels: []
dependencies: []
ordinal: 117000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Move the app back to a menubar-only control surface: rename user-facing jitter language to blink, restructure the tray menu status and developer controls, expose launch-at-login from the dropdown, and remove the settings window/web UI.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 User-facing menubar status uses Blink/Blinking language and shows Running for session time plus Blinking in countdown on two lines
- [x] #2 Dry Run and Verbose logging live under a Developer submenu
- [x] #3 The menubar dropdown exposes Start at login
- [x] #4 The settings screen/window and React frontend build wiring are removed
- [x] #5 make check and cargo tauri build pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect current Tauri menu/status/settings wiring and TASK-116 frontend build changes. 2. Update menubar labels and structure: Blink terminology, two-line status, Developer submenu with Dry Run and Verbose logging, and Start at login item. 3. Remove settings window commands/config/frontend files/build wiring and align docs/check targets. 4. Add or update tests for status text/menu helpers where practical. 5. Run make check and cargo tauri build, then finalize TASK-118.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented menubar-only control surface: status item now shows Running for session time and Blinking in countdown on two lines; Developer submenu contains Dry Run and Verbose logging; Start at login is a top-level tray checkbox; Settings window, Tauri IPC commands, state snapshot/event module, React UI tree, Bun toolchain, frontend build hooks, and settings docs were removed. Validation passed: make check; cd apps/menubar && mise exec -- cargo tauri build. Native smoke QA: launched target/release/bundle/macos/Insomniac.app, read tray menu through macOS Accessibility, confirmed menu entries Stopped/Active/Interval/Start at login/Developer/Quit with no Settings item, confirmed Developer submenu entries Dry Run and Verbose logging, toggled Active and confirmed status text displayed 'Running for ...' and 'Blinking in ...' on separate lines. Screenshot capture was blocked by macOS display capture permissions; Accessibility text evidence was available.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Made Insomniac menubar-only: removed the settings screen/webview/frontend build, moved Dry Run and Verbose logging under Developer, exposed Start at login in the tray menu, and changed running status to two-line Blink language. Verified with make check, final cargo tauri build, and native Accessibility smoke QA of the packaged app menu.
<!-- SECTION:FINAL_SUMMARY:END -->
