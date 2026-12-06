# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M01 complete. **Active milestone:** none. **Next milestone:** M02 — Application shell and design system, awaiting a separate instruction.

The local branch is `main`. The M01 design commit is `15ed37561141f0e02903a306530f1354d1fb2904`. The [M01 report](milestones/M01-ui-design.md) records the decisions and Kitty mockup validation.

- Use [UI-DESIGN.md](UI-DESIGN.md) for the Overview, Workers, and History designs, profile breakpoints, palette, and keyboard map. It links all four Kitty mockups and explains the contributions of the four supplied references.
- Use [ARCHITECTURE.md](ARCHITECTURE.md) for state ownership, terminal lifecycle, and the demo-data boundary. In M02 establish the Ratatui/Crossterm lifecycle, shell routes, styling, and resize behaviour. The demo panels follow in M03. M04 owns the baseline cell chart and the optional Kitty graphics evaluation.
- Use [HASHVAULT-API.md](HASHVAULT-API.md) for the observations behind each metric. The supplied capture contains one daily chart point and request URLs for weekly and monthly ranges. Demo scenarios need clear labels and separate states for true zero, missing data, stale data, and reported offline workers.
- The [M00 executable](milestones/M00-workspace-foundation.md) still prints a readiness message. Production API calls and persistent mining-data collection require explicit UI approval.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for scope and acceptance checks.
