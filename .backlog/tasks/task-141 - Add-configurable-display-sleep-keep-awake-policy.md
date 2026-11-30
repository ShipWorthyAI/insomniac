---
id: TASK-141
title: Add configurable display sleep keep-awake policy
status: Done
assignee:
  - '@codex'
created_date: '2026-07-02 01:14'
updated_date: '2026-07-02 02:08'
labels:
  - menubar
  - macos
  - config
dependencies: []
references:
  - TASK-140
modified_files:
  - crates/insomniac-core/src/config.rs
  - crates/insomniac-core/src/config/load.rs
  - crates/insomniac-core/src/config/tests.rs
  - crates/insomniac-core/src/runtime_status.rs
  - crates/insomniac-core/tests/config_defaults.rs
  - apps/menubar/src-tauri/src/state/keep_awake.rs
  - apps/menubar/src-tauri/src/state/keep_awake/tests.rs
  - apps/menubar/src-tauri/src/state/tests.rs
  - crates/insomniac/src/main.rs
  - crates/insomniac/src/tests.rs
  - crates/insomniac/src/tests/contract.rs
  - crates/insomniac/src/tests/once.rs
  - crates/insomniac/src/tests/integration.rs
priority: high
ordinal: 141000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Model Amphetamine-style display sleep policy in Insomniac: Active sessions should always keep the Mac awake, while a persisted setting chooses whether display sleep is allowed. Default remains display sleep allowed so screensaver/lock/hot-corner behavior works; disabling display sleep uses the stronger display-idle assertion.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Config has a persisted boolean setting for whether display sleep is allowed during Active menubar sessions, defaulting to allowed
- [x] #2 When display sleep is allowed, Active menubar sessions acquire PreventUserIdleSystemSleep
- [x] #3 When display sleep is not allowed, Active menubar sessions acquire PreventUserIdleDisplaySleep
- [x] #4 Dry Run still acquires no keep-awake assertion
- [x] #5 Tests cover both assertion modes plus release/restart behavior
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a display-sleep-allowed field to Config/Overrides/JSON/key-value parsing with default true.\n2. Update keep_awake to choose system-idle vs display-idle assertion from config and keep dry-run as no assertion.\n3. Add tests for default persistence, both assertion types, dry-run, and release behavior.\n4. Run focused config and keep_awake tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented allow_display_sleep config default true, JSON/TOML/YAML parsing and persistence, and keep-awake assertion selection: allowed display sleep uses PreventUserIdleSystemSleep; disallowed display sleep uses PreventUserIdleDisplaySleep; dry-run acquires no assertion. Focused tests passed: cargo test -p insomniac-core config::tests::, cargo test -p insomniac-core --test config_defaults, cargo test -p insomniac-menubar keep_awake, cargo fmt --all -- --check.

Full make check exposed direct CLI Overrides literals; added allow_display_sleep: None there so CLI options do not overwrite the persisted display-sleep policy.

After code-review feedback, split the oversized config and CLI test modules into focused Rust modules: config.rs now owns the public model/re-exports, config/load.rs owns parsing/persistence, config/tests.rs owns config tests, and CLI contract/once/integration tests are separated. All touched Rust files are at or below 248 pure LOC.

Final verification after the split passed: cargo fmt --all -- --check, git diff --check, cargo test -p insomniac-core config::tests::, cargo test -p insomniac-core --test config_defaults, cargo test -p insomniac -- --nocapture, cargo test -p insomniac-menubar keep_awake -- --nocapture, make check, focused Miri keep_awake, cargo tauri build, and installed-app pmset smoke for both assertion modes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the core Amphetamine-style display sleep policy. Insomniac now persists allow_display_sleep=true by default and chooses system-idle or display-idle assertions based on that policy while preserving dry-run, release, restart, and CLI override behavior. Final verification passed, including make check, focused Miri, release bundle build, and live installed-app pmset smoke.
<!-- SECTION:FINAL_SUMMARY:END -->
