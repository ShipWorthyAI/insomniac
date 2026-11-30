---
id: TASK-122
title: Rename 'Jitter' to 'Blink' everywhere
status: Done
assignee: []
created_date: '2026-06-29 22:53'
updated_date: '2026-06-30 01:35'
labels:
  - refactor
  - docs
milestone: m-4
dependencies: []
ordinal: 121000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rename the product concept from 'Jitter' to 'Blink' across code and docs: code identifiers (jitter module/functions, EngineEvent::Jittered, etc.), user-facing log/status strings ('Jittered cursor by ...' and 'would jitter ...'), tray/menu text, and docs (README, PLAN, FUTURE, docs/CLI_CONTRACT.md). NOTE: this changes user-visible CLI output, so the CLI contract and any tests asserting the old strings (cli/core tests) must be updated too. Cross-cutting: touches shared files (engine.rs, state.rs, cli) so it is NOT cleanly parallel with the menu tasks.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No user-facing 'jitter' wording remains in code output, tray, or docs
- [ ] #2 docs/CLI_CONTRACT.md and all tests are updated to 'blink' and pass
- [ ] #3 cargo build, test, and clippy are green
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Renamed the "Jitter" product concept to "Blink" across the entire codebase.

Core changes:
- `crates/insomniac-core/src/jitter.rs` deleted; `blink.rs` created in its place (git detected 97% rename similarity)
- `JitterResult` → `BlinkResult`; `jitter::perform` → `blink::perform`
- `EngineEvent::Jittered(JitterResult)` → `EngineEvent::Blinked(BlinkResult)`; `DryRun` payload type updated to `BlinkResult`
- `RuntimeStatus.next_jitter_at_ms` → `next_blink_at_ms` (JSON field rename; ephemeral file so no migration needed)
- `format_next_jitter_in` → `format_next_blink_in`; status output key `next_jitter_in:` → `next_blink_in:`

CLI-facing strings:
- "Jittered cursor by ({},{}) px" → "Blinked cursor by ({},{}) px"
- "Dry run: would jitter cursor by ({},{}) px" → "Dry run: would blink cursor by ({},{}) px"
- Help text: "blink loop", "interval between blinks", "one blink cycle"

Docs: CLI_CONTRACT.md §2/4/8/9/11/13–16 updated; README, PLAN, FUTURE, crates/insomniac/README.md updated.

All test names, assertion strings, and import paths updated. `make check` passes: 92 tests, clippy -D warnings clean, fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
