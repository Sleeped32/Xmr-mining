# HashVaultTUI — Project Foundation and Workspace Setup

**Agent:** Codex  
**Reasoning:** Extra High · Implementation mode

Provide this prompt to Codex alongside `api.md` and the three supplied design inspiration images.

- `image.png`
- `image(1).png`
- `image(2).png`

If a prepared `HASHVAULT-API.md` is already available, retain and inspect it as described in section 5.

## 1. Project overview

Act as the lead software architect and senior Rust engineer responsible for establishing the foundation of HashVaultTUI, a high-quality terminal-based Monero mining dashboard.

The application will run locally on my Arch Linux laptop.

Target environment:

- Operating system: Arch Linux
- Wayland compositor: Sway
- Terminal emulator: Kitty
- Shell: Zsh

The objective is to eventually create an exceptionally polished mining dashboard that takes advantage of modern terminal rendering capabilities while maintaining low CPU and memory consumption.

Use all three supplied images as equally valid sources of visual inspiration for the dashboard. During M00, preserve them in `references/` and record their purpose in `UI-DESIGN.md`. During M01, evaluate the strengths of each image, combine useful ideas and explore original layouts suited to the target terminal. The agent has discretion over layout, typography, colour, charts and interactions. Success is based on the resulting design and project requirements, with no requirement to match any screenshot.

Use `api.md` and the resulting `HASHVAULT-API.md` to establish API fields, units and data availability. Treat the metrics, values and labels pictured in the images as illustrative design content only.

This project will be developed collaboratively by two coding agents:

- **Codex:** Architecture, technical decisions, UI design, complex engineering, visual reviews and milestone reviews.
- **OpenCode:** Implementation, feature development, testing, debugging and iterative improvements.

Both agents will work sequentially within the same Git repository and use shared project documentation to maintain continuity between sessions.

Your current task covers **M00 — Workspace foundation** only. Establish the project foundation and development workspace, then stop at the milestone handoff. Do not attempt to build the complete application or begin M01.

## 2. Development philosophy

We are following a UI-first development approach.

The initial development phase will focus entirely on creating an exceptional, interactive and visually polished TUI using realistic simulated mining data.

The dashboard should look and behave like a complete mining monitoring application before any production backend is implemented.

Backend development will only begin after I explicitly approve the UI.

This approach should allow us to experiment with dashboard layouts, charts, interactions, navigation and visual design without repeatedly modifying production backend infrastructure.

The architecture should support eventual integration with the real HashVault API without requiring substantial changes to the UI.

However, do not overengineer the initial implementation to accommodate hypothetical future requirements.

Prioritise:

- Visual quality.
- User experience.
- Maintainability.
- Resource efficiency.
- Clear separation of responsibilities.
- Practical engineering decisions.
- Iterative development.
- Reliable collaboration between agents.

## 3. Technology stack

The intended technology stack consists of:

### Application foundation

- Rust
- Ratatui
- Crossterm

### Advanced terminal graphics

- Kitty Graphics Protocol
- ratatui-image
- Plotters

### Diagnostics

- Tracing

### Future backend

- Tokio
- Reqwest
- Serde
- Rusqlite

Treat this stack as the intended direction rather than a requirement to install every dependency immediately.

Only introduce dependencies that provide meaningful value during the current development stage.

Verify compatibility between selected dependency versions.

Avoid unnecessary dependencies, overlapping libraries and premature backend infrastructure.

Do not install backend-specific dependencies solely because they may be needed later.

The detailed graphics and chart rendering strategy will be established during the dedicated UI design stage.

## 4. Workspace structure

Establish the following project structure:

