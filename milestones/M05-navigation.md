# M05 — Navigation and interactions

| Item | Value |
| --- | --- |
| Completion date | 2026-12-06 |
| Status | Complete |
| Local branch | `codex/m05-navigation` |
| Starting commit | `386a500dd2e1366fdb94cf3bcbea245ca02846f4` |
| Implementation commit | `16cc60b111ba20af457f68e42eb196d957fc8861` |

[M05 implementation plan](../docs/superpowers/plans/2026-12-06-m05-navigation.md) · [Keyboard design](../UI-DESIGN.md#keyboard-and-state) · [Current handoff](../HANDOFF.md)

## Keyboard navigation

Kitty 0.51.1 under Sway 1.12 exercised route shortcuts, Tab and Shift+Tab, contextual Enter, Escape, sample inspection, and Ctrl+C. The catalogue has the same pane and selected identity in a wide rail and a compact overlay. The walkthrough moved through 144 × 40, 104 × 27, 60 × 17, and 64 × 20. Returning from below minimum preserved the editor, draft, and selected worker. Ctrl+C from the editor restored the parent screen and its original terminal mode. The output trace showed 11 Kitty image placements and 11 matching deletions.

Independent review caught an Escape press consumed by a hidden inspector in empty Solo, a filtered Workers selection leaking into Overview when the filter was cleared, and unavailable keyboard actions shown in the empty-state footer. These were corrected. Regression tests cover Escape and selection after clearing.

## Archive picker

The catalogue reads the local archive for the active mining mode. In Kitty, Up/Down scrolled all 27 recorded identities at the minimum size. The visible window moved from rows 1–12 to rows 16–27 and kept the selected row visible. Pressing Enter opened its chart. Tab and Shift+Tab moved between the chart and picker, and Escape returned to the chart.

[Wide archive](../screenshots/m05/archive-wide.png) · [Compact picker](../screenshots/m05/archive-compact.png) · [Draft after resize](../screenshots/m05/archive-draft-minimum.png) · [Scrolling at 64 × 20](../screenshots/m05/archive-scroll-bottom.png)

## Name filtering

Workers and Worker History keep separate applied queries per mode. Matching uses case-insensitive substrings. Enter applies the draft, Escape cancels, and Ctrl+U followed by Enter restores all rows. The Kitty walkthrough checked an uppercase query, cancellation with printable shortcut keys in the draft, zero matches and recovery, and the unchanged reported fleet total. The `h` shortcut opened the selected current worker's chart. A regression test covers the shortcut clearing a conflicting archive filter.

[Filtered Workers](../screenshots/m05/workers-filtered.png)

## Local history after a worker disappears

The offline replay covers a returned offline row, a failed refresh, and a complete response omitting `worker-01`. Kitty showed the row in Overview while reported offline and removed it after omission. The archive still found it under `No longer reported`. Enter opened its exact 5.95 kH/s sample recorded offline at 05:55:45 UTC. Left moved to an earlier online observation. During a subsequent unavailable-roster preview the archive showed `Current status unknown` and both earlier observations remained accessible. Verification used the replay and local in-memory history.

[Overview after omission](../screenshots/m05/overview-worker-omitted.png) · [Archived worker's recorded sample](../screenshots/m05/archived-worker-chart.png)

## Build and regression checks

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo build --locked --offline` | Passed. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo test --locked --offline` and `cargo +1.85.0 test --locked --offline` | 28 tests passed on Rust 1.88.0 and 1.85.0. |
| `python3 tests/pty_shell.py` | Eight tests passed in Braille, auto with an unanswered graphics probe, and ASCII. |

M05 acceptance is complete. M06 visual refinement awaits separate instruction. Live collection and persistence remain pending explicit UI approval.
