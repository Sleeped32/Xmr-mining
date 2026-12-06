# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M00 complete. **Active milestone:** none. **Next milestone:** M01 — UI architecture and visual design, awaiting a separate instruction.

The local branch is `main`. The verified M00 foundation is commit `b4f5fcbea716421e0865bb9009d70490267048a2`. The [M00 report](milestones/M00-workspace-foundation.md) records the checks and decisions behind it.

- `cargo run --locked --offline` prints `HashVaultTUI workspace ready` and exits. This establishes a runnable Rust package with no dependencies.
- All four [design references](UI-DESIGN.md#supplied-design-references) are in `references/`. The [API reference](HASHVAULT-API.md) is based on the supplied capture, which has one daily chart point and no weekly or monthly response payloads. Use demo data for UI development.
- Start M01 from the [milestone roadmap](IMPLEMENTATION-PLAN.md), [UI objectives](UI-DESIGN.md), [architecture](ARCHITECTURE.md), and [API reference](HASHVAULT-API.md). M01 should evaluate all four references and settle layout, supported metrics, interactions, and the rendering approach for Kitty.
- Production networking, the API client, SQLite, and persistent collection are gated on the user's explicit UI approval.
