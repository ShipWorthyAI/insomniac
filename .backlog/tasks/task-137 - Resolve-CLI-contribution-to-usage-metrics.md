---
id: TASK-137
title: Resolve CLI contribution to usage metrics
status: Done
assignee: []
created_date: '2026-06-30 18:44'
updated_date: '2026-06-30 19:06'
labels:
  - cli
  - metrics
dependencies:
  - TASK-136
priority: medium
ordinal: 136000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Context mining found TASK-127 and TASK-129 left optional CLI usage-metrics ACs unchecked: whether CLI runs should increment session_count and whether CLI live blinks should contribute to shared metrics.json. Make the product decision explicit by either implementing CLI contributions to the shared metrics store or documenting metrics as menubar-owned and recording the decision in docs/task notes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The repo explicitly decides whether CLI runs contribute to shared usage metrics
- [x] #2 If CLI contribution is enabled, CLI run/session and live blink events update metrics.json consistently with menubar behavior while dry-run remains uncounted
- [x] #3 If CLI contribution is intentionally disabled, README/CLI contract or task notes state metrics are menubar-owned and explain why
- [x] #4 Tests cover the chosen behavior
- [x] #5 make check passes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Enable CLI writes to shared metrics.json using the core metrics API. 2. Count one session for each validated CLI blink run, including --once and dry-run, while leaving --status/help read-only. 3. Increment total_blinks only for live CLI blink events, including live --once; leave dry-run blink events uncounted. 4. Document the decision in README.md and docs/CLI_CONTRACT.md. 5. Add targeted tests for persisted CLI metrics behavior, then run targeted tests, git diff --check, and make check before finalizing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Sequenced after TASK-136 to avoid concurrent edits around metrics persistence/API while resolving CLI metric writes.

Spawned GPT-5.5 high worker 019f19e6-ca59-71f3-8cd2-7a85d61b4e3e (Halley the 5th) to complete TASK-137 as one commit on main.

Decision: CLI blink runs contribute to shared metrics.json. Each validated CLI blink run counts one session, including --once and dry-run; only live cursor moves increment total_blinks, so dry-run blink events remain uncounted. Verification passed: mise exec -- cargo test -p insomniac-core metrics; mise exec -- cargo test -p insomniac usage_metrics; mise exec -- cargo test -p insomniac --test status_metrics; make check; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Enabled CLI contribution to shared usage metrics: validated blink runs now record one session, live blink results increment total_blinks, and dry-run blink events remain uncounted. Documented the decision in README.md and docs/CLI_CONTRACT.md, added core/API, CLI helper, and binary-level tests, and verified with targeted tests, make check, and git diff --check.
<!-- SECTION:FINAL_SUMMARY:END -->
