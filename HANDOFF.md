# HashVaultTUI handoff

UI-first phase. M05 is complete. M06, visual refinement, awaits a separate instruction.

The current local branch is `codex/m05-navigation`. The M05 implementation is `16cc60b111ba20af457f68e42eb196d957fc8861`. [M05 report and terminal captures](milestones/M05-navigation.md)

- Run `cargo run --locked --offline` in Kitty. The wallet charts use embedded HashVault data. Local Worker History uses the in-memory replay. Press `d` three times from startup to omit `worker-01` from Overview while keeping its earlier observations selectable in Worker History.
- Press `3` for History and `v` to switch scopes. Tab and Shift+Tab move between the chart and the catalogue or compact picker. Use `/` to edit a filter, Enter to apply it, and Ctrl+U then Enter to clear. With a row selected, Enter opens its chart. The `h` shortcut opens the selected current worker's local history from Overview or Workers.
- Use `cargo test --locked --offline` and `python3 tests/pty_shell.py` against the built binary for regression checks. Set `HASHVAULT_TUI_GRAPHICS=cell` to force Braille or `HASHVAULT_TUI_GRAPHICS=ascii` for ASCII plot marks. [M04 rendering verification](milestones/M04-charts.md)
- Start M06 from the [visual design](UI-DESIGN.md) and [implementation plan](IMPLEMENTATION-PLAN.md) when authorised. M07 covers performance. Live requests, mining data collection, and persistence await explicit UI approval.
