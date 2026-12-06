# M01 design revision

## Metadata

- **Completion date:** 2026-12-06
- **Agent:** Codex
- **Status:** Complete, pending visual review with the user
- **Git branch:** `main`
- **Starting commit:** `a409210`
- **Design revision commit:** `2e3f8ed7be3e3b8a848a9434a5295c4b6c8a62b6`
- **Related documents:** [Original M01 report](M01-ui-design.md), [current visual design](../UI-DESIGN.md), [architecture](../ARCHITECTURE.md), and [handoff](../HANDOFF.md)

## Objective and starting point

The user found the first Kitty renders too bare and asked for presentation quality beyond the supplied references. They also clarified that Overview should show exactly the current reported workers, including a returned offline worker, and that local history should retain observations after HashVault stops reporting a worker. The application was still the M00 scaffold.

## Changes and decisions

- Rebuilt Overview around sized KPI readouts, a filled hashrate plot with aligned time and value axes, a wallet and counters rail, and a denser framed worker table. Reworked the Workers inspector and added a distinct Worker History workspace. The 80 × 24 profile keeps the current roster and hashrate chart above the footer.
- Used an isolated Kitty renderer to test sized text and bounded plot raster placement in the mockups. Reserved an ordinary cell fallback and left runtime integration with M02/M04. The production source, dependencies, and supplied references remain the original checked-in versions.
- Recorded the roughly ten-minute observation in [HASHVAULT-API.md](../HASHVAULT-API.md). Current roster membership changes on a complete successful response. Offline state belongs to returned rows. Failed or incomplete responses qualify retained rows as stale, while an empty complete response clears the roster.
- Designed local Worker History as a separate query over all recorded workers for the wallet and mode. The current-roster snapshot cannot delete earlier observations. Added the `h` shortcut from a current row and a `v` history-scope control. The chart shows stored coverage with visible gaps and an exact sample readout.

## Review evidence

| Check | Result |
| --- | --- |
| Kitty 0.51.1 and isolated Sway 1.12 capture | Captured and inspected [wide Overview](../screenshots/m01-revised/overview-wide.png), [stacked Overview](../screenshots/m01-revised/overview-stacked.png), [Workers](../screenshots/m01-revised/workers-wide.png), and [Worker History](../screenshots/m01-revised/history-workers.png) at 144 × 40, 80 × 24, 144 × 40, and 132 × 36 cells. |
| Fixture data review | Overview and Workers show `rig-spare` offline with 0.48 kH/s as the latest reported rate. `rig-archive` is absent from both current rosters and present in Worker History. Its chart has an observed gap and a blank interval after the last sample. Checked roster counts, time bounds, payout arithmetic, PNG dimensions, and relative links. |
| Foundation checks | `cargo fmt --all -- --check`, `cargo build --locked --offline`, `cargo clippy --locked --offline --all-targets -- -D warnings`, `cargo test --locked --offline`, and `cargo run --locked --offline` passed. Cargo reported zero tests, and the binary printed `HashVaultTUI workspace ready`. |
| Scope check | `git diff --exit-code a409210 -- Cargo.toml Cargo.lock src/main.rs references screenshots/m01` and the staged whitespace check passed. |

The captures are static demo fixtures rendered by Kitty. They establish the revised visual target. The 64 × 20 floor, terminal control integration, and local-history collection require their later implementation and validation. The production capture period and provider identity rules remain backend decisions.

## Handoff

The [current design](../UI-DESIGN.md) supersedes the first design for implementation purposes. The [roadmap](../IMPLEMENTATION-PLAN.md) now names the roster transition and local-history cases explicitly. M02 awaits a separate instruction.
