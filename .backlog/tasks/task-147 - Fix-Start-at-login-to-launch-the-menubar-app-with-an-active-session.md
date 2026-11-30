---
id: TASK-147
title: Fix Start at login to launch the menubar app with an active session
status: Done
assignee: []
created_date: '2026-07-11 21:10'
updated_date: '2026-07-12 01:01'
labels:
  - bug
  - tauri
dependencies: []
ordinal: 147000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Start at login setting must deliver the complete login-time behavior: when enabled, macOS launches the Insomniac menubar app at user login and that launched app begins an active Insomniac session. TASK-90 registered the login item and TASK-143 starts a session when the setting is toggled on, but the actual user-login launch path still needs to be verified and fixed end to end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With Start at login enabled, signing in to the macOS user account launches the Insomniac menubar app
- [x] #2 An Insomniac instance launched by the login item begins an active session through the normal session lifecycle
- [x] #3 With Start at login disabled, signing in does not launch Insomniac or begin a session
- [x] #4 Regression coverage distinguishes login-time initialization from the existing behavior that starts a session when the setting is toggled on
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Configure the autostart plugin on the Tauri builder with a dedicated login-launch marker.
2. Refresh already-enabled LaunchAgent registrations during normal startup so upgraded installations gain the marker.
3. Start the normal AppState session lifecycle only for an enabled login-item invocation.
4. Cover login initialization, upgrade refresh, manual launch, and disabled behavior separately from toggle-time activation.
5. Run make check, build and install the app, then exercise the live LaunchAgent with launchctl.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Configured the LaunchAgent with --started-at-login so login launches are distinguishable from normal app launches. Startup activation is additionally gated by the live autostart enabled state, then calls AppState::set_active to use the normal session lifecycle. Regression tests cover enabled login launch, ordinary manual launch while enabled, and a stale marker while disabled; the existing toggle tests remain separate. Validation passed: cargo test -p insomniac-menubar (36 tests) and make check (format, version, build, all tests, clippy).

Follow-up live testing found an upgrade bug: the existing LaunchAgent plist was rewritten without the marker because the plugin had been dynamically registered inside setup. Moved plugin registration to the Tauri builder chain and added startup refresh for already-enabled registrations. The installed plist now includes --started-at-login. A live launchctl bootout/bootstrap test launched PID 23902, wrote active status.json state, and acquired the Insomniac Active power assertion. make check and the release bundle build passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed both fresh and upgraded Start at login registrations. The app now configures autostart before setup, refreshes existing enabled LaunchAgents, and starts the normal session lifecycle only for marked login launches. Verified with tests, make check, and a live launchctl bootstrap showing an active session.
<!-- SECTION:FINAL_SUMMARY:END -->
