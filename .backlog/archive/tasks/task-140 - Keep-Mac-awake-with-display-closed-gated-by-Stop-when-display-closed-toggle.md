---
id: TASK-140
title: 'Keep Mac awake with display closed, gated by "Stop when display closed" toggle'
status: To Do
assignee: []
created_date: '2026-07-01 20:07'
labels:
  - menubar
  - macos
  - enhancement
milestone: m-4
dependencies: []
references:
  - 'https://developer.apple.com/documentation/iokit/iopmassertioncreatewithname'
  - 'https://ss64.com/mac/pmset.html'
  - .backlog/tasks/task-131 - Prevent-macOS-screensaver-idle-while-Active.md
priority: medium
ordinal: 140000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Add an opt-out capability to keep the Mac awake even when the display/lid is closed while an Insomniac session is Active, plus a menubar toggle to disable it.

## Why
Today the only keep-awake mechanism is the IOKit `PreventUserIdleDisplaySleep` assertion added in TASK-131 (`apps/menubar/src-tauri/src/state/keep_awake.rs`). That assertion only prevents *display idle sleep while the lid is open*; closing the lid still sleeps the machine. Users who dock/close their laptop want Insomniac to continue keeping the machine awake through lid-close.

## Desired behavior
- New menubar `CheckMenuItem` "Stop when display closed", placed directly under "Start at login" (see `apps/menubar/src-tauri/src/tray_menu.rs:64` for the sibling pattern), **default OFF (unchecked)**.
- Setting is persisted in config alongside the other menubar-managed settings (`crates/insomniac-core/src/config.rs` + `apps/menubar/src-tauri/src/config_store.rs`).
- Semantics of the toggle (matches "Stop when display closed"):
  - Toggle OFF (default) → machine is kept awake through lid-close **while a session is Active**.
  - Toggle ON → closing the lid is allowed to sleep the machine normally.
- The keep-awake-while-closed behavior engages ONLY when BOTH: the toggle is OFF AND an Insomniac session is Active. It must be released (normal sleep restored) whenever the session stops, the menubar app quits, or the toggle is switched ON — i.e. when Insomniac isn't actively running, the user's normal macOS wake/sleep settings take effect.
- Dry Run must not engage the mechanism (consistent with TASK-131 AC #4).

## Critical macOS constraint (design crux — plan before coding)
Lid-close sleep on an Apple Silicon laptop **cannot** be prevented by IOKit power assertions. Neither `PreventUserIdleDisplaySleep` nor `PreventUserIdleSystemSleep` survives lid-close without an external display + power + input device (clamshell mode). The only known lever is the privileged, global, persistent setting `pmset -a disablesleep 1` (root required), reset with `pmset -a disablesleep 0`.

Implications the implementer MUST address in the plan:
- **Privilege escalation:** running `pmset -a disablesleep` needs root. Decide and implement an approach (e.g. authorization prompt via `do shell script ... with administrator privileges`, a privileged launchd helper / SMAppService, or a documented sudoers entry). This is the main architectural decision and may justify splitting into subtasks.
- **No auto-revert on process death:** unlike an IOKit assertion (which the kernel releases when the process dies), `disablesleep 1` stays ON persistently. If the menubar app crashes or is force-killed while it is set, the Mac will be stuck never sleeping on lid-close. The implementation MUST guarantee it returns to `disablesleep 0` — best-effort on stop/quit/drop, AND a self-heal on next launch (reset to 0 if Insomniac left it on and no session is active).
- Global side effect: `disablesleep` is a system-wide pmset setting, not app-scoped. Save/restore the prior value where feasible and never leave the system in a worse state than found.

## Context / related
- TASK-131 (Done): existing RAII display-idle assertion and lifecycle wiring in `state/keep_awake.rs`, `state/keep_awake/tests.rs`, and `state.rs`.
- "Stop when display locked" was explicitly declined; do not add lock detection. Keep-awake already persists through screen lock while a session runs, which is the desired behavior.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A "Stop when display closed" checkable item appears in the tray menu directly beneath "Start at login" and defaults to unchecked
- [ ] #2 The toggle state persists across app restarts via config
- [ ] #3 With the toggle OFF and a session Active, the Mac stays awake when the display/lid is closed
- [ ] #4 With the toggle ON, closing the lid allows the Mac to sleep normally even while a session is Active
- [ ] #5 Keep-awake-while-closed is released (normal sleep behavior restored) when the session stops, the app quits, or the toggle is switched ON
- [ ] #6 Dry Run does not engage the keep-awake-while-closed mechanism
- [ ] #7 If the menubar app crashes or is force-killed while keep-awake-while-closed is engaged, the system is returned to normal sleep behavior no later than the next app launch (self-heal), and does not remain stuck disallowing sleep
- [ ] #8 The privileged sleep-disable mechanism and any helper/authorization requirements are documented for the user (README/app docs)
- [ ] #9 Automated tests cover the toggle-off/session-active engage path, all three release transitions (session stop, quit, toggle-on), the Dry Run skip, and the crash self-heal reset
- [ ] #10 make check passes and a packaged menubar smoke test verifies lid-close keep-awake engages and releases as specified
<!-- AC:END -->
