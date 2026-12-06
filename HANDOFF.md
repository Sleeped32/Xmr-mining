# HashVaultTUI handoff

**Phase:** UI-first development. **Last milestone:** M02 complete. **Active milestone:** none. **Next milestone:** M03 — Dashboard components and demo data, awaiting a separate instruction.

The current local branch is `codex/m02-application-shell`. The shell implementation is `53866ab884fa7b40a0e8542f20aaa006fc832297`. The [M02 report](milestones/M02-application-shell.md) records acceptance results and captures from the running binary.

- Run `cargo run --locked --offline` inside Kitty after dependencies are built. Use `1`, `2`, and `3` for the three routes, `Tab` for pane focus, `?` for help, and `q` or `Ctrl+C` to quit. The shell reserves the reviewed pane geometry and displays unloaded states. It uses Ratatui 0.29.0, Crossterm 0.28.1, and ordinary bold headlines in the two-row slots.
- App state belongs in `src/app.rs`. The session guard and event reader handle startup, shutdown, and resize. Keep input dispatch independent of data and rendering. Use `cargo test --locked --offline` and `python3 tests/pty_shell.py` after building to repeat the shell checks.
- M03 starts from the [visual design](UI-DESIGN.md), [architecture](ARCHITECTURE.md), and [API reference](HASHVAULT-API.md). Replace unloaded panel bodies with deterministic fixtures and verify fresh, stale, unavailable, and empty worker states. The latest complete mode roster controls Overview and Workers. A returned offline worker remains visible, and an omitted worker remains available in local History only when observations exist.
- M04 owns real chart geometry and Kitty placement, including rate units on each Y-axis tick. Production API calls and persistent collection require explicit UI approval.

See the [implementation plan](IMPLEMENTATION-PLAN.md) for scope and acceptance.