```text
HashVaultTUI/
├── AGENTS.md
├── README.md
├── PLAN.md
├── ARCHITECTURE.md
├── UI-DESIGN.md
├── IMPLEMENTATION-PLAN.md
├── HANDOFF.md
├── PERFORMANCE.md
├── HASHVAULT-API.md
├── Cargo.toml
├── Cargo.lock
├── .gitignore
│
├── milestones/
│   └── M00-workspace-foundation.md
│
├── references/
│   ├── image.png
│   ├── image(1).png
│   └── image(2).png
│
├── screenshots/
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── terminal.rs
│   ├── event.rs
│   │
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── dashboard.rs
│   │   ├── layout.rs
│   │   ├── theme.rs
│   │   ├── components/
│   │   ├── charts/
│   │   └── screens/
│   │
│   └── data/
│       ├── mod.rs
│       ├── models.rs
│       └── demo.rs
│
└── tests/
```

Use this structure as an architectural starting point.

Make justified adjustments if a different structure would improve maintainability or better suit Rust conventions.

Do not create meaningless source files, unnecessary abstractions or empty modules simply to match the directory tree. The structure represents the intended organisation as the application develops.

Create directories and modules when they become useful.

Copy all three supplied design inspiration images into `references/`, retaining the filenames `image.png`, `image(1).png` and `image(2).png`.

If any image is unavailable, record its filename and availability in `UI-DESIGN.md` and the M00 milestone report. Preserve the supplied images for future design and implementation sessions.

Inspect the existing workspace before creating or modifying files. Do not unnecessarily overwrite existing user-provided material.

## 5. HashVault API reference

The future application will obtain mining statistics from the HashVault Monero API.

Official API documentation:

https://hashvault.pro/monero/api

API base URL:

https://api.hashvault.pro/v3/monero

I have prepared API documentation containing real requests, real API responses and annotations explaining relevant fields.

Use the supplied `api.md` as the primary source of information about the API. If I have already provided a prepared `HASHVAULT-API.md`, retain and inspect that document instead.

Create or maintain a root-level file named `HASHVAULT-API.md` that acts as a concise, practical reference for both agents.

Do not conduct an extensive independent API investigation.

Do not create an unnecessary API research milestone, automated API probing tools, separate response fixture collections or elaborate verification infrastructure.

The supplied API documentation is sufficient to establish the initial data requirements.

### API reference requirements

The document should explain:

- The wallet statistics endpoint.
- Available request parameters and documented request combinations.
- Collective mining statistics.
- Solo mining statistics.
- Worker statistics.
- Revenue and balance information.
- Historical hashrate chart data.
- Daily, weekly and monthly chart requests.
- Relevant field names and JSON structures.
- Data types, units and monetary conversions.
- Important distinctions between counters, rates and averages.
- Which data is provided directly and which requires application-side calculation or tracking.

Preserve the exact API field names from the supplied responses.

The supplied API documentation includes response sections such as:

- `collective`
- `solo`
- `revenue`
- `banned`
- `collectiveWorkers`
- `soloWorkers`
- `chart`

Important wallet and worker fields include:

- `hashRate`
- `avg1hashRate`
- `avg3hashRate`
- `avg6hashRate`
- `avg24hashRate`
- `shareRate`
- `lastShare`
- `roundHashes`
- `totalHashes`
- `validShares`
- `invalidShares`
- `staleShares`
- `foundBlocks`
- `currentEffort`
- `lastHeartBeat`
- `activeMiners`
- `offline`

Note that wallet and worker objects do not necessarily contain identical fields.

The chart entries supplied use:

- `ts`
- `ch`
- `sh`

Retain the nested revenue structure, including unconfirmed balances and auxiliary revenue fields.

Do not invent meanings for undocumented fields. Clearly identify uncertain semantics rather than treating assumptions as established facts.

For example, do not assume that auxiliary revenue fields use the same monetary conversion as XMR without supporting information.

Use the actual responses to understand realistic numerical ranges and relationships between values.

Include representative response examples where useful, without unnecessarily repeating large JSON structures.

Replace personal wallet addresses in committed documentation with an `{address}` placeholder. Anonymise worker names where appropriate.

Do not hardcode my wallet address into the application.

### Data availability

Both agents must understand the distinction between:

