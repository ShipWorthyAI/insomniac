---
id: TASK-35
title: >-
  Harness: lock help short-circuit, --interval=&lt;n&gt; embedded form, and
  interval_minutes precedence
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
dependencies:
  - TASK-23
references:
  - tools/comparison/compare.sh
  - 'docs/CLI_CONTRACT.md:48-69'
priority: medium
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (comparison harness). Three untested CLI/config behaviors that both binaries currently implement identically, locked at the binary level:
1. §2.2 help short-circuit: '--help --config /nonexistent.json' must print help to stdout and exit 0 BEFORE loading config (existing scenarios pass --help/-h alone, so this short-circuit path is unverified).
2. The embedded '--interval=<n>' branch is implemented in both but exercised by NO test (harness only uses the space-separated form).
3. §3.4 precedence: when both interval and interval_minutes are present, interval_minutes wins (JSON assignment order; key/value last-line-wins) — no test pins it.

Head of the compare.sh serialization chain. DEPENDS ON TASK-23 (file-contention: TASK-23 restructures compare.sh and adds a helper; build harness scenarios on top of the corrected harness).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 compare.sh asserts '--help --config /nonexistent.json' exits 0 with the help text on stdout and empty stderr, for both binaries (parity)
- [x] #2 compare.sh asserts '--interval=10' yields startup 'interval=10m' parity, and a bad embedded value '--interval=abc' yields parity 'Error: InvalidValue' exit 1
- [x] #3 A both-keys JSON fixture (interval=2, interval_minutes=9) and a TOML key/value fixture (interval=2 then interval_minutes=9) each assert both binaries resolve to interval=9m
- [x] #4 make compare passes with the new scenarios and fixtures
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added help short-circuit, embedded --interval=, and interval_minutes precedence scenarios plus fixtures. Verified with make compare (38 checks pass).
<!-- SECTION:FINAL_SUMMARY:END -->
