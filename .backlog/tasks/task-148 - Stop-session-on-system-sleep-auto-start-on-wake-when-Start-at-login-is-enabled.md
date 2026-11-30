---
id: TASK-148
title: >-
  Stop session on system sleep; auto-start on wake when Start at login is
  enabled
status: Done
assignee: []
created_date: '2026-07-25 18:28'
updated_date: '2026-07-25 18:33'
started_date: '2026-07-25 18:29'
completed_date: '2026-07-25 18:33'
labels:
  - menubar
  - macos
  - feature
dependencies: []
ordinal: 148000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While Active, Insomniac must keep preventing automatic idle system sleep. When the user manually puts the Mac to sleep, stop the active session (release keep-awake via the normal stop path). On system wake, if Start at login is enabled, start a new session via the normal set_active lifecycle. Cold login already starts a session via LaunchAgent --started-at-login; this work adds IOKit system-power observation for the resident menubar process across sleep/wake. Keep-awake assertion types stay unchanged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Active sessions still acquire keep-awake and prevent automatic idle system sleep
- [x] #2 On system will-sleep, an active session is stopped via the normal session lifecycle (tray, status, keep-awake released)
- [x] #3 Manual system sleep is not delayed or vetoed (IOAllowPowerChange acknowledged)
- [x] #4 On system wake, if Start at login is enabled, a new session starts via set_active(true)
- [x] #5 On system wake, if Start at login is disabled, no session is started
- [x] #6 Unit tests cover will-sleep stop and wake auto-start gated by Start at login
- [x] #7 Docs describe keep-awake idle prevention, stop-on-manual-sleep, and wake/login auto-start
- [x] #8 make check and cargo test -p insomniac-menubar pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add pure power session policy handlers + unit tests. 2. Implement IOKit IORegisterForSystemPower observer with main-thread dispatch and Drop cleanup. 3. Wire observer into menubar setup after AppState manage/login init. 4. Update menubar and root README. 5. Run cargo test -p insomniac-menubar and make check. 6. Finalize with notes and AC checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented SystemPowerObserver via IORegisterForSystemPower in state/power_events.rs. WillSleep stops session and IOAllowPowerChange acknowledges immediately; CanSystemSleep only allows (no stop) to avoid cancelled idle attempts. HasPoweredOn starts session when autostart enabled. Pure handlers unit-tested. keep_awake assertions unchanged. Docs updated in apps/menubar/README.md and README.md. Validation: cargo test -p insomniac-menubar (40 tests) and make check (fmt, build, all tests, clippy -D warnings).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Active sessions still prevent automatic idle sleep via existing keep-awake. Manual system sleep now stops the session (IOKit WillSleep + normal set_active(false)), and Start at login auto-starts a new session on wake (HasPoweredOn) as well as cold login. Unit tests cover stop/wake policy; make check passed.
<!-- SECTION:FINAL_SUMMARY:END -->