1. **Direct API data:** Values provided directly by HashVault.
2. **Derived data:** Values calculated from available API fields.
3. **Locally tracked data:** Values requiring application-side state or historical sampling.
4. **External data:** Values requiring a separate source outside HashVault.
5. **Unverified data:** Values whose availability or meaning has not been established.

The dashboard is not restricted exclusively to fields returned directly by the API.

Useful derived metrics and locally tracked statistics are encouraged where they can realistically be implemented.

For example:

- Session duration can be tracked locally.
- Session peak hashrate can be calculated from locally collected samples.
- Session share counts may be calculated using suitable counter baselines and differences, provided the counter behaviour supports this.
- Live session charts can use samples collected since the application or tracking session started.
- Hardware temperatures and power consumption would require a separate data source.

Do not confuse `shareRate` with cumulative share counts.

Do not assume that wallet counters represent the current application session.

Do not assume an offline worker must immediately have zero hashrate; the supplied responses demonstrate that offline workers can retain nonzero reported hashrates.

Do not assume visible worker counters necessarily sum to the complete wallet counters.

Keep API-provided historical charts distinct from locally tracked session charts.

### API scope during UI development

The API reference exists to inform design and implementation decisions.

The running application must not perform live HashVault API requests during the UI-only development phase.

No production API client, networking service, database or persistent mining-data collection should be implemented.

## 6. Project documentation

Create meaningful, project-specific documentation. Avoid generic templates filled with boilerplate or unnecessarily extensive process requirements.

Each document should have a clear responsibility.

### AGENTS.md

This is the shared instruction file for Codex and OpenCode.

Define:

- Project objectives.
- Current development phase.
- Engineering expectations.
- Architectural boundaries.
- UI-only development restrictions.
- Documentation responsibilities.
- Git workflow.
- Milestone completion requirements.
- Validation expectations.
- Handoff procedures.

Keep this document concise enough to be useful in every agent session.

Reference other documents rather than duplicating their contents.

### README.md

Provide:

- Project overview.
- Intended functionality.
- Target environment.
- Technology stack.
- Current development status.
- Prerequisites.
- Build and run instructions.
- Relevant documentation links.

Do not advertise unimplemented functionality as complete.

### PLAN.md

Describe:

- Overall project vision.
- Objectives.
- User requirements.
- Development philosophy.
- High-level development phases.
- Scope boundaries.
- Definition of success.

Maintain a clear distinction between the current UI development phase and future backend development.

This is the high-level project plan, not the detailed implementation task list.

### ARCHITECTURE.md

Document:

- Application architecture.
- Component responsibilities.
- Module organisation.
- Application state.
- Rendering architecture.
- Event handling.
- Terminal lifecycle management.
- UI-facing data models.
- Demo-data separation.
- Future backend integration boundaries.
- Significant architectural decisions and their rationale.

Keep the architecture appropriate for the current development stage.

Record future architectural considerations without implementing them prematurely.

### UI-DESIGN.md

Establish:

- Initial visual objectives.
- Locations and availability of all three design inspiration images in `references/`.
- How M01 will consider all three images as inspiration for an original design. Use `HASHVAULT-API.md` to determine whether displayed metrics are supported.
- Target terminal environment.
- Intended quality level.
- General design principles.
- Resource-efficiency considerations.
- Relevant API data availability.

Detailed dashboard layouts, component styling, navigation, chart rendering and interaction design will be established during the dedicated UI design milestone.

Do not prematurely decide the complete visual design during workspace setup.

### IMPLEMENTATION-PLAN.md

Maintain the actionable development roadmap.

For each milestone, include:

- Unique milestone ID.
- Title.
- Objective.
- Scope.
- Dependencies.
- Implementation tasks.
- Acceptance criteria.
- Current status.
- Relevant milestone report, once available.

The initial roadmap should contain:

- M00 — Workspace foundation.
- M01 — UI architecture and visual design.
- M02 — Application shell and design system.
- M03 — Dashboard components and demo data.
- M04 — Charts and advanced terminal graphics.
- M05 — Navigation and interactions.
- M06 — Visual refinement.
- M07 — Performance and stability.
- M08 — Final UI review and approval.

