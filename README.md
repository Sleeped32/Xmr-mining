# HashVaultTUI

HashVaultTUI is a local terminal dashboard project for monitoring Monero mining on HashVault. The intended UI presents wallet and balance information, collective and solo hashrate, worker health, and historical trends. The target is Arch Linux with Sway, Kitty, and Zsh.

The M00 application is a Cargo executable that prints a startup message and exits. The UI development phase will use simulated mining data. Production integration follows explicit approval of the UI.

## Build and run

Use Rust and Cargo 1.85 or newer for edition 2024. Install Rustfmt and Clippy to run the development checks. The foundation was verified with Rust and Cargo 1.88.

~~~sh
cargo build --locked --offline
cargo run --locked --offline
~~~

The executable prints `HashVaultTUI workspace ready` to stdout. The current package uses the Rust standard library. Ratatui and Crossterm are the intended UI foundations. See the architecture for the graphics, diagnostics, and backend candidates.

## Project documents

- [Current handoff](HANDOFF.md) and [milestone roadmap](IMPLEMENTATION-PLAN.md)
- [Project plan](PLAN.md) and [architecture](ARCHITECTURE.md)
- [UI objectives and design references](UI-DESIGN.md)
- [HashVault API reference](HASHVAULT-API.md)
- [Performance objectives and measurement plan](PERFORMANCE.md)
- [Shared agent workflow](AGENTS.md)
