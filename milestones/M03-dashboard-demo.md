# M03 — Dashboard components and demo data

## Metadata

- **Completion date:** 2026-12-06
- **Agent:** Codex
- **Status:** Complete
- **Branch:** `codex/m03-dashboard-demo`
- **Starting commit:** `bcef4ace5eb5c105973af7f97a86e9332d02f5f4`
- **Implementation commit:** `4f648170fe0f4eccfe264b669c73d9a89dc7cff9`
- **Related documents:** [M03 plan](../docs/superpowers/plans/2026-12-06-m03-dashboard-demo.md), [API reference](../HASHVAULT-API.md), [visual design](../UI-DESIGN.md), and [handoff](../HANDOFF.md)

## Objective and starting state

Populate the M02 shell with real-shaped data and implemented dashboard components. The user authorised a real HashVault request for the demo. The starting shell rendered unloaded panels and already supported route focus, resize recovery, and terminal cleanup.

## API capture

A one-time request to HashVault at 2026-12-06 05:55:15 UTC returned HTTP 200 for `GET /v3/monero/wallet/{address}/stats?workers=true&chart=false`. The wallet address was read from the supplied API notes and used only for the provider request. The [fixture](../src/data/fixtures/hashvault-wallet.json) keeps the consumed fields and the captured values. The raw capture was processed in memory and worker names were replaced with `worker-01` and `worker-02`. The live response returned 10,075 H/s collective, two collective workers both reported online, and an empty solo roster with zero hashrate.

## Work completed

- Populated the rate cards, wallet and payout ledger, provider share counters, current roster, and worker inspector. The demo header shows capture time. Roster rows display both the reported worker state and its independently reported rate.
- Added a deterministic replay with 30-second virtual steps. A fresh complete response replaces a roster, including empty arrays. Failed or missing sections retain last complete rows as stale, independent of reported worker flags. Omitting a worker leaves its earlier recorded observations available in Worker History.
- Implemented selecting and scrolling reported rows and archived workers, with a shortcut from a current row to its recorded samples. Long worker names elide at cell boundaries in a table and remain readable in the inspector.
- The independent review identified that the initial cold-start simulation discarded an existing roster. The final implementation presents the separate no-response roster without clearing playback history or remembered selections. Added regression tests for both cases.

## Files changed

| Files | Responsibility |
| --- | --- |
| `src/data/` and its embedded fixture | Source-shaped data fields, freshness, deterministic scenes, and in-memory observations. |
| `src/app.rs`, `src/ui/panels.rs` and `src/ui/` | Identity-based selection, roster and archive rendering, metrics, wallet ledger and inspector. |
| `tests/pty_shell.py` | Regression check for real-derived startup rows and explicitly labelled offline replay, alongside terminal checks. |
| `screenshots/m03/` | Kitty captures of the real snapshot, the minimum viewport, the inspector, and replay cases. |
| [Architecture](../ARCHITECTURE.md), [API reference](../HASHVAULT-API.md), and [README](../README.md) | Provenance, replay design, and run instructions. |

## Validation and acceptance

| Check | Result |
| --- | --- |
| Source and identity audit | Display fields match the sanitised capture. The embedded JSON contains fixture worker aliases and no wallet address. |
| Kitty 0.51.1 under Sway 1.12 | Checked startup, 144 × 40, 80 × 24 and 64 × 20, detail view and archive, then replayed offline, stale, omitted, complete empty, returned, no response, and 27-row states. Verified Solo zero and empty states, returning to the capture, and terminal cleanup on quit. |
| `cargo fmt --all -- --check`, `cargo build --locked --offline`, and `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo test --locked --offline` and `CARGO_TARGET_DIR=/tmp/hashvault-m03-msrv cargo +1.85.0 test --locked --offline` | 17 tests passed on Rust 1.88.0 and 1.85.0. |
| `python3 tests/pty_shell.py` | Five cases passed, including the captured startup and offline replay. |

[API capture](../screenshots/m03/api-capture-overview.png), [64 × 20 capture](../screenshots/m03/api-capture-minimum.png), [worker inspector](../screenshots/m03/api-capture-inspector.png), [reported offline](../screenshots/m03/replay-offline.png), [stale roster](../screenshots/m03/replay-stale.png), [archived worker](../screenshots/m03/replay-archived.png), and [long roster](../screenshots/m03/replay-scroll.png).

The dashboard, fixture, and replay meet M03 scope. The capture requested wallet statistics and workers, so the wallet chart has no captured series. Worker History currently shows the last recorded observation and sample count. M04 is the plotting milestone.

## Handoff

Continue from [HANDOFF.md](../HANDOFF.md) when M04 is authorised. Use the capture's actual units and the in-memory observation model for chart work. Include the cell fallback, gap handling, explicit Y-axis rate units, and Kitty placement verification from M01.
