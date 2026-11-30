---
id: TASK-138
title: Align docs and FUTURE with current tray and shipped features
status: Done
assignee: []
created_date: '2026-06-30 18:45'
updated_date: '2026-06-30 18:52'
labels:
  - docs
  - ux
dependencies: []
modified_files:
  - README.md
  - apps/menubar/README.md
  - FUTURE.md
priority: medium
ordinal: 137000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Context mining found documentation drift after the tray reorganization and metrics work. README and apps/menubar/README still describe the old flat tray metric rows, and FUTURE.md still lists already-shipped items as future ideas. Align user/contributor docs with the current tray structure and trim or mark shipped future items so task mining is not misled.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 README and apps/menubar/README describe the current tray layout: Status rows, Session section, Usage submenu, Settings section, Blink Interval, Start at login, Developer, and Activate/Disable label
- [x] #2 FUTURE.md no longer lists shipped features as open future work, or clearly marks them shipped/historical
- [x] #3 Docs use Blink terminology and do not reintroduce stale user-facing Jitter wording
- [x] #4 Relevant text checks pass and make check passes if docs touch contract-tested content
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Align README, apps/menubar README, and FUTURE with the current tray layout and shipped features. Commit TASK-138 independently on main after text checks and make check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spawned GPT-5.5 high worker 019f19db-ee5b-7c30-9890-591ab52f5695 (Fermat the 5th) to complete TASK-138 as one commit on main.

Aligned README and apps/menubar README with the shipped tray layout. Moved shipped ideas in FUTURE.md out of the open Features/Packaging lists. Validation: Jitter text scan returned no matches; stale Active-label scan returned no matches; git diff --check passed; mise exec -- make check failed in the shared checkout on unrelated TASK-136 metrics.rs formatting, then passed in a temporary clean worktree with only the TASK-138 docs patch applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated README, apps/menubar/README.md, and FUTURE.md to describe the current tray layout, keep shipped items out of open future work, and preserve Blink terminology. Verified with text scans, git diff --check, and make check in an isolated clean worktree for the TASK-138 docs patch.
<!-- SECTION:FINAL_SUMMARY:END -->
