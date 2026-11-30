---
id: TASK-62
title: >-
  Correct the stale 'Zig stderr does not flush' narrative in KNOWN_DIFFERENCES
  and compare.sh
status: To Do
assignee: []
created_date: '2026-06-28 00:21'
updated_date: '2026-06-28 06:29'
labels:
  - code-audit-r2
  - docs
dependencies: []
references:
  - 'tools/comparison/KNOWN_DIFFERENCES.md:5-7'
  - 'tools/comparison/compare.sh:122'
  - 'zig/src/log.zig:14'
priority: low
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
DOCS. tools/comparison/KNOWN_DIFFERENCES.md (lines 5-7) and a comment in tools/comparison/compare.sh (~line 122, justifying the `2> >(cat >file)` pipe capture) attribute the Zig stderr-capture workaround to the writer "not always flushing" contract messages on non-TTY/regular-file redirects. That root cause is now WRONG: the round-1 fix (TASK-23; zig/src/log.zig:14 "positional writers overwrite at offset 0") switched the logger and stderr error printers to writerStreaming, and a direct file redirect now produces output byte-identical to the pipe (verified: `--interval abc 2>file` vs `2> >(cat >file)` produce identical output).

FIX: rewrite the KNOWN_DIFFERENCES 'Zig stderr capture' narrative to cite the real (now-fixed) root cause — per-call positional offset-0 overwrite, resolved via the streaming writer — and note the pipe capture is now optional/defensive rather than required. Correct the compare.sh comment to match. NOTE: depends on TASK-57 (both edit KNOWN_DIFFERENCES.md + compare.sh) to avoid a merge conflict.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 KNOWN_DIFFERENCES.md no longer attributes the behavior to 'not flushing'; it cites the positional offset-0 overwrite fixed via the streaming writer
- [ ] #2 The compare.sh stderr-capture comment matches the corrected rationale and notes the pipe is now optional
- [ ] #3 `make check` passes
<!-- AC:END -->
