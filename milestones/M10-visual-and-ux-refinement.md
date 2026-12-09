# M10 — Visual and UX refinement

| Item | Value |
| --- | --- |
| Status | Complete on 2026-12-09 |
| Branch | `opencode/m10-visual-ux` |
| Verified implementation range | `82274a1..e5e8469` |
| Approved scope | [M10 plan](../docs/superpowers/plans/2026-12-08-m10-visual-and-ux-refinement.md) |

## Implementation decisions

**Verified visual fixes (Scope A)**
- The wide Overview rail folds `Wallet share counters` into the lower half of `Wallet and payout`, removing the separate strip while the rail is at least 14 rows tall. The wallet overlay keeps its own counters. `a005a33`
- The demo clocks are labelled by role: the header shows `DEMO · captured …` and the chart subtitle `HashVault · ends …`. The header source slot widened from 27 to 33 columns at wide sizes. `a005a33`
- Workers panels fill their height: the inspector groups `Averages` and `Shares and timing` sections with the share-quality row and a 24 h sparkline from local history, and the roster carries a fleet shares and quality summary. Worker state renders as bounded chips (`[● Online ]`) in both tables. `7cb38ba`
- The chart projection keeps one column between the focused sample marker and the right border, covering both the cell and Kitty-graphics render paths. `3ecfdcd`
- The reported caret artifact was reproduced against a pointer-free framebuffer capture: no caret exists in any chrome row; the bar in the reviewed screenshots was the mouse pointer. No code change.

**Interaction and information (Scope B)**
- `Esc` clears an active filter before going back, `j`/`k` step rows, `h`/`l` step the chart sample when the chart is focused (the roster `h` history binding is preserved), `g`/`G` jump to the fleet or catalogue edges, `s` cycles the roster sort with the order in the panel title, `Space` pauses auto-refresh, and `c`/`C` copy the live wallet address or selected worker name through OSC 52. `ee29ca2`
- The wallet rail estimates the payout ETA from the recent credited rate, the fleet strip colour grades freshness (green under a minute, amber under five, coral after) with the report age, the rate column marks significant drops with `▾`, the filter row shows a live match count while typing, the terminal title carries the rate and fleet status, and the demo footer hints `set HASHVAULT_WALLET for live data`. `872064b`
- Enter deep-links from Overview rows and `h` opens worker history; both were verified as already implemented. The live refresh status line from M09 already covers B22.

**Promoted backlog items**
- `e`/`E` export the recorded worker history for the current mode and range to CSV or JSON under the XDG data directory, with the path or error shown in the footer until the next key. The export timestamp uses `SystemTime` formatted through the shared `utc` helper because `chrono` runs without the clock feature. `bc30adb`
- The `?` overlay groups shortcuts by Global, Overview, Workers, and History with the live or demo refresh row. `bc30adb`

**Mouse**
- Additive mouse support: clicks switch the header tabs, clicks and drgs select roster and catalogue rows through published hit rectangles, and scroll steps the current selection or sample. Hit targets are cleared under overlays so modal screens stay keyboard-only. Mouse capture is disabled before leaving the alternate screen. `e5e8469`

## Validation

- `CARGO_TARGET_DIR="$PWD/target/check-m10" ./scripts/check.sh` passed on 2026-12-09: formatting clean, locked offline debug and release builds, strict Clippy, all 66 Rust tests, and all 8 offline PTY tests (0.397 s). The PTY suite confirms the alternate screen, cursor, and mouse-capture modes restore correctly.
- Fresh Kitty captures at the user's full-screen size with kitty graphics: [Overview](../screenshots/m10/overview-wide.png) · [Workers](../screenshots/m10/workers-wide.png) · [History](../screenshots/m10/history-wide.png) · [Help overlay](../screenshots/m10/help-overlay.png). The 64 × 20 layout is covered by the offline render tests and PTY checks; the harness could not produce a minimum-size screenshot this round.
- The user ran the release build interactively and confirmed it working on 2026-12-09.

## Acceptance results

- Scope A criteria met: the rail, Workers balance, marker inset, state chips, and clocks are fixed in the captures; A6 closed as a capture artifact.
- Scope B and promoted items verified by the 66-test suite and the captures above.
- The roadmap and handoff record M10 complete; M11 pool statistics follows.
