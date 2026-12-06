# HashVaultTUI handoff

UI-first phase. M06 is complete. M07, performance and stability, is authorised and next.

The M06 implementation on `codex/m06-visual-refinement` is `602a0fc58c0cebfdf14479239bf364c8e0a385b8`. [M06 report and Kitty captures](milestones/M06-visual-refinement.md)

- Run `cargo run --locked --offline` in Kitty. Wide Overview uses a two-row current rate after the sizing probe. The 64 × 20 layout preserves both worker rows while showing stale age or scroll position. The wallet charts use embedded HashVault data and the worker archive uses in-memory replay observations.
- Use the [performance plan](PERFORMANCE.md) for M07. Measure the release build in repeatable idle, redraw, resize, and dense/sparse interactions. Profile cursor-triggered Kitty raster uploads and verify restoration. Use `HASHVAULT_TUI_GRAPHICS=cell` for the forced cell comparison.
- Verify with `cargo test --locked --offline` and `python3 tests/pty_shell.py`. Live requests, collection, and persistence await explicit UI approval.
