# HashVaultTUI handoff

UI-first phase. M06 visual refinement and M07 performance and stability are complete. M08, the final UI review and approval, awaits a separate instruction.

The current local branch is `codex/m07-performance`. The M07 implementation is `9da93da5c3ba7b017d3978d46342e5a4b102f4ba`. [M06 visuals](milestones/M06-visual-refinement.md) · [M07 verification](milestones/M07-performance.md)

- Run `cargo run --release --locked --offline` in Kitty. The wide view uses the detected two-row hashrate headline. At 64 × 20 two roster rows remain visible alongside freshness and scroll information. The current roster follows the fixture response and local Worker History retains prior observations.
- The Kitty chart keeps its base image while inspecting samples and redraws the small cursor strip. `HASHVAULT_TUI_GRAPHICS=cell` selects Braille, and `HASHVAULT_TUI_GRAPHICS=ascii` selects ASCII plot marks. The benchmark and its raw results are linked from [PERFORMANCE.md](PERFORMANCE.md#m07-release-benchmark).
- Verify with `cargo test --locked --offline` and `python3 tests/pty_shell.py`. Use the [implementation plan](IMPLEMENTATION-PLAN.md) for M08. Live collection and persistence await explicit UI approval.
