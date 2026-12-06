# M07 — Performance and stability

| Item | Value |
| --- | --- |
| Completion date | 2026-12-06 |
| Status | Complete |
| Local branch | `codex/m07-performance` |
| Starting commit | `75d8f467074478b0db40dcfcaaf036912a694803` |
| Implementation commit | `9da93da5c3ba7b017d3978d46342e5a4b102f4ba` |

## Performance

The M06 release baseline confirmed 32 full-chart uploads for 32 cursor moves. M07 retains a base image for unchanged data and geometry and draws the crosshair and sample marker in a bounded transparent strip. Same-pixel moves still update the exact text readout. Each image has its own app-owned number. Both are cleared on resize, an overlay, a route without a plot, or exit. Independent review found a clear-screen/cache mismatch when the render loop noticed the resize before the resize event. The final version invalidates the images when either path sees the resize.

The three-run release benchmark cut output for 32 cursor moves from 3,484,226 to 126,652 bytes. Median application CPU for the workload went from 110 ms to 10 ms. The median run p95 to last PTY output went from 4.66 ms to 0.92 ms. Forced-cell output stayed the same. Idle output and observed CPU ticks were zero in all runs. [Methods, variation, and commands](../PERFORMANCE.md#m07-release-benchmark) · [Per-run output and resource values](evidence/M07-terminal.json)

## Stability

Real Kitty displayed the transparent cursor, retained exact sample timestamps and rates, and recovered Kitty graphics after falling back to cells at 260 × 80. The stress walkthrough alternated profile sizes down to 60 × 17 and returned to 64 × 20 eight times. It included Help, wallet details, archived online and offline samples after omission, and empty Solo history. The native stress trace recorded 17 base and 76 cursor placements with 93 scoped deletions. Separate `q` and SIGTERM runs each cleaned up all three placements before alternate-screen exit. Forced cell emitted zero placements. All four runs restored the parent terminal mode. [Kitty stability details](../PERFORMANCE.md#m07-kitty-stability)

## Build and regression checks

- Rustfmt, debug and release offline builds, and strict Clippy passed.
- 33 Rust tests passed on Rust 1.88.0 and 1.85.0. The cursor raster test decodes the PNG and checks transparency, the vertical guide, and the opaque selection.
- Eight PTY tests passed in forced cell, forced ASCII, and auto with an unanswered probe. They cover filtering, archive access, resize, and restoration on normal quit, interrupt, termination, and noninteractive startup failure.
- The benchmark's cursor-cache check failed on the M06 baseline with 32 base uploads and passed for the M07 release with zero base uploads and 29 cursor uploads.

M07 is complete. M08 is the final UI review and user approval milestone. [Current handoff](../HANDOFF.md)
