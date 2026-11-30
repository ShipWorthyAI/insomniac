---
id: TASK-17
title: Fix Zig UnknownConfigKey dangling pointer on config path load
status: Done
assignee: []
created_date: '2026-06-27 20:13'
updated_date: '2026-06-27 20:15'
labels:
  - zig
  - config
  - bug
dependencies: []
modified_files:
  - zig/src/config.zig
  - zig/src/main.zig
  - tools/comparison/compare.sh
  - tools/comparison/KNOWN_DIFFERENCES.md
priority: high
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When --config loads a TOML/YAML file with an unknown key, config.last_unknown_key references freed readFileAlloc buffer after loadOverridesFromPath returns. Contract requires Error: UnknownConfigKey: <key> on stderr.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Unknown key errors from loadOverridesFromPath include stable key name on stderr
- [x] #2 Unit test loads unknown key from temp file path (not only in-slice)
- [x] #3 make compare unknown_config_key_toml requires full key parity or KNOWN_DIFFERENCES updated
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Thread allocator through key-value parse path and duplicate unknown keys to owned storage. 2. Add loadOverridesFromPath unit test for unknown key. 3. Tighten compare.sh to full key parity and update KNOWN_DIFFERENCES.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified: mise exec -- zig build test (pass); make compare (18/18 pass, unknown_config_key_toml full parity).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Duplicated unknown config keys via rememberUnknownKey in config.zig; clearLastUnknownKey in main after stderr print. Added path-load unit test; compare.sh now uses assert_match for full key; removed KNOWN_DIFFERENCES workaround.
<!-- SECTION:FINAL_SUMMARY:END -->