These milestones are an initial roadmap. They may be reorganised during the dedicated UI design stage if justified.

Do not create an unnecessarily detailed implementation plan before the UI design has been established.

Backend development must remain explicitly deferred until I approve the UI.

### HANDOFF.md

Maintain a concise, current-state summary for the next agent.

Include:

- Current development phase.
- Most recently completed milestone.
- Active milestone, if applicable.
- Relevant Git branch and commit.
- Current implementation state.
- Outstanding issues and blockers.
- Important recent decisions.
- Recommended next action.
- Relevant documentation and milestone report references.

This document should answer the question: what does the next agent need to know to continue working effectively?

Do not allow it to become an ever-growing chronological development log.

Historical development details belong in milestone reports.

### PERFORMANCE.md

Document:

- Resource-efficiency objectives.
- Relevant target environment.
- Rendering considerations.
- CPU and memory usage concerns.
- Future benchmarking methodology.
- Known performance risks.
- Actual benchmark results when they become available.

Avoid invented measurements and unjustified performance targets.

Distinguish desired performance characteristics from measured results.

### HASHVAULT-API.md

Maintain the practical API reference described previously.

Avoid duplicating its contents across other project documentation.

## 7. Permanent milestone records

Create a `milestones/` directory containing permanent development reports.

Every agent must create an individual Markdown report when completing a milestone.

This requirement applies to both Codex and OpenCode.

The purpose of these reports is to establish a traceable development history that makes it easier to:

- Understand what an agent implemented.
- Identify when a bug or regression was introduced.
- Understand why a technical decision was made.
- Review deviations from the original plan.
- Investigate mistakes.
- Reproduce validation results.
- Continue development in a new agent session.
- Avoid repeatedly rediscovering previous decisions.
- Determine which Git commits correspond to specific development work.

Use the following naming convention:

```text
milestones/M00-workspace-foundation.md
milestones/M01-ui-design.md
milestones/M02-application-shell.md
milestones/M03-dashboard-and-demo-data.md
```

Use the actual milestone ID and a descriptive filename.

Do not create speculative reports for milestones that have not been performed.

### Required milestone report structure

Every milestone report must contain the following sections.

#### Metadata

- Milestone ID and title.
- Date completed or stopped.
- Agent responsible.
- Model used, if known.
- Completion status.
- Git branch.
- Starting commit.
- Relevant implementation commit or commit range.
- Related documentation.

Do not fabricate model information, timestamps or Git commit hashes.

If the implementation report is committed separately from the code, reference the implementation commit rather than attempting to embed the report's own future commit hash.

#### Objective

Explain what the milestone was intended to achieve.

Reference the corresponding milestone in `IMPLEMENTATION-PLAN.md`.

#### Starting state

Describe the relevant project state before implementation began.

Record important existing functionality, assumptions, limitations and dependencies.

#### Work completed

Explain what was actually implemented.

Include sufficient technical detail for another agent to understand the changes without reading the entire Git diff.

Distinguish completed work from partially implemented functionality.

#### Files changed

List significant files added, modified, renamed or removed.

For each important file, briefly explain:

- What changed.
- Why it changed.
- Its responsibility within the project.

Group minor related changes where appropriate.

Do not reproduce entire source files or Git diffs in the report.

#### Technical decisions

Record significant implementation decisions and their rationale.

Where relevant, explain:

- Approaches considered.
- Selected approach.
- Reasons for the selection.
- Important tradeoffs.
- Limitations introduced.
- Rejected alternatives.

Focus on decisions that would be useful to future agents.

#### Problems encountered

Record meaningful issues discovered or encountered during implementation.

Include:

- Symptoms.
- Relevant error messages.
- Root cause, if established.
- Approaches attempted.
- Solution implemented.
- Remaining uncertainty.

Include unsuccessful approaches when knowing about them would prevent another agent from repeating the same mistake.

