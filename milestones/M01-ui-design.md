# M01 — UI architecture and visual design

## Metadata

- **Completion date:** 2026-12-06
- **Agent:** Codex
- **Model:** GPT-6 family, exact model variant unavailable
- **Status:** Complete
- **Git branch:** `main`
- **Starting commit:** `e63107b` (Record M00 validation and handoff)
- **Design commit:** `15ed37561141f0e02903a306530f1354d1fb2904`
- **Related documents:** [Milestone plan](../IMPLEMENTATION-PLAN.md), [visual design](../UI-DESIGN.md), [architecture](../ARCHITECTURE.md), and [current handoff](../HANDOFF.md)

## Objective

Define an original dashboard and supporting UI architecture for Kitty, using all four visual references and the wallet API evidence. Provide enough layout, state, navigation, and rendering detail for the M02 shell and later demo milestones.

## Starting state

M00 left a clean local `main`, a dependency-free Rust executable, four screenshot references, and a practical API reference. The existing code had no interactive terminal workload. The API capture included worker and wallet examples and one daily history point.

## Work completed

- Evaluated all four references and chose a chart-led Overview, a dedicated Workers view with a selected-row inspector, and a full-width History view.
- Specified profiles by cell budget, including the 64 × 20 floor, navigation and focus behaviour, accessible state cues, freshness, missing-value handling, and a metric-to-source mapping.
- Defined app and terminal ownership, the input-to-frame flow, UI-facing demo data, the cell chart baseline, and the conditions for evaluating optional Kitty graphics.
- Rendered four static design fixtures in Kitty at three viewport sizes. Refined the chart unit label after visual inspection, added explicit active-tab brackets, and expanded the Workers specimen to show unknown status, a true zero, and a retained offline rate.

## Files changed

| Files | Responsibility |
| --- | --- |
| [UI-DESIGN.md](../UI-DESIGN.md) | Reference synthesis, layout and theme, input, data mapping, and plot behaviour. |
| [ARCHITECTURE.md](../ARCHITECTURE.md), [PERFORMANCE.md](../PERFORMANCE.md) | Shell module boundaries, demo data and render contracts, and performance comparison plan. |
| [Overview wide](../screenshots/m01/overview-wide.png), [Overview stacked](../screenshots/m01/overview-stacked.png) | Chart, wallet, and fleet layout at 136 × 36 and 80 × 24. |
| [Workers wide](../screenshots/m01/workers-wide.png), [History compact](../screenshots/m01/history-compact.png) | Larger fleet and open inspector at 136 × 36, and a missing interval with a selected chart point at 104 × 28. |
| [IMPLEMENTATION-PLAN.md](../IMPLEMENTATION-PLAN.md), [HANDOFF.md](../HANDOFF.md), this report | Recorded milestone completion and the M02 starting point. |

## Technical decisions

- Use three brief routes and reserve primary screen space for evidence already available from the wallet API. Pool-wide, hardware, fiat, and earnings-estimate panels in the references need other evidence or instrumentation.
- Keep the mode wallet stats distinct from aggregate wallet revenue. Preserve actual zeros, unknown statuses, and stale data in the model. Treat a worker's offline flag and last reported rate independently.
- Use terminal cell geometry as the layout contract. Use the cell chart as the baseline and compare an optional Kitty graphics layer in M04. Both paths will use the same plot data, timing, and readouts.
- Use UTC for history labels and a shared display clock for event ages. Keep the production provider boundary independent of terminal input and rendering.

## Problems encountered

The initial grid probe showed that Kitty at the selected font size uses eight-pixel-wide cells, so the isolated compositor output was sized from measured terminal cells. The first plot review also exposed a label position where its unit could compete with the first tick. The final mockups move the unit into the plot caption. At stacked size the ledger moves into a summary line, with the full ledger reachable from the wallet shortcut in the design.

## Deviations from the plan

The M01 scope was delivered through Markdown contracts and static Kitty fixtures. Terminal lifecycle, key dispatch, screen state, and the chart renderer are implementation work for M02–M05. The four reference PNGs and the API reference remain the inputs reviewed from M00.

## Validation and testing

| Command or check | Result |
| --- | --- |
| `kitty --version` and `sway --version` | Kitty 0.51.1 and Sway 1.12. |
| Temporary cell fixture, `swaymsg output HEADLESS-1 mode <width>x<height>`, and `grim -o HEADLESS-1 <view>.png` | Captured with Kitty and IBM Plex Mono on an isolated headless Sway output. Verified the TTY dimensions before each capture. Reviewed the final four PNGs at 1088 × 648, 640 × 432, 1088 × 648, and 832 × 504 pixels respectively. |
| Fixture arithmetic and palette check | Verified the payout example rounds to 43.7%, the larger worker fixture contains 10 online, 2 offline and 1 unknown, the chart includes a missing interval, and the checked text colours all have at least a 5.59:1 contrast ratio across the four design surfaces. |
| `git diff --exit-code e63107b -- Cargo.toml Cargo.lock src/main.rs references HASHVAULT-API.md` | Passed. Application source, lockfile, references and API evidence are identical to M00. |
| `cargo fmt --all -- --check`, `cargo build --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed for the existing foundation. |
| `cargo test --locked --offline` and `cargo run --locked --offline` | Test command passed with zero test cases. Smoke output was `HashVaultTUI workspace ready`. |
| Local Markdown link and image checks, `git diff --cached --check` | Passed. |

## Known issues and limitations

The Kitty captures validate rendered design fixtures. The 64 × 20 floor is specified in the design and needs an implemented shell resize check. Interactive routing and terminal restoration belong to M02 verification, and Kitty graphics placement and performance belong to M04 and M07. The simulated chart shapes do not establish provider cadence or real weekly/monthly payloads.

## Acceptance criteria

| Criterion | Result and evidence |
| --- | --- |
| Review all four screenshots and pick an original Kitty layout | Met. The [visual design](../UI-DESIGN.md) records each contribution, alternatives, and the selected arrangement. |
| Ground displayed values and states in the API reference | Met. The design maps each metric to the supplied evidence, derivation, or simulation and documents scope and source limits. |
| Specify layout, interaction and lower-size behaviour | Met. The design contains screen, key, focus, and resize contracts plus Kitty mockups covering three profiles. |
| Settle the architecture and rendering direction | Met. The [architecture](../ARCHITECTURE.md) specifies the shell/data boundary, the baseline cell chart, and conditions for evaluating Kitty graphics. |
| Leave a permanent report and stop at the handoff | Met. The [handoff](../HANDOFF.md) and [roadmap](../IMPLEMENTATION-PLAN.md) identify M02 as the next separately authorised milestone. |

## Handoff

Start from [HANDOFF.md](../HANDOFF.md). When M02 is authorised, implement the terminal lifecycle, theme, routes, and resize behaviour. Use the mockups to align the shell. M03 will add the demo panels and M04 will add the wallet history plot.
