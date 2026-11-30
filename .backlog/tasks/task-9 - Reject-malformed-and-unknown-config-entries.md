---
id: TASK-9
title: Reject malformed and unknown config entries
status: Done
assignee: []
created_date: '2026-06-27 19:31'
updated_date: '2026-06-27 19:53'
labels:
  - zig
  - config
  - bug
dependencies:
  - TASK-3
  - TASK-4
priority: medium
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Harden config parsing so malformed TOML/YAML-style lines and unknown keys fail clearly instead of silently falling back to defaults.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A non-empty non-comment line without the expected separator returns a parse error
- [x] #2 Unknown config keys return an explicit error that includes the offending key
- [x] #3 Existing valid JSON, TOML, and YAML examples still parse
- [x] #4 Tests cover malformed lines, typoed keys, and valid comments
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation: zig test src/config.zig --test-filter config — 6/6 tests passed (malformed lines, unknown keys, valid comments, existing JSON/TOML/YAML parsers).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Hardened loadKeyValueOverrides to return MalformedConfigLine for separator-less lines and UnknownConfigKey (with last_unknown_key) for unrecognized keys. Added unit tests and updated CLI_CONTRACT.md §3.6, §6.3, §7.2–7.3. main.zig prints UnknownConfigKey with offending key on config load failure.
<!-- SECTION:FINAL_SUMMARY:END -->
