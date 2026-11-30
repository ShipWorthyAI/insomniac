---
id: TASK-104
title: '[CRITICAL] Eliminate off-main-thread UI mutation in the menubar'
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-29 00:22'
labels:
  - menubar
  - bug
milestone: m-4
dependencies: []
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
macOS requires all NSStatusItem/NSMenu mutation on the main thread, but the menubar calls set_text/set_checked/set_icon from the countdown ticker thread (state.rs:136-141), the engine worker thread (TrayEventSink::on_event, state.rs:351), and Tauri command threads (commands.rs). Changing the interval makes the main thread block in handle.join() on the ticker while it sits in an AppKit set_text -> deadlock/freeze (also affects Quit and settings-driven changes). Route all menu/tray/icon updates through the main thread (AppHandle::run_on_main_thread or an internal main-thread event handler); background threads only update plain shared state; ensure stop_engine/join/Quit cannot deadlock. Expose a single apply-UI-state seam so dependent tasks extend it cleanly. Fixes production issue #4.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No menu/tray/icon mutation occurs off the main thread
- [x] #2 Changing interval from the tray no longer freezes the app
- [x] #3 Quit and settings-driven changes shut the engine down cleanly without hanging
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Routed all menubar tray/menu/icon mutations through AppState::apply_ui_state on the Tauri main thread, changed ticker and engine callbacks to update shared status state and enqueue main-thread applies, made ticker shutdown wakeable, and passed AppHandle through tray/settings config changes. Verified with cargo fmt --check, cargo check/test/clippy for insomniac-menubar, diff whitespace checks, mutation-site inspection, and read-only code review.
<!-- SECTION:FINAL_SUMMARY:END -->
