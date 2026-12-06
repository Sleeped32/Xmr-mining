# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M01 revised. **Active milestone:** none. **Next milestone:** M02 — Application shell and design system, awaiting a separate instruction.

The local branch is `main`. The design review changes are in `b5eee69765847168ac4c68089de4ffb027a06fbb`. Read the [production-readiness review](milestones/M01-production-review.md) for the independent findings, revised captures, and runtime checks.

- Use the revised [visual design](UI-DESIGN.md) as the target. The previews cover wide and stacked Overview, a 27-worker roster, and the stale, empty, and below-minimum cases. M02 owns theme, terminal lifecycle, route and pane focus, viewport profiles, and headline geometry. M04 owns the filled Kitty chart and its cell fallback, including units such as `16 kH/s` on every displayed Y-axis tick.
- The selected mode's latest complete worker response defines Overview and Workers. A returned offline worker remains visible, and a complete response that omits it removes the row. Failed or incomplete refreshes make the last complete roster visibly stale. A complete empty response clears it.
- Worker History lists all locally recorded workers for the selected wallet and mode, including those absent from the current roster. Use an in-memory fixture for the online → returned offline → omitted transition during the UI phase. Persistent collection and actual provider calls require explicit UI approval.
- The [architecture](ARCHITECTURE.md) defines roster/observation ownership and Kitty fallback conditions. The [API reference](HASHVAULT-API.md) records the user's approximately ten-minute observation as provider behaviour. The existing executable still prints the M00 readiness message.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for milestone boundaries and acceptance checks.
