# M04 — Charts and advanced terminal graphics

## Metadata

| Item | Value |
| --- | --- |
| Completion date | 2026-12-06 |
| Agent and status | Codex, complete |
| Local branch | `codex/m04-charts` |
| Starting commit | `abf4c5b61f8784e44ef0a6ff4d48eab62a524cf8` |
| Implementation commit | `1f92de75afd713deff0ea90f0b8d026fbd79c490` |

[M04 plan](../docs/superpowers/plans/2026-12-06-m04-charts.md) · [Visual design](../UI-DESIGN.md#metrics-and-chart-contract) · [Architecture](../ARCHITECTURE.md#kitty-rendering)

## Wallet API capture and offline demo

The same wallet used for M03 supplied the chart responses on 06 Dec 2026 at 06:12 UTC. Each request to `GET /v3/monero/wallet/{address}/stats` returned HTTP 200. The [API reference](../HASHVAULT-API.md#m04-chart-capture) records the requests and the [embedded fixture](../src/data/fixtures/hashvault-charts.json) keeps the original timestamps and rates for both modes.

| Range | Query | Points | Observed cadence | Latest collective sample |
| --- | --- | ---: | --- | --- |
| 24h | `?poolType=false` | 2,880 | 30 seconds | 5,368 H/s at 06:11:30 UTC |
| 7d | `?poolType=false&period=weekly` | 1,009 | 10 minutes | 7,453 H/s at 06:00:00 UTC |
| 30d | `?poolType=false&period=monthly` | 1,441 | 30 minutes | 8,981 H/s at 05:30:00 UTC |

The fixture contains only the capture time and the `[ts, ch, sh]` triples. The sanitised fixture matches the extracted response values. The wallet summary uses the separate M03 snapshot at 05:55 UTC. Overview labels both times, including at the minimum size. Worker History uses local demo observations. The Overview roster still follows the current complete reported roster, and earlier observations remain available after omission.

## Chart model and unit labels

The chart plots elapsed UTC time with a zero baseline, unit-bearing ticks such as `16 kH/s`, and shared limits and gaps in both renderers. It retains in-bucket extrema and endpoints. Wallet charts include all returned buckets and leave the interval after the last sample blank up to capture time. Local charts leave missing or skipped observations blank and identify the available coverage. Point inspection displays the full sample rate, timestamp, and worker state where applicable. The initial daily sample reads `06 Dec 06:11:30 UTC` and `5.368 kH/s`.

The independent review identified ambiguity between the capture times, missing worker-state labelling, and a clipped trailing interval. The final implementation labels both capture times, displays `Unknown` for missing worker state, and extends the wallet's chart window through capture time.

## Kitty graphics verification

Kitty 0.51.1 under isolated headless Sway 1.12 displayed the filled plot. The walkthrough covered both latest and adjacent samples, the three ranges, the Solo zero series, Worker History, the Help overlay, and transitions between views. It resized from 144 × 40 through 60 × 17 to 64 × 20, preserved the selected range, and then returned to 144 × 40. On quit with a chart visible, Kitty restored the parent screen and the original `stty` mode. The recorded output contained 15 uploads and 15 scoped deletions using the same app-owned image number. The last deletion preceded alternate-screen exit. [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/)

[Kitty Overview](../screenshots/m04/kitty-overview.png) · [Exact point](../screenshots/m04/kitty-point.png) · [7d](../screenshots/m04/kitty-weekly.png) · [30d](../screenshots/m04/kitty-monthly.png) · [64 × 20](../screenshots/m04/kitty-minimum.png) · [Worker History](../screenshots/m04/kitty-worker-history.png) · [Help overlay](../screenshots/m04/kitty-overlay.png)

## Cell fallback verification

The same Kitty walkthrough passed with `HASHVAULT_TUI_GRAPHICS=cell`, showing the Braille trace, Y-axis units, and exact sample readouts. That run emitted zero Kitty graphics commands and preserved the parent screen and TTY mode. The PTY chart test also passed with an unanswered graphics probe in auto mode and with the ASCII plot selected. [Cell Overview](../screenshots/m04/cell-overview.png)

## Build and regression checks

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo build --locked --offline` | Passed. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo test --locked --offline` and `CARGO_TARGET_DIR=/tmp/hashvault-m04-msrv cargo +1.85.0 test --locked --offline` | 23 tests passed on Rust 1.88.0 and 1.85.0. |
| `python3 tests/pty_shell.py` | Six cases passed, including chart focus, resize recovery, quit, Ctrl+C, and SIGTERM. |

## Handoff

M04 acceptance is complete. Continue with M05 only when authorised. M07 owns resource measurement and profiling the current cursor-triggered Kitty raster refresh. Live collection and persistent worker history remain pending UI approval. [Current handoff](../HANDOFF.md)
