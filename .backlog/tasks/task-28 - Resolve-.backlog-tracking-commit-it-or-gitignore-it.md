---
id: TASK-28
title: 'Resolve .backlog/ tracking: commit it or gitignore it'
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - tooling
dependencies: []
references:
  - .gitignore
  - AGENTS.md
priority: low
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
REPO HYGIENE (low). README/PLAN/TODO/AGENTS all declare .backlog/ as the authoritative task-tracking source, yet `git status` reports '?? .backlog/' — it is untracked (zero committed files) and matched by no ignore rule, while .codegraph is excluded via .git/info/exclude. So .backlog/ is in limbo: documented as shared truth but neither committed (not actually shared) nor ignored (untracked clutter that can be accidentally committed or lost). Decide and make it explicit: if it is the shared task source, commit it; if local-only, add '.backlog/' to .gitignore. Also confirm .codegraph's exclusion is intentional.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Either .backlog/ is committed (markdown task/decision/milestone files tracked) OR '.backlog/' is added to .gitignore, consistent with the docs' stated intent
- [x] #2 'git status --porcelain' no longer shows '?? .backlog/' as ambiguous clutter (it is either tracked or ignored)
- [x] #3 A one-line note in the relevant doc (or commit message) records the decision
<!-- AC:END -->
