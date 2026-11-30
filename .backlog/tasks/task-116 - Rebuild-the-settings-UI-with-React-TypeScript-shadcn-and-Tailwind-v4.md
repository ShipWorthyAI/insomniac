---
id: TASK-116
title: 'Rebuild the settings UI with Bun, React, TypeScript, shadcn, and Tailwind v4'
status: Done
assignee: []
created_date: '2026-06-29 01:48'
updated_date: '2026-06-29 03:42'
labels:
  - menubar
  - frontend
milestone: m-4
dependencies: []
ordinal: 115000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replace the vanilla apps/menubar/ui/settings.html with a Bun-native React + TypeScript single-page app styled with Tailwind v4 and shadcn/ui-style components. Scope: (1) Scaffold a frontend project under apps/menubar/ui using Bun for package management, development serving, and production bundling; use bun-plugin-tailwind for Tailwind v4 rather than Vite/@tailwindcss/vite. (2) Port the current settings UI like-for-like, preserving the TASK-114 Active on/off switch, collapsed Developer section, interval select, dry run, verbose, start at login, status visibility, and tray<->settings sync. Use @tauri-apps/api imports for invoke/listen and drop window.__TAURI__/withGlobalTauri reliance. (3) Wire the toolchain: set build.frontendDist to the Bun output directory and add beforeDevCommand/beforeBuildCommand + devUrl in tauri.conf.json; pin Bun in .mise.toml; update Makefile/CI so make check and cargo tauri build run the frontend checks/build. This is a like-for-like port, not a product redesign.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Settings window is a React + TypeScript app using Tailwind v4 and shadcn/ui components
- [x] #2 All current settings behavior and tray<->settings sync work via @tauri-apps/api (no withGlobalTauri reliance)
- [x] #3 cargo tauri dev and cargo tauri build build the frontend (beforeDev/beforeBuild wired); JS toolchain pinned in mise; make check/CI updated
- [x] #4 No functional regression in the settings window versus the vanilla version
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extract the existing compact native settings design into DESIGN.md so React/Tailwind tokens preserve the current macOS utility feel. 2. Scaffold apps/menubar/ui as a Bun React TypeScript app with Tailwind v4 through bun-plugin-tailwind and shadcn-compatible source components. 3. Port current settings behavior to typed React using @tauri-apps/api invoke/listen, preserving Active switch, Developer disclosure, status visibility, and settings://changed sync. 4. Wire Tauri beforeDevCommand/beforeBuildCommand/devUrl/frontendDist and update mise, Makefile, CI, and docs so frontend checks/builds are part of the gate. 5. Verify with Bun frontend checks/build, Rust make check, cargo tauri build, browser visual/behavior QA, and native Settings smoke.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented Bun-native React + TypeScript settings UI with Tailwind v4 via bun-plugin-tailwind and shadcn/radix source components. Preserved Active On/Off, interval, start-at-login, collapsed Developer, dry run, verbose, status visibility, and settings://changed sync through @tauri-apps/api imports. Wired Bun 1.3.14 in mise, Tauri beforeDevCommand/beforeBuildCommand/devUrl/frontendDist, Makefile, CI, README, menubar README, TODO, and DESIGN.md. Validation passed: cd apps/menubar/ui && bun run check; make ui-install; make check; cd apps/menubar && mise exec -- cargo tauri build. Visual QA: Playwright 320x360 normal and active mocked Tauri snapshots fit fixed window; image-diff against vanilla reference was 88/100 similarity with expected differences from shadcn select/native rendering and interval value.

Reopened after test feedback: changing settings while Active must not reset the Active for session timer.

Fixed reopened test feedback: settings changes while Active now preserve the existing Active for session start across the internal engine restart. Release builds now install tauri-plugin-log, add a panic hook, and log interval changes; packaged app logs write to ~/Library/Logs/ai.lott.insomniac/Insomniac.log. Validation passed after the fix: make check; cd apps/menubar && mise exec -- cargo tauri build; smoke-launched target/release/bundle/macos/Insomniac.app and confirmed the release log timestamp updated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Rebuilt the settings UI with Bun, React, TypeScript, Tailwind v4 via bun-plugin-tailwind, and shadcn/radix components; Tauri now builds/serves the frontend without withGlobalTauri. Fixed reopened feedback so changing interval/settings while Active preserves Active for session time, enabled persistent release logs plus panic/interval diagnostics, and produced a fresh test build. Verified with make check, final cargo tauri build, and a packaged-app smoke launch confirming ~/Library/Logs/ai.lott.insomniac/Insomniac.log updates.
<!-- SECTION:FINAL_SUMMARY:END -->
