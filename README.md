# HashVaultTUI

HashVaultTUI is a local terminal dashboard project for monitoring Monero mining on HashVault. The intended UI presents wallet and balance information, collective and solo hashrate, worker health, and historical trends. The target is Arch Linux with Sway, Kitty, and Zsh.

The live dashboard reads HashVault wallet and worker statistics, loads provider chart ranges, and records worker observations in local SQLite. The offline demo loads anonymised captures and uses an in-memory replay.

## Build and run

Use Rust and Cargo 1.85 or newer for edition 2024. Install Rustfmt and Clippy to run the development checks. M02 was built and tested with Rust 1.85.0 and 1.88.0.

~~~sh
cargo build --locked
cargo run --locked --offline
~~~

Run in an interactive terminal such as Kitty. Use `1`, `2`, or `3` to switch routes, `Tab` or `Shift+Tab` to change pane focus, and `?` for keyboard help. Use `q` or `Ctrl+C` to quit. Use `d` to step through simulated worker states and `r` to return to the API capture. Use `↑` / `↓` to select workers and `h` to open a selected worker's recorded observations. The footer shows commands for the focused pane.

## Live collection

Set `HASHVAULT_WALLET` to a public Monero wallet address to select live mode. For an interactive start without placing the address in your shell history, enter it when `read` waits for input.

~~~sh
read -rs HASHVAULT_WALLET
export HASHVAULT_WALLET
cargo run --release --locked --offline
~~~

The app records history while it is open. The default SQLite path is `$XDG_DATA_HOME/hashvault-tui/history.sqlite3`, with `~/.local/share/hashvault-tui/history.sqlite3` as the fallback. Set `HASHVAULT_HISTORY_DB` to override it. History is scoped by wallet, mining mode and worker name. Keep `HASHVAULT_WALLET` unset to run the offline demo.

Live worker polling runs about every 30 seconds. Press `r` to request an earlier refresh. Overview includes every worker in the latest complete response, including workers HashVault marks offline. A failed or incomplete response keeps the previous list with a stale label. A later complete response removes omitted workers from Overview. Their recorded samples remain selectable in Worker History after restarting the app.

Focus the chart to use `[` / `]` for range and `←` / `→` for individual samples. Kitty graphics start automatically after a successful capability check. Set `HASHVAULT_TUI_GRAPHICS=cell` for the Braille plot or `HASHVAULT_TUI_GRAPHICS=ascii` for ASCII plot marks.

Press `/` in Workers or Worker History to edit a case-insensitive name filter. Press Enter to apply, Esc to cancel, or Ctrl+U then Enter to clear. To find a worker that has disappeared from the reported roster, open History with `3`, use `v` to switch to Worker History if needed, and Tab to the catalogue or picker. Select the worker and press Enter to inspect its local samples.

The roster sorts with `s` (reported order, name, rate, last share, stale), jumps with `g` and `G`, and moves with `j`/`k` as well as the arrow keys. `Space` pauses auto-refresh for reading, `Esc` clears an active filter before going back, `c` copies the live wallet address and `C` the selected worker name through OSC 52, and `e` / `E` export worker history to CSV or JSON under the XDG data directory with the path shown in the footer. The mouse is additive: click the header tabs, click or drag rows to select, and scroll to step rows or samples. The wallet rail shows the payout ETA from the recent credited rate, and the terminal title carries the current rate and fleet status.

The header labels the roster capture time and the chart labels its window end, so the two clocks are distinct by design. The replay badge identifies simulated roster transitions, and worker names are fixture aliases. Run `cargo test --locked --offline` for state and layout checks and `python3 tests/pty_shell.py` after building for terminal lifecycle checks on Linux.

## Project documents

- [Current handoff](HANDOFF.md) and [milestone roadmap](IMPLEMENTATION-PLAN.md)
- [Project plan](PLAN.md) and [architecture](ARCHITECTURE.md)
- [UI objectives and design references](UI-DESIGN.md)
- [HashVault API reference](HASHVAULT-API.md)
- [Performance objectives and measurement plan](PERFORMANCE.md)
- [Shared agent workflow](AGENTS.md)
