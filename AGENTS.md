# Working on HashVaultTUI

- Start with [HANDOFF.md](HANDOFF.md) and [IMPLEMENTATION-PLAN.md](IMPLEMENTATION-PLAN.md). Work on the authorised milestone and use its acceptance criteria to verify completion.
- Build for Arch Linux, Sway, Kitty, and Zsh. Keep the UI responsive, legible, and keyboard-operable. Use [UI-DESIGN.md](UI-DESIGN.md) for the current visual direction and [PERFORMANCE.md](PERFORMANCE.md) for measurement guidance.
- During the UI phase, drive the UI with realistic demo data. Start production API requests, networking, SQLite, and persistent mining-data collection only after the user explicitly approves the UI.
- Keep UI-facing data independent of the source and respect the boundaries in [ARCHITECTURE.md](ARCHITECTURE.md). Use [HASHVAULT-API.md](HASHVAULT-API.md) for field names and provenance. Anonymise sample identities and keep the raw wallet API capture out of Git.
- Codex and OpenCode work sequentially in this repository. Inspect Git status before edits, preserve existing work, and use focused commits. Add dependencies and modules when a current task needs them.
- Run formatting, a build, Clippy, tests, and an application smoke check where applicable. For UI milestones, validate the affected interaction and terminal cleanup, and record actual commands and results.
- At each milestone, write a permanent report under `milestones/` with the Git range, decisions, validation, and acceptance results. Update the roadmap and the concise current handoff. Put historical detail in the report.
