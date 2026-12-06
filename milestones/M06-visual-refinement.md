# M06 — Visual refinement

| Item | Value |
| --- | --- |
| Completion date | 2026-12-06 |
| Status | Complete |
| Local branch | `codex/m06-visual-refinement` |
| Starting commit | `5550e8294e9193c74994d505e41d44ba89eb9175` |
| Implementation commit | `602a0fc58c0cebfdf14479239bf364c8e0a385b8` |

## Reference and capture review

Image 1 informed the chart and fact-panel proportions, aligned counters, and striped fleet rows. Image 2 informed the wallet ledger and full-width payout track. Image 3 informed the large orange current rate and visible selected row. Image 4 informed the selected range treatment, time grid, and literal worker-state marks. The M04 and M05 Kitty captures exposed the unused KPI space, flat inspector values, and the stale footer consuming one of two rows at 64 × 20. [Design references](../UI-DESIGN.md#supplied-design-references)

Overview now uses a shorter KPI shelf and allocates roster height to the reported row count at wide sizes. The enlarged current rate uses the proposed Kitty text-sizing mechanism after a capability check. The wide ledger shows the Collective and Solo breakdown of unconfirmed XMR from the existing snapshot. Short rails keep the full wallet ledger and expose the share counters in the wallet overlay. Workers groups rates and observed events as aligned value rows. History shares the plot and status refinements. [Kitty text sizing protocol](https://sw.kovidgoyal.net/kitty/text-sizing-protocol/)

[Overview](../screenshots/m06/overview-wide.png) · [Wide chart focus](../screenshots/m06/chart-focus-wide.png) · [Compact chart](../screenshots/m06/chart-compact.png) · [Worker History](../screenshots/m06/history-worker-wide.png)

## Focus, empty and stale states

Kitty 0.51.1 on Sway 1.12 verified roster and plot focus, selected rows and points, and both navigation directions. At 64 × 20 the stale layout showed both retained rows, the literal `STALE · 30s ago` qualifier, and offline and online marks. The successful empty response displayed a zero count. The unavailable response displayed an unknown count. A grayscale inspection of the cell capture confirmed focus and states were recognisable from the outline, labels, and marks.

[Stale](../screenshots/m06/minimum-stale.png) · [Cell stale](../screenshots/m06/cell-minimum-stale.png) · [Empty](../screenshots/m06/minimum-empty.png) · [Unavailable](../screenshots/m06/minimum-unavailable.png)

## Dense roster and resize recovery

The 27-row replay displayed a visible range, retained the selected row while scrolling, and showed the complete name and reported values in the inspector. The 64 × 20 viewport retained two roster rows even when the scroll position was present. At 128 × 34 the dense layout preserved both daily wallet rows. The independent review identified this clipping case and a rapid resize headline invalidation race. The final code reserves the wallet rows before splitting the rail and clears the old footprint when adopting new dimensions.

The walkthrough shrank through wide, compact and stacked sizes to 60 × 17, then restored 64 × 20 with chart focus and the selected 7d range. Both native and forced cell walkthroughs restored the parent terminal mode and alternate screen. The native trace matched 13 image placements with 13 deletions. The cell trace contained no image or scaled-text commands.

[Dense wide](../screenshots/m06/workers-dense-wide.png) · [Dense short wide](../screenshots/m06/dense-short-wide.png) · [Dense at minimum](../screenshots/m06/minimum-dense.png) · [Below minimum](../screenshots/m06/below-minimum.png) · [Recovered at minimum](../screenshots/m06/minimum-recovered.png)

## Validation and handoff

- Formatting, offline build, and strict Clippy passed.
- 32 Rust tests passed on Rust 1.88.0 and the 1.85.0 minimum. The eight PTY checks passed in forced cell, forced ASCII, and auto with an unanswered probe. The harness drains terminal output while waiting for exit so a full PTY buffer cannot block the final frame or cleanup.
- M06 is complete. The next authorised milestone is M07, performance and stability. [Current handoff](../HANDOFF.md) · [Performance plan](../PERFORMANCE.md)
