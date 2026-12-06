# HashVaultTUI

HashVaultTUI is a local terminal dashboard project for monitoring Monero mining on HashVault. The intended UI presents wallet and balance information, collective and solo hashrate, worker health, and historical trends. The target is Arch Linux with Sway, Kitty, and Zsh.

M03 populates Overview, Workers, and History from an embedded, anonymised HashVault wallet snapshot. The application reads the fixture offline. Production integration follows explicit approval of the UI.

## Build and run

Use Rust and Cargo 1.85 or newer for edition 2024. Install Rustfmt and Clippy to run the development checks. M02 was built and tested with Rust 1.85.0 and 1.88.0.

~~~sh
cargo build --locked
cargo run --locked --offline
~~~

Run in an interactive terminal such as Kitty. Use `1`, `2`, or `3` to switch routes, `Tab` or `Shift+Tab` to change pane focus, and `?` for keyboard help. Use `q` or `Ctrl+C` to quit. Use `d` to step through simulated worker states and `r` to return to the API capture. Use `↑` / `↓` to select workers and `h` to open a selected worker's recorded observations. The footer shows commands for the focused pane.

The dashboard uses Ratatui and Crossterm. The startup badge shows the sample capture time. The replay badge identifies simulated roster transitions, and worker names are fixture aliases. Run `cargo test --locked --offline` for state and layout checks and `python3 tests/pty_shell.py` after building for terminal lifecycle checks on Linux.

## Project documents

- [Current handoff](HANDOFF.md) and [milestone roadmap](IMPLEMENTATION-PLAN.md)
- [Project plan](PLAN.md) and [architecture](ARCHITECTURE.md)
- [UI objectives and design references](UI-DESIGN.md)
- [HashVault API reference](HASHVAULT-API.md)
- [Performance objectives and measurement plan](PERFORMANCE.md)
- [Shared agent workflow](AGENTS.md)
