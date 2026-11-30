---
id: TASK-142
title: Expose display sleep policy in menubar and docs
status: Done
assignee:
  - '@codex'
created_date: '2026-07-02 01:14'
updated_date: '2026-07-02 02:09'
labels:
  - menubar
  - macos
  - docs
dependencies:
  - TASK-141
references:
  - TASK-141
modified_files:
  - README.md
  - docs/CLI_CONTRACT.md
  - apps/menubar/README.md
  - apps/menubar/src-tauri/src/menu.rs
  - apps/menubar/src-tauri/src/state.rs
  - apps/menubar/src-tauri/src/state/engine_events.rs
  - apps/menubar/src-tauri/src/state/engine_generation.rs
  - apps/menubar/src-tauri/src/state/engine_lifecycle.rs
  - apps/menubar/src-tauri/src/state/tray_items.rs
  - apps/menubar/src-tauri/src/tray_menu.rs
priority: high
ordinal: 142000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Expose the new display sleep policy through the menubar Settings section and document the behavior in user-facing docs. The menu should make the safe default clear: allowing display sleep keeps screensaver/lock behavior available while still keeping the Mac awake.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The menubar Settings section includes a persistent display-sleep policy control
- [x] #2 Changing the control while Active restarts keep-awake with the selected assertion mode
- [x] #3 Docs explain the difference between keeping the Mac awake and keeping the display awake
- [x] #4 Verification includes make check, packaged menubar build, and live pmset smoke for both policy modes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Mark task In Progress after TASK-141 is complete and inspect the core field name.\n2. Add a Settings checkbox whose label makes the default policy clear.\n3. Wire the checkbox through AppState/apply_ui_state/menu handler so active sessions restart with the selected assertion mode.\n4. Update README and menubar README with the Mac-awake vs display-awake distinction.\n5. Verify with tests, make check, release bundle, and live pmset smoke for both modes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Exposed Allow display sleep in the Settings section and wired it through AppState/menu handling. Fixed the active config-restart race by tagging engine worker cleanup with an EngineGeneration so stale stopped events cannot clear a newly restarted session. Verification passed: cargo test -p insomniac-menubar, make check, focused Miri keep_awake passes with strict provenance and tree borrows, cargo tauri build, installed /Applications/Insomniac.app, and live pmset smoke for allow_display_sleep=true and false while Active.

Post-implementation review spawned five subagents. Context Miner found the shared CLI/config contract omitted allow_display_sleep; updated docs/CLI_CONTRACT.md and README config examples to include the new key and clarify it is a shared menubar config setting with no CLI flag.

Post-implementation review also found the config/contract split needed to keep docs and tests aligned. Updated docs/CLI_CONTRACT.md and README config examples for allow_display_sleep; split oversized Rust test/config files to satisfy code-review constraints while preserving behavior.

Final installed-app smoke used /Applications/Insomniac.app from the freshly built bundle. With Allow display sleep checked while Active, pmset showed Insomniac owning PreventUserIdleSystemSleep; after unchecking, it showed PreventUserIdleDisplaySleep; final state was restored to Active with Allow display sleep checked.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Exposed Allow display sleep in the menubar Settings section and docs. Active sessions keep the Mac awake while allowing display sleep by default, can switch to display-idle prevention when unchecked, and survive Active config restarts without stale worker cleanup stopping the new session. Built target/release/bundle/macos/Insomniac.app and target/release/bundle/dmg/Insomniac_0.0.0_aarch64.dmg, installed the app, and verified both pmset assertion modes live.
<!-- SECTION:FINAL_SUMMARY:END -->
