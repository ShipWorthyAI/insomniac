---
id: TASK-103
title: Fix flaky signal unit tests under parallel cargo test
status: Done
assignee: []
created_date: '2026-06-28 15:01'
updated_date: '2026-06-28 15:36'
labels: []
dependencies: []
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
signal::tests share STOP_FLAG static; parallel runs cause signal_request_stop to fail when install() resets the flag concurrently.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 All insomniac signal tests pass under cargo test -p insomniac
- [x] #2 make check passes
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Serialized signal unit tests with a Mutex so parallel cargo test runs no longer race on STOP_FLAG. make check passes consistently.
<!-- SECTION:FINAL_SUMMARY:END -->
