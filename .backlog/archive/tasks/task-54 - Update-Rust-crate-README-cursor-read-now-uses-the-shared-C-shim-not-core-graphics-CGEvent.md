---
id: TASK-54
title: >-
  Update Rust crate README: cursor read now uses the shared C shim, not
  core-graphics CGEvent
status: To Do
assignee: []
created_date: '2026-06-28 00:20'
labels:
  - code-audit-r2
  - docs
  - rust
dependencies: []
references:
  - 'crates/insomniac/README.md:20-24'
  - 'crates/insomniac/src/mouse.rs:88-101'
priority: low
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS (Rust). crates/insomniac/README.md 'macOS cursor APIs' section (lines 20-24, esp. line 22) still says cursor reading uses the core-graphics crate's CGEvent: "`CGEvent` for reading the current cursor position". Round 1 (TASK-34) removed that path and converged the Rust read onto the shared insomniac_cg C shim (insomniac_cg_event_create -> CGEventCreate(NULL)) to match Zig (crates/insomniac/src/mouse.rs:88-101; the module doc at lines 8-9 already says so). The README was not updated.

FIX: update only the read bullet to state that cursor position is read through the shared insomniac_cg C shim (CGEventCreate(NULL)), matching the Zig implementation. Leave the move/bounds bullets (which legitimately still use the core-graphics crate) unchanged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The crate README read bullet describes the shared insomniac_cg C shim / CGEventCreate(NULL), not the core-graphics CGEvent read path
- [ ] #2 The move/bounds bullets attributing the core-graphics crate are left unchanged
<!-- AC:END -->
