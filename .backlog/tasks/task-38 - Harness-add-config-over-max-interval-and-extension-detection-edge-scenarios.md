---
id: TASK-38
title: 'Harness: add config over-max interval and extension-detection edge scenarios'
status: Done
assignee: []
created_date: '2026-06-27 21:39'
updated_date: '2026-06-27 23:36'
labels:
  - code-audit
  - test
  - harness
dependencies:
  - TASK-35
references:
  - tools/comparison/compare.sh
  - 'docs/CLI_CONTRACT.md:212-256'
priority: low
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TEST GAP (comparison harness). Add parity-required scenarios for currently-untested config error edges that both binaries handle identically:
1. §7.1 config interval over max: a config 'interval = 307445735' yields post-merge 'Error: InvalidInterval' — distinct from the CLI parse-time InvalidValue path the harness already covers.
2. §3.3/§7.4 extension detection: a --config path with NO extension, and a path whose extension differs only by case (e.g. base.JSON), both yield 'Error: UnknownConfigFormat' (detection is case-sensitive and runs before the file is opened, so base.JSON need not exist).

Part of the compare.sh serialization chain. DEPENDS ON TASK-35 (file-contention: prior harness task in the chain).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 fixtures/over_interval.toml ('interval = 307445735') plus a scenario asserting both binaries emit 'Error: InvalidInterval' exit 1
- [x] #2 A no-extension fixture (file literally named 'noext') plus a scenario asserting both emit 'Error: UnknownConfigFormat' exit 1
- [x] #3 A '--config <fixtures>/base.JSON' scenario asserting both emit 'Error: UnknownConfigFormat' exit 1 (locks case-sensitive detection)
- [x] #4 make compare passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added over_interval.toml, noext, base.JSON case, and matching compare.sh scenarios. Verified with make compare.
<!-- SECTION:FINAL_SUMMARY:END -->