Do not conceal mistakes or omit important failures simply because they were eventually resolved.

#### Deviations from the plan

Identify any meaningful differences between the planned and actual implementation.

Explain why the deviation occurred and whether the relevant documentation was updated.

Distinguish intentional design improvements from incomplete work or implementation compromises.

#### Validation and testing

Record the actual validation performed.

Include, where applicable:

- Commands executed.
- Formatting results.
- Build results.
- Linting results.
- Test results.
- Manual testing.
- Visual testing.
- Performance measurements.
- Known validation gaps.

Reference relevant screenshots using relative paths when available.

Never claim tests passed, screenshots were inspected or performance was measured unless those actions actually occurred.

#### Known issues and limitations

Document unresolved bugs, technical debt, incomplete features, assumptions and risks.

Explain their relevance to future development.

#### Acceptance criteria

Review each milestone acceptance criterion.

Mark whether it was met, partially met or unmet. Cite the evidence for each assessment and explain any remaining work.

#### Handoff

Record the next milestone, the documents to read before continuing, and any issues or decisions that affect the next agent. Update `HANDOFF.md` with the current state and link back to the permanent milestone report.

## 8. Git and agent workflow

Use a single Git repository for sequential work by Codex and OpenCode.

- Inspect the workspace and Git status before making changes. Preserve existing user files and changes.
- Initialise the project repository if one does not already exist. Follow the existing repository conventions if one is present.
- Use clear commit messages and keep related changes together.
- Record the starting commit and the implementation commit or range in the milestone report. If starting from an empty repository, record that starting state.
- If needed, commit the implementation before finalising and committing the milestone report so the report can cite the actual implementation commit.
- At the end of a milestone, update `IMPLEMENTATION-PLAN.md` and `HANDOFF.md` and create the permanent report in `milestones/`. Preserve earlier reports as the development history.

## 9. M00 — Workspace foundation

Complete the foundation milestone in this session.

1. Inspect the workspace and the supplied materials. Preserve the three images in `references/` and record any missing inputs.
2. Establish the Rust project and Git workspace. Add a minimal Cargo application that builds and runs so the next milestone has a working starting point. Introduce only dependencies and modules needed for the foundation.
3. Create the project documentation described in section 6. The implementation roadmap should identify M00 as the current scope and M01 as the next milestone.
4. Create or maintain `HASHVAULT-API.md` using the supplied `api.md` as the primary source. Preserve exact field names, identify uncertainty and anonymise committed examples. Record any source limitation instead of filling gaps with guessed API behaviour.
5. Validate the workspace. Run the relevant Rust formatting, build or compile, lint and test checks, and smoke-test the minimal application. Record the exact commands and results, including any checks that could not run.
6. Complete `milestones/M00-workspace-foundation.md` with the work performed and actual Git references. Update the implementation plan and current handoff to reflect the result.

Reserve detailed UI architecture, visual design, charts, navigation and realistic interactive demo behaviour for the later UI milestones. Keep live API requests, the production backend, SQLite and persistent collection outside the UI development phase. Backend development requires my explicit approval of the UI.

### M00 acceptance criteria

- The Git and Cargo workspace provides a buildable, runnable starting point for the next agent.
- The root project documents are present and tailored to HashVaultTUI, with stable links between the plan, handoff and milestone report.
- `HASHVAULT-API.md` reflects the supplied API evidence and distinguishes direct, derived, locally tracked, external and unverified data.
- All three supplied images are retained under their original names in `references/`, with their availability and design-inspiration role recorded in `UI-DESIGN.md`.
- The milestone report records the work, decisions, deviations, issues, validation results and relevant Git commits. The implementation plan and handoff reflect the actual M00 status.
- M01 remains the next milestone and awaits a separate instruction to begin.

## 10. Completion and handoff

Report the M00 outcome, the workspace and documentation created, the validation performed, and any gaps or blockers. Link to `milestones/M00-workspace-foundation.md`, provide the relevant Git commit references and identify M01 as the next milestone. Stop after the M00 handoff.
