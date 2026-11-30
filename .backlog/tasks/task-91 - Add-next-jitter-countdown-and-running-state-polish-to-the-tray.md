---
id: TASK-91
title: Add next-jitter countdown and running-state polish to the tray
status: Done
assignee: []
created_date: '2026-06-28 06:29'
updated_date: '2026-06-28 15:25'
labels:
  - tauri
milestone: m-3
dependencies:
  - TASK-86
modified_files:
  - apps/menubar/src-tauri/src/state.rs
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Refine the tray status line to show running state and a next-jitter countdown driven by engine events.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tray shows running state and time to next jitter
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
StatusDisplay + CountdownTicker update tray status every second while engine runs. Shows Running / Running (dry run) with M:SS countdown; resets after each jitter event.

Verified: cargo check -p insomniac-menubar passed. StatusDisplay shows Running / Running (dry run) with M:SS countdown; CountdownTicker refreshes every 1s; TrayEventSink resets countdown on Jittered/DryRun engine events.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Tray status line shows running state and live next-jitter countdown driven by engine events and a 1s refresh loop.
<!-- SECTION:FINAL_SUMMARY:END -->
