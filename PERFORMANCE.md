# Performance and stability

The target is a local dashboard running in Kitty under Sway on the user's Arch Linux laptop. The goals are low idle CPU use, bounded memory, readable redraws during input and resize, and reliable terminal restoration.

## Rendering and resource risks

- Redraw in response to visible changes and choose an update cadence that suits the data and interactions. Check that idle event handling can block or wait efficiently.
- Measure chart generation and terminal graphics transfers. Reuse output when inputs allow it, and bound sample and image sizes to the viewport and time range.
- Track memory through repeated updates, chart range changes, and resizes. Watch for retained sample buffers, generated images, and unnecessary allocation during render.
- Validate terminal mode cleanup after normal quit and handled failures when the interactive shell exists.

## Measurement plan

Use a release build and repeatable demo scenarios at documented terminal sizes. Record the commit, Rust toolchain, Kitty version, terminal dimensions, sample counts, scenario duration, and measurement commands. Compare idle, steady updates, resize, and rapid interaction. Record CPU time, RSS, and frame or input latency as appropriate, and include the baseline and observed variation when comparing changes.

M00 verified CLI startup and exit. M07 records the first interactive release measurements.

## M01 renderer review plan

The M01 mockups establish cell budgets. They record no application rendering or resource benchmarks. The default rendering path remains a Ratatui cell frame. M04 will compare that chart against one bounded Kitty graphics placement on the same demo series and the same viewport. Check idle redraws, update and resize work, image transfer count and bytes, and loss of a graphics capability. Retain the cell chart if Kitty rendering cannot clear placements reliably or produces no clear visual benefit.

Use a consistent demo time and capture at least 136 × 36, 104 × 28, 80 × 24, and the 64 × 20 minimum. Exercise large and sparse histories, rapid resizes across profile boundaries, plot/inspector transitions, and exit after startup failure. Record render duration and output bytes for identical scenarios with the cell path and the experimental graphics path. Compare available exact data readouts and terminal restoration as well as speed. [Visual design](UI-DESIGN.md) and [rendering contract](ARCHITECTURE.md#kitty-rendering)

### Refined Kitty design

The revised mockups demonstrate two-row Kitty text and one antialiased chart placement. During implementation, measure the terminal bytes and redraw cost for both enhancements, including narrow windows and returning from an overlay. Test a worker dropping from the reported roster while its history view is open. The live list changes immediately on the fresh complete response, while the historical chart still displays its stored points.

## M02 shell

M02 redraws on input that changes state and on resize. The event loop batches up to 16 inputs before repainting and checks termination signals while idle. The shell has no periodic frame refresh. Kitty screenshots and PTY transition tests validate the terminal behaviour. Application resource benchmarks remain scheduled for M07.

## M04 chart rendering

The cell and Kitty paths reduce the series into time buckets sized to the plot, retaining extrema and gaps. The M04 adapter capped the raster at one million pixels and kept an app-owned image. M07 extended that model with a small cursor image so the base can be retained while inspecting samples.

## M07 release benchmark

The benchmark ran on the Intel Core i3-1125G4 Arch Linux laptop with Rust 1.88.0. It uses a drained Linux PTY at 136 × 36 with 8 × 18 pixel cells. The native run answers the startup query to exercise the application's Kitty protocol path. The cell run forces Braille. Each path ran three times on the M06 baseline and the M07 implementation. Stages covered five seconds of idle, 32 daily chart cursor moves, 16 range changes, two full roster replays including the 27-worker scene, sparse archived workers and Help, and four resize cycles from 136 × 36 through 104 × 28, 80 × 24, 64 × 20, and 60 × 17 and back. The fixtures provide 2,880 daily, 1,009 weekly, and 1,441 monthly wallet points. [Per-run measurements](milestones/evidence/M07-terminal.json)

Visual and terminal lifecycle checks ran separately in real Kitty. The benchmark timing measures from the end of input dispatch to the last PTY read in each action window. It excludes Kitty rendering and the compositor. Each action observes output for at least 40 ms. The CPU clock reports 10 ms ticks. RSS and high-water values cover the application process.

| Native-protocol workload | M06 output | M07 output | M06 → M07 median CPU | M06 → M07 median run p95 to last PTY output |
| --- | ---: | ---: | ---: | ---: |
| Idle, five seconds | 0 B | 0 B | 0 → 0 ms observed | No output |
| 32 cursor moves | 3,484,226 B | 126,652 B | 110 → 10 ms | 4.66 → 0.92 ms |
| Range changes | 2,002,872 B | 2,027,888 B | 70 → 70 ms | 6.25 → 5.81 ms |
| Demo replay | 423,164 B | 423,164 B | 20 → 20 ms | 4.51 → 4.59 ms |
| Sparse history and Help | 309,540 B | 148,620 B | 10 → 10 ms | 1.16 → 1.08 ms |
| Resize cycles | 1,012,972 B | 1,024,932 B | 40 → 30 ms | 4.38 → 4.49 ms |

Cursor output fell 96.4%. The original run uploaded 32 full chart images. M07 uploaded zero full charts and 29 cursor strips, retaining the strip across movements that projected to the same pixels. Cursor output p95 ranged 4.40–4.81 ms on M06 and 0.78–0.94 ms on M07. Native peak application RSS over the full workload ranged 5.86–5.98 MiB on M06 and 5.88–6.07 MiB on M07. Forced-cell cursor output stayed at 4,450 bytes and full-workload peak RSS on M07 ranged 4.80–4.88 MiB. Both modes emitted zero idle bytes and used zero observed CPU ticks in all runs. The separate strip adds about 1.25% and 1.18% output to range changes and resize cycles respectively. Those actions still change the base geometry or series.

Build each commit with the same Rust toolchain and run the same harness against both release executables. The baseline commit is `75d8f467074478b0db40dcfcaaf036912a694803` and the measured implementation is `9da93da5c3ba7b017d3978d46342e5a4b102f4ba`. The native cursor-cache check applies to M07.

```sh
cargo build --release --locked --offline
python3 -B tests/bench_terminal.py target/release/hashvault-tui --mode native
python3 -B tests/bench_terminal.py target/release/hashvault-tui --mode cell
python3 -B tests/bench_terminal.py target/release/hashvault-tui --mode native --check-cursor-cache
```

## M07 Kitty stability

Kitty 0.51.1 on isolated headless Sway 1.12 displayed the base trace and transparent cursor with exact timestamps and rate units. Eight rapid profile cycles restored the focused 7d chart at 64 × 20. At 260 × 80 the raster exceeded the pixel cap and the readable cell chart took over. Returning to 144 × 40 restored Kitty graphics. The archived worker remained selectable after omission, with earlier offline and online points. Help, wallet overlays, and empty Solo history remained usable in both modes. Exit by `q`, Ctrl+C, and SIGTERM restored the parent screen and terminal settings. Every Kitty upload had a deletion scoped to its app-owned image number, and forced cell emitted no image protocol. [M07 report](milestones/M07-performance.md)
