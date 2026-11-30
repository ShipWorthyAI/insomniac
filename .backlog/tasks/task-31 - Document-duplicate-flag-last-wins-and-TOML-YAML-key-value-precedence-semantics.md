---
id: TASK-31
title: >-
  Document duplicate-flag (last-wins) and TOML/YAML key/value precedence
  semantics
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - docs
dependencies:
  - TASK-21
references:
  - 'docs/CLI_CONTRACT.md:33-46'
  - 'docs/CLI_CONTRACT.md:84-93'
priority: low
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS (clarify already-agreed behavior; no code change). Two contract gaps where both binaries already agree but the spec is silent/ambiguous:
1. §2.1 says "arguments are processed left to right" but never states repeated value-flag behavior; both impls resolve '--interval 3 --interval 5' as last-wins (and the owned Zig path frees the prior --config). Repeated boolean flags are idempotent.
2. §3.4 states "interval_minutes wins" in JSON-specific terms; for TOML/YAML key/value the behavior is positional last-line-wins, which should be made explicit so future implementers can't diverge.

(Note: the audit confirmed §3.4's "interval_minutes wins" is already JSON-scoped, so this is a clarification, not a behavior change.) Touches §2.1, which TASK-21 also edits — DEPENDS ON TASK-21 to avoid a conflicting edit to that section.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CLI_CONTRACT.md §2.1 states repeated value flags (--interval, --config) are last-occurrence-wins and repeated boolean flags are idempotent
- [x] #2 CLI_CONTRACT.md §3.4 clarifies that for TOML/YAML key/value the later line wins (positional), consistent with the JSON 'interval_minutes wins' rule
- [x] #3 Docs only; no behavior change
<!-- AC:END -->
