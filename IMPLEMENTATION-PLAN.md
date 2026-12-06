# HashVaultTUI implementation plan

The [high-level plan](PLAN.md) defines the UI-first approach. The [foundation brief](HASHVAULT-TUI-FOUNDATION-PROMPT.md) defines M00. The [handoff](HANDOFF.md) is the current entry point for Codex and OpenCode.

## M00 — Workspace foundation

**Status:** Complete. **Followed by:** M01. See the [M00 report](milestones/M00-workspace-foundation.md).

**Objective:** Leave a runnable Cargo package and a documented starting point for UI design. This milestone depends on the supplied foundation brief, API notes, and design references.

- [x] Initialise a local Git repository and commit the Rust edition 2024 package, its lockfile, and a compact `.gitignore`. `cargo run --locked --offline` must print `HashVaultTUI workspace ready` and exit successfully without requiring a terminal session or wallet.
- [x] Copy the four attachments into `references/` in the supplied order and verify each copy against its source. Record names, availability, and roles in [UI-DESIGN.md](UI-DESIGN.md).
- [x] Write the root project documents. The API reference must use the supplied samples, document exact field names and units, and distinguish observed, documented, inferred, and unknown details. Use `{address}` and anonymised worker names.
- [x] Run `cargo fmt --all -- --check`, `cargo build --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings`, `cargo test --locked --offline`, and the locked offline run. Check document links and the files staged for commit.
- [x] Commit the foundation and record the implementation commit, validation evidence, and acceptance results in the M00 report. Update this plan and the handoff in a second commit.

M00 is accepted when the workspace builds and runs, the root documents and four references are usable, the API notes state data provenance, and the permanent report and handoff point at the verified foundation commit.

## UI milestones

| ID and title | Status and dependencies | Objective and scope | Implementation tasks | Acceptance criteria |
| --- | --- | --- | --- | --- |
| M01 — UI architecture and visual design | Complete. Depends on M00. [Original report](milestones/M01-ui-design.md), [design revision](milestones/M01-design-revision.md), [production-readiness review](milestones/M01-production-review.md) | Define an original dashboard for Kitty and a practical UI structure. | Evaluate all four references, ground metrics in the API, specify three views, and review terminal mockups at representative sizes. | The design makes layout, interaction, data, and terminal constraints concrete enough for M02. |
| M02 — Application shell and design system | Complete. Depends on M01. [Report](milestones/M02-application-shell.md) | Establish terminal lifecycle and a consistent visual foundation. | Select compatible Ratatui and Crossterm versions. Implement the terminal session, event loop, three shell routes, theme, headline geometry, and profile breakpoints from [UI-DESIGN.md](UI-DESIGN.md). | Verify keyboard routing, visible focus, narrow footer hints, resize restoration at profile boundaries and below minimum, and terminal restoration on normal exit and supported failure paths. |
| M03 — Dashboard components and demo data | Complete. Depends on M02. [Report](milestones/M03-dashboard-demo.md) | Build the dashboard with a one-time API capture and deterministic replay. | Introduce UI-facing models and demo inputs, render the summary and detail components, and simulate current-roster and archive transitions. | When a worker changes from online to offline, stays returned, and is subsequently omitted, the current list follows each complete response and local history retains the earlier observations. Verify stale, unavailable and empty complete roster states, plus scrolling and long worker names. |
| M04 — Charts and advanced terminal graphics | Complete. Depends on M01 and M03. [Report](milestones/M04-charts.md) | Render wallet hashrate history and local per-worker history. | Build a cell fallback and the filled Kitty plot with proportional time, rate units on every Y-axis tick, gaps, ranges, and an exact point readout. Validate Kitty placement using the same chart model. | The cell path runs independently. Any Kitty path preserves exact values, handles resize and overlays, and clears placements on fallback and exit. |
| M05 — Navigation and interactions | Complete. Depends on M02–M04. [Report](milestones/M05-navigation.md) | Make the simulated dashboard operable with the keyboard. | Implement key bindings, focus, selection, and the archive picker/filter including the current-worker shortcut into local history. | The planned keyboard workflows can be completed and recover from empty or changing data. |
| M06 — Visual refinement | Complete. Depends on M05. [Report](milestones/M06-visual-refinement.md) | Bring the implemented UI into line with the agreed design. | Review real terminal captures and refine typography, spacing, density, and responsive states. | Implemented screenshots cover focus, freshness, empty states, 64 × 20 and below-minimum recovery, and the representative dense fleet. |
| M07 — Performance and stability | Complete. Depends on M05 and M06. [Report](milestones/M07-performance.md) | Check responsiveness, resource use, and terminal cleanup in a representative run. | Measure idle and active use, exercise resize and exit paths, and address verified regressions. | Reproducible measurements and stability findings are recorded in [PERFORMANCE.md](PERFORMANCE.md). |
| M08 — Final UI review and approval | Walkthrough and verification complete. UI approval pending. Depends on M06 and M07. [Final screenshots and results](milestones/M08-final-ui-review.md) | Present the interactive UI for the user's decision. | Run the walkthrough and the final visual, behaviour, and performance checks. Record evidence and request explicit UI approval. | Review evidence is available and the user's approval decision is recorded before any backend work begins. |

Add each milestone's report link when that milestone has been carried out. Refine task-level details at the start of the relevant milestone. The production API client, networking, SQLite, and persistent mining data require explicit UI approval first.
