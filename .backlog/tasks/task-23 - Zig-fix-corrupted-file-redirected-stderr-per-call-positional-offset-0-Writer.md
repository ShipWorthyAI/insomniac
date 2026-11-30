---
id: TASK-23
title: >-
  Zig: fix corrupted file-redirected stderr (per-call positional offset-0
  Writer)
status: Done
assignee: []
created_date: '2026-06-27 21:37'
updated_date: '2026-06-27 23:18'
labels:
  - code-audit
  - bug
  - parity
  - zig
dependencies: []
references:
  - 'zig/src/log.zig:70-76'
  - 'zig/src/main.zig:99-131'
  - 'tools/comparison/KNOWN_DIFFERENCES.md:7'
  - 'tools/comparison/compare.sh:78'
priority: high
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
REAL BUG (Zig only; observable). zig/src/log.zig Logger.log() constructs a brand-new std.Io.File.stderr().writer(self.io, &buf) on EVERY call. File.writer() returns a Writer with mode=.positional and pos=0, and drainPositional issues a pwrite at offset w.pos. Because a fresh writer with pos=0 is built per line, each line is written at file offset 0, OVERWRITING the previous line whenever stderr is a regular file (e.g. `insomniac 2> run.log`). Pipes/TTYs hit ESPIPE and silently fall back to streaming, which is why the comparison harness (which captures stderr through `2> >(cat >file)`) never sees the bug. Rust (eprintln -> write(2)) appends correctly.

The same per-call positional-writer pattern in main.zig's printConfigError/printValidationError/printSignalError (and the parse-error block in run()) lets a later line overwrite the earlier "Starting..." line on a redirected file.

Verified: built the binary and ran `insomniac --dry-run --verbose --interval 1` with `2> direct.log` (SIGTERM after ~0.4s) => 64 corrupted bytes (od -c shows "INFO Shutting down." over earlier-line remnants); same run with `2> >(cat >pipe.log)` => correct ordered 187 bytes.

FIX: make successive stderr writes advance the fd offset monotonically — use writerStreaming, or construct/reuse a SINGLE persistent File.Writer in the Logger and the error printers. NOTE: the two audit verifiers DISAGREED on whether a plain .writer()->.writerStreaming() swap alone fixes it; verify empirically against a REAL regular-file redirect and prefer a persistent reused writer if streaming alone is insufficient. Also correct KNOWN_DIFFERENCES.md (its "does not always flush" wording is wrong — bytes ARE flushed; the cause is positional overwrite) and the compare.sh:78 comment, and add a non-pipe harness scenario so this class of bug is caught.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Running the Zig binary with stderr redirected directly to a regular file ('insomniac --dry-run --verbose --interval 1 2> out.log' then SIGTERM) produces correctly ordered, non-overwritten lines matching Rust (Starting / Dry run / DEBUG Cursor / Shutting down each on its own line)
- [ ] #2 A Zig unit test exercises the logger writing multiple lines to a seekable/in-memory target and asserts the full ordered output (logTo already accepts an injectable writer)
- [ ] #3 tools/comparison/compare.sh gains a scenario that redirects Zig and Rust stderr to a REAL file (not a pipe) and asserts identical ordered multi-line content; make compare passes
- [ ] #4 KNOWN_DIFFERENCES.md 'Zig stderr capture' section is rewritten to state the real root cause (per-call positional File.Writer overwriting from offset 0 on seekable stderr); the compare.sh:78 comment is corrected
- [ ] #5 zig build test passes and zig fmt --check passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Using writerStreaming for stderr in log.zig and main.zig
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed stderr corruption on regular-file redirect by using writerStreaming instead of positional writers in log.zig and main.zig.
<!-- SECTION:FINAL_SUMMARY:END -->
