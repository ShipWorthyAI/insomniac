---
id: TASK-146
title: Add GitHub release secret setup script
status: Done
assignee: []
created_date: '2026-07-03 22:25'
updated_date: '2026-07-03 22:35'
labels:
  - release
  - tooling
dependencies: []
priority: medium
ordinal: 146000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Copy the reusable Developer ID p12 into an ignored repo-local path and add a script that prompts for signing/notarization/tap values, derives base64 secrets, and uploads the GitHub Actions secrets required by the Insomniac release workflow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Developer ID p12 is available at a stable repo-local ignored path and cannot be committed accidentally.
- [x] #2 A setup script prompts for sensitive values without echoing passwords or token contents.
- [x] #3 The script sets all Apple and Homebrew secrets required by .github/workflows/release.yml using gh secret set.
- [x] #4 The script verifies the selected p12 can be decoded with the provided password before uploading secrets.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep the Developer ID p12 at certificates/Certificates.p12 and ignore local signing material in git.
2. Add a standalone Bash setup script that prompts for release workflow values, verifies the p12 password, base64-encodes certificate/key files, and uploads required GitHub Actions secrets.
3. Document the local setup command and validate the script without uploading real secrets.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented a dependency-free Bash script at scripts/setup-github-release-secrets.sh. It sets the nine secrets used by .github/workflows/release.yml: APPLE_DEVELOPER_ID_CERTIFICATE_BASE64, APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD, APPLE_KEYCHAIN_PASSWORD, APPLE_SIGNING_IDENTITY, APPLE_TEAM_ID, APPLE_API_ISSUER, APPLE_API_KEY, APPLE_API_PRIVATE_KEY_BASE64, and HOMEBREW_TAP_TOKEN.

Validation passed: bash -n scripts/setup-github-release-secrets.sh; scripts/setup-github-release-secrets.sh --help; shellcheck scripts/setup-github-release-secrets.sh; stubbed gh integration run with a temporary generated p12 and p8.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a standalone Bash script to configure release GitHub Actions secrets from local signing material, documented the command, and ignored repo-local certificate/key files so the reusable p12 remains untracked. Verified with bash syntax checking, shellcheck, help output, and a stubbed gh integration run using a generated temporary p12.
<!-- SECTION:FINAL_SUMMARY:END -->
