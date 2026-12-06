# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M03 complete. **Active milestone:** none. **Next milestone:** M04 — Charts and advanced terminal graphics, awaiting a separate instruction.

The current local branch is `codex/m03-dashboard-demo`. The M03 implementation is `4f648170fe0f4eccfe264b669c73d9a89dc7cff9`. The [M03 report](milestones/M03-dashboard-demo.md) records the source capture, replay verification, and Kitty captures.

- Run `cargo run --locked --offline` inside Kitty. The startup view uses an anonymised HashVault wallet response from 06 Dec 2026 at 05:55 UTC. The fixture contains actual displayed values, two reported collective workers, and a complete empty solo roster. The app reads the embedded fixture offline.
- Press `d` for the next simulated roster state and `r` to restore the capture. Up/down moves the selection; `h` opens the selected worker's recorded samples. The replay exercises returned offline workers, stale and unavailable sections, omission, retained local history, empty responses, return, and a long roster. A cold-start preview has a separate unavailable roster and preserves the active replay's archive and selections.
- M04 owns the chart model and renderer. The M03 request used `chart=false`. Wallet History displays the capture's lack of a chart, and Worker History displays the latest in-memory observation. Use a cell renderer and evaluate Kitty placement, with gaps and units such as `16 kH/s` on visible Y-axis ticks. See [UI-DESIGN.md](UI-DESIGN.md) and [ARCHITECTURE.md](ARCHITECTURE.md).
- Verify the shell and data model with `cargo test --locked --offline`, then run `python3 tests/pty_shell.py` against the built binary. Production requests and persistence require explicit UI approval.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for scope and acceptance.
