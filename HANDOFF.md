# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M01 revised. **Active milestone:** none. **Next milestone:** M02 — Application shell and design system, awaiting a separate instruction.

The local branch is `main`. The revised design commit is `2e3f8ed7be3e3b8a848a9434a5295c4b6c8a62b6`. Use the [revision report](milestones/M01-design-revision.md) to trace the user's feedback, changed contracts, and Kitty captures.

- Use the revised [visual design](UI-DESIGN.md) as the target. The wide Overview, 80 × 24 Overview, Workers inspector, and local Worker History mockups are linked there. M02 owns theme, terminal lifecycle, routes, viewport profiles, and headline geometry. M04 owns the filled Kitty chart and its cell fallback.
- The selected mode's latest complete worker response defines Overview and Workers. A returned offline worker remains visible, and a complete response that omits it removes the row. Failed or incomplete refreshes make the last complete roster visibly stale. A complete empty response clears it.
- Worker History lists all locally recorded workers for the selected wallet and mode, including those absent from the current roster. Use an in-memory fixture for the online → returned offline → omitted transition during the UI phase. Persistent collection and actual provider calls require explicit UI approval.
- The [architecture](ARCHITECTURE.md) defines roster/observation ownership and Kitty fallback conditions. The [API reference](HASHVAULT-API.md) records the user's approximately ten-minute observation as provider behaviour. The existing executable still prints the M00 readiness message.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for milestone boundaries and acceptance checks.
