# M00 — Workspace foundation

## Metadata

- **Completion date:** 2026-12-06
- **Agent:** Codex
- **Model:** GPT-6 family, exact model variant unavailable
- **Status:** Complete
- **Git branch:** `main`
- **Starting commit:** None. The workspace had no Git history.
- **Implementation commit:** `b4f5fcbea716421e0865bb9009d70490267048a2`
- **Related documents:** [Foundation brief](../HASHVAULT-TUI-FOUNDATION-PROMPT.md), [milestone plan](../IMPLEMENTATION-PLAN.md#m00--workspace-foundation), and [current handoff](../HANDOFF.md)

## Objective

Establish the [M00 workspace](../IMPLEMENTATION-PLAN.md#m00--workspace-foundation) and the inputs needed for original UI design in a later session. Leave the next agent a working Rust entry point, a source-grounded API reference, four design references, and a current handoff.

## Starting state

The project folder held the foundation brief and empty tool directories. `git status --short --branch` reported `fatal: not a git repository`. The `.git` directory contained no repository metadata. There was no Cargo package or prepared API reference. The supplied API notes and all four PNG attachments were readable.

## Work completed

Initialised a local Git repository on `main` and a Rust edition 2024 binary package. The executable prints a readiness message and exits. Copied all four source PNGs into `references/`, created the API reference and shared project documents, and recorded the UI-first roadmap from M00 through M08. Committed the original foundation brief verbatim with the project so its history is available to both agents.

## Files changed

| Files | Responsibility |
| --- | --- |
| `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `.gitignore` | Buildable Rust binary and locked package, with build output and the raw capture filename ignored. |
| [AGENTS.md](../AGENTS.md), [README.md](../README.md), [PLAN.md](../PLAN.md) | Shared expectations, build and run instructions, and project direction. |
| [ARCHITECTURE.md](../ARCHITECTURE.md), [PERFORMANCE.md](../PERFORMANCE.md) | Component responsibilities, data boundary, and future measurement approach. |
| [UI-DESIGN.md](../UI-DESIGN.md), `references/` | Visual objectives and all four inspiration PNGs. |
| [HASHVAULT-API.md](../HASHVAULT-API.md) | Wallet endpoint, fields and units, anonymised examples, and the evidence limits for UI metrics. |
| [IMPLEMENTATION-PLAN.md](../IMPLEMENTATION-PLAN.md), [HANDOFF.md](../HANDOFF.md), this report | Milestone status, continuation instructions, and permanent validation evidence. |

## Technical decisions

- Use a single Cargo binary with edition 2024 and a declared Rust 1.85 floor. Development checks ran with Rust and Cargo 1.88. The standard library suffices for this milestone. The roadmap puts terminal and graphics dependency decisions with the UI work they support.
- Keep the raw capture external and document observed API fields with an address placeholder and an anonymised worker name. Keep provider counters, derived values, local observations, external telemetry, and unknown semantics visible in the API reference so the demo can convey the same distinctions.
- Use two local commits. The first records the implementation so this report can cite its real Git object. The second records the completed milestone and handoff.

## Problems encountered

- Git initially rejected the workspace because `.git` was empty. `git init --initial-branch=main` created valid metadata in place.
- Request 3 terminates after its first chart point, and the weekly and monthly URLs have no response examples. [HASHVAULT-API.md](../HASHVAULT-API.md) records the evidence limit, including unverified chart cadence and auxiliary monetary units.

## Deviations from the plan

The foundation brief described three references. The user's M00 instruction supplied four. The first three copies use the brief's naming convention, and the fourth is `references/image(3).png`. All four copies were verified against the originals.

## Validation and testing

Run on Linux x86-64 with Rust and Cargo 1.88.0.

| Command or check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo build --locked --offline` | Passed. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo test --locked --offline` | Passed. Cargo reported zero test cases for the scaffold. |
| `cargo run --locked --offline` | Exited successfully and stdout matched `HashVaultTUI workspace ready` followed by a newline. |
| `./target/debug/hashvault-tui` | Exited successfully with stdin closed and produced the same stdout with empty stderr. |
| `cargo tree --locked --offline` | Only the root package appears. |
| `git diff --cached --check -- . ':(exclude)HASHVAULT-TUI-FOUNDATION-PROMPT.md'` | Passed for the authored files. The imported brief was checked with `git -c core.whitespace=-blank-at-eol diff --cached --check -- HASHVAULT-TUI-FOUNDATION-PROMPT.md` to preserve its existing Markdown hard breaks. |
| `cmp` on each attachment and repo copy | All four binary comparisons passed. The supplied foundation brief also retained its original SHA-256. |
| Local documentation and source checks | Relative links resolved. Checked exact query strings and observed keys against the capture, parsed both JSON examples, verified the sample amounts and worker arithmetic, and checked staged text for the capture's wallet identifiers. |

This milestone validates CLI startup. Interactive Kitty rendering, terminal lifecycle, and performance benchmarks require the UI executable from later milestones.

## Known issues and limitations

The Rust 1.85 minimum is the edition floor. The installed Rust 1.88 toolchain is the verified toolchain for M00. The API observations cover the supplied wallet capture, with limits for active solo workers, auxiliary balances, detailed payments, and historical chart responses documented in the [API reference](../HASHVAULT-API.md).

## Acceptance criteria

| Criterion | Result and evidence |
| --- | --- |
| Buildable and runnable Git/Cargo workspace | Met. The initial commit contains the binary and lockfile, and the offline build, lint, test command, and smoke check passed. |
| Tailored root documents and stable links | Met. The README indexes the project documents and the plan, handoff, and report link to one another. |
| API evidence and provenance | Met. [HASHVAULT-API.md](../HASHVAULT-API.md) describes exact request combinations, response fields, units, five data sources, and sample limits. |
| All four screenshot references preserved | Met. [UI-DESIGN.md](../UI-DESIGN.md#supplied-design-references) lists all four verified copies in attachment order. |
| Permanent milestone evidence and current handoff | Met. This report cites the implementation commit. The [roadmap](../IMPLEMENTATION-PLAN.md) and [handoff](../HANDOFF.md) reflect completion. |
| M01 awaits separate instruction | Met. The handoff identifies M01 as next and records the completed M00 state. |

## Handoff

[HANDOFF.md](../HANDOFF.md) gives the next agent the current branch, verified implementation, and source documents. M01 will evaluate the four references and establish the UI architecture and visual design once separately authorised.
