# HashVaultTUI

HashVaultTUI is a local terminal dashboard project for monitoring Monero mining on HashVault. The intended UI presents wallet and balance information, collective and solo hashrate, worker health, and historical trends. The target is Arch Linux with Sway, Kitty, and Zsh.

The offline demo loads an anonymised HashVault wallet snapshot and captured 24h, 7d, and 30d wallet charts. Worker History plots observations from the in-memory demo replay. Production integration follows explicit approval of the UI.

## Build and run

Use Rust and Cargo 1.85 or newer for edition 2024. Install Rustfmt and Clippy to run the development checks. M02 was built and tested with Rust 1.85.0 and 1.88.0.

~~~sh
cargo build --locked
cargo run --locked --offline
~~~

Run in an interactive terminal such as Kitty. Use `1`, `2`, or `3` to switch routes, `Tab` or `Shift+Tab` to change pane focus, and `?` for keyboard help. Use `q` or `Ctrl+C` to quit. Use `d` to step through simulated worker states and `r` to return to the API capture. Use `↑` / `↓` to select workers and `h` to open a selected worker's recorded observations. The footer shows commands for the focused pane.

Focus the chart to use `[` / `]` for range and `←` / `→` for individual samples. Kitty graphics start automatically after a successful capability check. Set `HASHVAULT_TUI_GRAPHICS=cell` for the Braille plot or `HASHVAULT_TUI_GRAPHICS=ascii` for ASCII plot marks.

Press `/` in Workers or Worker History to edit a case-insensitive name filter. Press Enter to apply, Esc to cancel, or Ctrl+U then Enter to clear. To find a worker that has disappeared from the reported roster, open History with `3`, use `v` to switch to Worker History if needed, and Tab to the catalogue or picker. Select the worker and press Enter to inspect its local samples.

The header and chart each show their capture time. The replay badge identifies simulated roster transitions, and worker names are fixture aliases. Run `cargo test --locked --offline` for state and layout checks and `python3 tests/pty_shell.py` after building for terminal lifecycle checks on Linux.

## Project documents

- [Current handoff](HANDOFF.md) and [milestone roadmap](IMPLEMENTATION-PLAN.md)
- [Project plan](PLAN.md) and [architecture](ARCHITECTURE.md)
- [UI objectives and design references](UI-DESIGN.md)
- [HashVault API reference](HASHVAULT-API.md)
- [Performance objectives and measurement plan](PERFORMANCE.md)
- [Shared agent workflow](AGENTS.md)
