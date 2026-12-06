# M01 production-readiness design review

- **Date:** 2026-12-06
- **Branch and base:** `main` at `175d8a3`
- **Design changes:** `b5eee69765847168ac4c68089de4ffb027a06fbb`
- **Status:** Review and mockup updates complete. The application remains at the M00 scaffold.
- **Related documents:** [Visual design](../UI-DESIGN.md), [architecture](../ARCHITECTURE.md), [prior revision](M01-design-revision.md), and [handoff](../HANDOFF.md)

## Independent design review

A read-only subagent reviewed the four revised screens, the four supplied references, and the architecture and data contracts. It found the distinction between live roster membership and recorded worker history intact. The review identified four gaps in the presentation and its acceptance evidence.

| Finding | Applied to the design |
| --- | --- |
| Active pane and keys were hard to infer. | The active pane has a cyan outline and a literal **Focus** marker. Wide Overview demonstrates table focus, while 80 × 24 demonstrates chart focus with an exact sample readout. The two footers give different Tab, arrow, and Enter actions. |
| The 64 × 20 floor and below-minimum state were specified without a specimen. | Added a 64 × 20 Overview and a 60 × 17 resize prompt with the destination view and quit key. Documented the state to restore on resize. |
| Fresh snapshots covered up empty and degraded cases. | Added a stale Overview with retained rows and an age, a comparison of complete-empty and unavailable rosters, and an empty Worker History specimen. Added state-by-state acceptance requirements. |
| The three-row Workers specimen did not exercise realistic density. | Used a 27-worker fixture, a visible 1–21 row range, an elided long name, and an offline worker inspector. |

## Chart units

Every visible Y-axis tick uses the rate unit, including `16 kH/s` and `0 kH/s`. The chart contract reserves space from the longest formatted tick. Short viewports reduce tick count while keeping each remaining label intact. The cell and Kitty renderer share tick positions and formatted text.

## Validation and remaining runtime checks

- Rendered and inspected eight static fixtures in Kitty 0.51.1 under isolated Sway 1.12, including 144 × 40, 132 × 36, 104 × 27, 80 × 24, 64 × 20, and 60 × 17. Checked viewport dimensions, tick strings, contextual key hints, and expected roster and empty-state content. See the [mockups](../UI-DESIGN.md#kitty-mockups).
- `git diff --exit-code 175d8a3 -- Cargo.toml Cargo.lock src/main.rs references HASHVAULT-API.md` passed. Formatting, offline build, strict Clippy, test harness, and startup smoke test passed on the unchanged executable. Cargo reported zero test cases.
- M02 should verify keyboard focus, single-size headline fallback, terminal restoration, and resizing below the minimum and back. M03/M05 should verify actual scroll bounds, selected identity, and stale/empty transitions. M04 should compare ticks and sampled values in both renderers and exercise image cleanup under resize, overlays, and errors. M06 should capture these scenarios from the implemented application. [Implementation plan](../IMPLEMENTATION-PLAN.md)
