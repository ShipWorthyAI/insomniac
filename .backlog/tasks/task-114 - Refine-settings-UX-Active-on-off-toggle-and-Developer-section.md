---
id: TASK-114
title: 'Refine settings UX: Active on/off toggle and Developer section'
status: Done
assignee: []
created_date: '2026-06-29 00:56'
updated_date: '2026-06-29 01:48'
labels:
  - menubar
  - frontend
  - ux
milestone: m-4
dependencies:
  - TASK-116
modified_files:
  - apps/menubar/ui/settings.html
  - apps/menubar/ui/settings.css
  - apps/menubar/ui/settings.js
ordinal: 113000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up on user feedback after the TASK-106/109 settings redesign shipped. In apps/menubar/ui/settings.html: (1) The 'Engine / Disabled / Start' control reads as jargon. Replace it with a single Active on/off toggle (a switch reading on/off) that both shows and controls running state; remove the word 'Engine' and the separate Start/Stop button and the duplicated 'Engine running/stopped' status text. Keep using the existing set_active command and the tray<->settings sync. (2) Move 'Dry run' and 'Verbose logging' out of the main view into a collapsed 'Developer' section (disclosure group), hidden by default. Optionally, for consistency, group the tray menu's Dry run item under a 'Developer' submenu too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Settings shows a single Active on/off toggle; the word 'Engine' and the Start/Stop button are gone
- [x] #2 Toggling Active on/off starts/stops jitter and stays in sync with the tray
- [x] #3 Dry run and Verbose logging are grouped under a collapsed 'Developer' section, hidden by default
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep the existing settings://changed + get_settings sync path.
2. Replace the Engine Start/Stop row with one Active switch wired to set_active(enabled).
3. Move Dry run and Verbose logging into a collapsed Developer details section.
4. Verify JS syntax plus mocked browser behavior and screenshots.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation passed: node inline script syntax check; mocked Chromium QA via agent-browser for initial/off, active/on, and Developer-open states; mise exec -- cargo check -p insomniac-menubar; make check.

Gate follow-up: visual behavior passed, but final gate required executor notes and settings.html size reduction. Reopening to split static CSS/JS and rerun QA.

Gate follow-up complete: split settings UI into settings.html/settings.css/settings.js to keep each file under 250 pure LOC (85/168/88), added executor notes and QA matrix artifacts, reran mocked browser QA against external CSS/JS, and reran make check successfully.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Refined the settings UI into a single Active switch wired to set_active/settings sync, with Dry run and Verbose logging hidden under a collapsed Developer disclosure. Split the static window into settings.html, settings.css, and settings.js to keep the files reviewable. Verified with JS syntax validation, mocked browser interaction/screenshots, cargo check for the menubar crate, and make check.
<!-- SECTION:FINAL_SUMMARY:END -->
