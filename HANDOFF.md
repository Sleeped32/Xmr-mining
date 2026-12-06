# HashVaultTUI handoff

UI-first phase. M04 is complete. M05, navigation and interactions, awaits a separate instruction.

The current local branch is `codex/m04-charts`. The M04 implementation is `1f92de75afd713deff0ea90f0b8d026fbd79c490`. [M04 report and terminal captures](milestones/M04-charts.md)

- Run `cargo run --locked --offline` in Kitty. The 24h, 7d and 30d wallet chart ranges use the embedded HashVault capture. The summary cards use the earlier M03 snapshot. Worker History uses in-memory replay observations and retains samples when a worker leaves the reported roster.
- Focus the chart with `Tab`, change range with `[` or `]`, and inspect individual samples with `←` or `→`. Use `d` to advance the simulated worker roster or `r` to reset it. Use `h` from a selected current worker to open its local archive. The focused pane's footer lists available actions.
- Kitty graphics activate after the capability probe. Set `HASHVAULT_TUI_GRAPHICS=cell` for the full Braille plot or `HASHVAULT_TUI_GRAPHICS=ascii` for ASCII plot marks. Use `cargo test --locked --offline` and run `python3 tests/pty_shell.py` against the built binary for regression checks.
- Start M05 with the keyboard and archive picker workflows in the [design](UI-DESIGN.md) and [implementation plan](IMPLEMENTATION-PLAN.md). M07 covers raster refresh cost. Production requests, persistence, and mining data collection await explicit UI approval.
