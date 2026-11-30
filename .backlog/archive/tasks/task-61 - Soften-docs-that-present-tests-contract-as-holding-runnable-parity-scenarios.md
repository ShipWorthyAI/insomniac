---
id: TASK-61
title: Soften docs that present tests/contract/ as holding runnable parity scenarios
status: To Do
assignee: []
created_date: '2026-06-28 00:21'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - docs
dependencies: []
references:
  - 'README.md:47'
  - 'PLAN.md:48'
  - tests/contract/README.md
priority: low
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS. Several docs present tests/contract/ as holding runnable contract scenarios that form "the verification surface for parity" (README.md:47) and "Observable scenario definitions (help, invalid args, config precedence, dry-run, etc.)" (PLAN.md:48). In reality `find tests -type f` shows tests/contract/ contains only a README that itself redirects to docs/CLI_CONTRACT.md and tools/comparison/; the executable surface is entirely tools/comparison/compare.sh. A contributor looking for runnable contract tests under tests/contract/ finds none.

FIX: soften the prose at README.md:47 and PLAN.md:48 to say contract scenarios are DEFINED IN docs/CLI_CONTRACT.md and the EXECUTABLE surface is tools/comparison/. Do not create fixtures solely to satisfy the old prose. NOTE: depends on TASK-55 (both edit README.md) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README.md:47 and PLAN.md:48 no longer imply runnable scenarios live under tests/contract/; they point to docs/CLI_CONTRACT.md (definitions) and tools/comparison/ (executable surface)
- [ ] #2 No new fixtures are created solely to satisfy the old prose
<!-- AC:END -->
