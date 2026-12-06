# HashVaultTUI handoff

UI-first phase. The M08 walkthrough and verification are complete. UI approval is pending.

The local branch is `codex/m08-final-ui-review`. The reviewed release is `81681261c56a5bfcba29731a29b8d989e55d1b78`. [Final screenshots and verification](milestones/M08-final-ui-review.md)

- Run `cargo run --release --locked --offline` in Kitty. Use `1`, `2`, and `3` for Overview, Workers, and History, and `?` for keyboard help. `HASHVAULT_TUI_GRAPHICS=cell` selects Braille and `HASHVAULT_TUI_GRAPHICS=ascii` selects ASCII plot marks.
- The release uses embedded wallet captures and an in-memory worker replay. In Overview, press `d` three times from startup to replay a worker's omission. Earlier observations remain selectable in Worker History. At 64 × 20 the focused Overview chart keeps `w Wallet` beside its sample.
- Backend development awaits explicit UI approval. Record the user's decision before starting production API integration, collection, or persistence. [Implementation plan](IMPLEMENTATION-PLAN.md)
