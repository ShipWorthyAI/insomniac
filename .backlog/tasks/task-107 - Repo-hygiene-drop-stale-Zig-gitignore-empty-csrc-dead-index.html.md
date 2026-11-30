---
id: TASK-107
title: 'Repo hygiene: drop stale Zig gitignore, empty csrc, dead index.html'
status: Done
assignee: []
created_date: '2026-06-28 23:33'
updated_date: '2026-06-28 23:59'
labels:
  - cleanup
milestone: m-4
dependencies: []
ordinal: 106000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Remove the stale Zig block from .gitignore (.zig-cache/, zig-out/, zig/...); delete the empty leftover crates/insomniac/csrc/ directory (the C shim now lives in insomniac-core); and remove the unused apps/menubar/ui/index.html (the app creates no main window) or repurpose it as an About window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 .gitignore has no Zig entries
- [x] #2 crates/insomniac/csrc no longer exists
- [x] #3 ui/index.html is removed or repurposed, with no dangling references
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed stale Zig ignore entries from .gitignore, deleted the unused menubar ui/index.html placeholder, removed the empty crates/insomniac/csrc directory, and updated the menubar README layout so it no longer references the deleted page. Verified with focused rg absence checks, path absence checks, git diff --check, and git status.
<!-- SECTION:FINAL_SUMMARY:END -->
