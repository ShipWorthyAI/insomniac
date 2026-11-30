---
id: TASK-112
title: Verification gate for menubar hardening and UX
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-30 02:51'
labels:
  - verification
milestone: m-4
dependencies:
  - TASK-104
  - TASK-105
  - TASK-106
  - TASK-107
  - TASK-108
  - TASK-109
  - TASK-110
  - TASK-111
  - TASK-113
  - TASK-119
  - TASK-120
  - TASK-121
  - TASK-122
ordinal: 500
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Run make check (fmt, build, test, clippy) and cargo tauri build. Manual smoke: change interval from BOTH the tray and the settings window without freezing; Quit cleanly; confirm the blink animation, the session timer, and live tray/settings sync. Fold any baseline build/test failures discovered here into fixes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 make check passes
- [ ] #2 cargo tauri build produces a launchable app
- [ ] #3 Manual smoke covers the previously-freezing paths and all new behaviors
<!-- AC:END -->
