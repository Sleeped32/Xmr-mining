# HashVaultTUI implementation plan

The [high-level plan](PLAN.md) defines the UI-first approach. The [foundation brief](HASHVAULT-TUI-FOUNDATION-PROMPT.md) defines M00. The [handoff](HANDOFF.md) is the current entry point for Codex and OpenCode.

## M00 — Workspace foundation

**Status:** Complete. **Next milestone:** M01, awaiting instruction. See the [M00 report](milestones/M00-workspace-foundation.md).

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
| M01 — UI architecture and visual design | Next, awaiting instruction. Depends on M00. | Define an original dashboard for Kitty and a practical UI structure. | Study all four screenshot references, map proposed metrics to their data sources, explore layouts, and document navigation, lower-size behaviour, and rendering strategy. | The design makes layout, interaction, data, and terminal constraints concrete enough for M02. |
| M02 — Application shell and design system | Planned. Depends on M01. | Establish terminal lifecycle and a consistent visual foundation. | Select compatible Ratatui and Crossterm versions, establish the terminal session and event loop, and implement the shell and shared styling. | The shell runs on the target terminal and restores terminal state on normal exit and supported error paths. |
| M03 — Dashboard components and demo data | Planned. Depends on M02. | Build the dashboard with deterministic, realistic simulation. | Introduce UI-facing models and demo inputs, render the designed summary and detail components, and cover zero, missing, offline, and active data. | The dashboard renders representative states and distinguishes those states accurately. |
| M04 — Charts and advanced terminal graphics | Planned. Depends on M01 and M03. | Add readable charts that fit the visual design and resource budget. | Implement the agreed chart types, evaluate the Kitty graphics path and fallback, and check resize and range changes. | Charts remain legible, identify their data source, and render correctly under the selected capabilities. |
| M05 — Navigation and interactions | Planned. Depends on M02–M04. | Make the simulated dashboard operable with the keyboard. | Implement the chosen key bindings, focus and selection, and design-specified views and interactions. | The planned keyboard workflows can be completed and recover from empty or changing data. |
| M06 — Visual refinement | Planned. Depends on M05. | Bring the implemented UI into line with the agreed design. | Review real terminal captures and refine typography, spacing, density, and responsive states. | Representative screenshots cover the agreed sizes and visual states, and material review findings are resolved. |
| M07 — Performance and stability | Planned. Depends on M05 and M06. | Check responsiveness, resource use, and terminal cleanup in a representative run. | Measure idle and active use, exercise resize and exit paths, and address verified regressions. | Reproducible measurements and stability findings are recorded in [PERFORMANCE.md](PERFORMANCE.md). |
| M08 — Final UI review and approval | Planned. Depends on M06 and M07. | Present the interactive UI for the user's decision. | Run the walkthrough and the final visual, behaviour, and performance checks. Record evidence and request explicit UI approval. | Review evidence is available and the user's approval decision is recorded before any backend work begins. |

Add each milestone's report link when that milestone has been carried out. Refine later tasks following M01. The production API client, networking, SQLite, and persistent mining data require explicit UI approval first.
