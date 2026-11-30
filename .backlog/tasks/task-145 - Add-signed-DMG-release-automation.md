---
id: TASK-145
title: Add signed DMG release automation
status: Done
assignee: []
created_date: '2026-07-03 20:29'
updated_date: '2026-07-03 20:41'
labels:
  - release
  - ci
dependencies: []
priority: high
ordinal: 145000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Update Insomniac release automation so main-branch version bumps publish a signed and notarized Apple Silicon DMG while preserving the existing CLI/Homebrew tap release path. Add source-repo version sync tooling so Cargo and Tauri versions cannot drift.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CI runs the existing make check gate on pull requests and main, including a source-repo version consistency check.
- [x] #2 A version helper can print, check, and set the source repo version across Cargo and Tauri metadata while refreshing Cargo.lock.
- [x] #3 Main-branch releases publish only on Cargo workspace version changes, fail on duplicate vX.Y.Z tags, and keep existing CLI tarball plus Homebrew tap dispatch behavior.
- [x] #4 Release workflow builds, signs, notarizes, staples, verifies, and uploads the Apple Silicon menubar DMG using required GitHub secrets.
- [x] #5 README and related docs describe version updates, required release secrets, signed DMG publishing, and the preserved Homebrew tap flow.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Validation passed: bash -n scripts/version.sh; scripts/version.sh current/check/set 0.0.0; make version-check; actionlint .github/workflows/ci.yml .github/workflows/release.yml; git diff --check; make check; mise exec -- cargo run -p insomniac -- --help; make menubar-build; hdiutil verify target/release/bundle/dmg/Insomniac_0.0.0_aarch64.dmg. Local codesign verification remains unsigned as expected; release workflow verifies signing after Developer ID secrets are applied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added source-repo version sync tooling and CI enforcement, updated CI/main release workflows to publish signed/notarized Apple Silicon DMGs while preserving CLI tarball and ShipWorthyAI/homebrew-tap dispatch, made menubar DMG bundling CI-safe, and documented versioning/release secrets.
<!-- SECTION:FINAL_SUMMARY:END -->
