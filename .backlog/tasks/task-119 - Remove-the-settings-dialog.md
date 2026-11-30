---
id: TASK-119
title: Remove the settings dialog
status: Done
assignee: []
created_date: '2026-06-29 22:53'
updated_date: '2026-06-30 01:18'
labels:
  - menubar
milestone: m-4
dependencies: []
ordinal: 118000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Remove the settings webview entirely; the app is controlled solely from the menubar dropdown. In the CURRENT (vanilla) implementation that means: delete ui/settings.html, ui/settings.css, ui/settings.js; remove the programmatic settings-window creation (show_settings_window / WebviewWindowBuilder in commands.rs) and the 'Settings...' menu item (lib.rs); remove the settings-only commands and the settings-changed sync event (commands.rs, state/settings.rs as appropriate); and drop the 'settings' window entry from capabilities/default.json. PRESERVE the autostart plugin/wiring and the dry-run/verbose config logic, which the Developer-submenu and Start-at-login dropdown tasks reuse. Note: the React/Bun settings rebuild (TASK-116) is marked Done but is NOT present on this branch, so there is no React frontend or JS toolchain to remove.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Settings window and ui/settings.html are removed
- [ ] #2 No 'Settings...' menu item or show_settings_window remains; app runs from the tray only
- [ ] #3 Autostart and dry-run/verbose backend logic are preserved for the dropdown
<!-- AC:END -->
