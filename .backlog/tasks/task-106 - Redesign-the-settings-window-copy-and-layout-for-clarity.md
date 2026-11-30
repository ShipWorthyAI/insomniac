---
id: TASK-106
title: Redesign the settings window copy and layout for clarity
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:14'
labels:
  - menubar
  - frontend
milestone: m-4
dependencies: []
ordinal: 105000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ui/settings.html is a bare select plus checkboxes with no explanation. Add labeled sections and concise help text describing exactly what each setting does (interval, dry run, verbose, start at login, and any schedule/idle controls surfaced). Keep the layout stable so the sync/active and session-timer tasks can extend it. Addresses production issue #1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each setting has a clear label and a short description of its effect
- [x] #2 Layout is organized into readable sections
- [x] #3 No behavior change to existing commands
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Redesigned apps/menubar/ui/settings.html into compact Jitter cadence and App behavior sections with concise descriptions for interval, dry run, verbose logging, and start-at-login controls. Preserved existing input IDs and Tauri invoke calls; verified with static command inspection, cargo check -p insomniac-menubar, 320x300 light/dark agent-browser screenshots, and read-only visual/code review passes.
<!-- SECTION:FINAL_SUMMARY:END -->
