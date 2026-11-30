---
id: TASK-144
title: Move Homebrew formula to shared tap
status: Done
assignee:
  - '@codex'
created_date: '2026-07-03 19:43'
updated_date: '2026-07-03 20:00'
labels: []
dependencies: []
ordinal: 144000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Move Insomniac Homebrew formula ownership out of this source repo and into ShipWorthyAI/homebrew-tap. Future Insomniac releases should dispatch the tap updater so shipworthyai/tap/insomniac stays current.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Source repo no longer owns Formula/insomniac.rb
- [x] #2 Release workflow dispatches ShipWorthyAI/homebrew-tap update-formula.yml for insomniac releases
- [x] #3 README Homebrew install instructions point at shipworthyai/tap
- [x] #4 Tap formula validates against the current Insomniac release
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Moved formula ownership to ShipWorthyAI/homebrew-tap, added source release publishing to public tap assets, and verified tap install/test for shipworthyai/tap/insomniac. Local checks: actionlint, brew style, python unittest, make check, brew audit/fetch/test-bot/install/test. GitHub checks: homebrew-tap brew test-bot success, insomniac CI success, release workflow no-op success.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Moved Insomniac Homebrew formula to shipworthyai/tap, published the initial v0.0.0 binary asset, and wired future source releases to publish tap assets and dispatch formula updates.
<!-- SECTION:FINAL_SUMMARY:END -->
