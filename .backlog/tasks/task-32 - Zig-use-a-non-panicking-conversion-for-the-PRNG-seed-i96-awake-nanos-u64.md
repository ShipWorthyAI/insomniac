---
id: TASK-32
title: 'Zig: use a non-panicking conversion for the PRNG seed (i96 awake nanos -> u64)'
status: Done
assignee: []
created_date: '2026-06-27 21:38'
updated_date: '2026-06-27 23:39'
labels:
  - code-audit
  - robustness
  - zig
dependencies:
  - TASK-23
references:
  - 'zig/src/main.zig:68'
  - 'crates/insomniac/src/main.rs:111-117'
priority: low
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ROBUSTNESS (Zig; latent safe-build panic, no observable parity impact). zig/src/main.zig:68 does `DefaultPrng.init(@intCast(std.Io.Clock.awake.now(io).nanoseconds))`. Timestamp.nanoseconds is i96; @intCast to u64 panics in Debug/ReleaseSafe (the default build) if the value is negative or exceeds 2^64-1. The monotonic awake clock won't trigger it in practice, but it is a latent safe-build panic vector and diverges from Rust which truncates (`as u64`, panic-free). Replace with a wrapping/truncating conversion (e.g. @truncate of the low 64 bits) so it can never panic. Seed source need not match Rust — offsets are compared by pattern, not exact value.

Part of the main.zig serialization chain. DEPENDS ON TASK-23 (file-contention: both edit zig/src/main.zig).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 zig/src/main.zig seeds the PRNG via a truncating/wrapping conversion that cannot panic for any i96 input (no @intCast that can trap)
- [x] #2 A Zig unit test (or compile-time-checked helper) demonstrates the conversion accepts large and negative i96 values without panicking and yields a u64 seed
- [x] #3 zig build test passes and zig fmt --check passes; runtime jitter behavior (offset {1,2}) unchanged
<!-- AC:END -->
