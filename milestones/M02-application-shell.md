# M02 — Application shell and design system

## Metadata

- **Completion date:** 2026-12-06
- **Agent:** Codex
- **Status:** Complete
- **Git branch:** `codex/m02-application-shell`
- **Starting commit:** `236be2cc3114c898afe10e96c60c664b019814cf`
- **Implementation commit:** `53866ab884fa7b40a0e8542f20aaa006fc832297`
- **Related documents:** [M02 plan](../docs/superpowers/plans/2026-12-06-m02-application-shell.md), [visual design](../UI-DESIGN.md), [M01 review](M01-production-review.md), and [current handoff](../HANDOFF.md)

## Objective and starting state

Build the Kitty application shell from the reviewed design and verify keyboard routing, resize recovery, and terminal lifecycle. The starting executable printed a readiness message. M01 had delivered visual mockups, a focus model, and viewport and terminal acceptance criteria.

## Work completed

- Implemented Overview, Workers, and History routes with a shared palette, framed panes, contextual footer, wallet and help overlays, mode and history-scope controls, and range selection. Route and pane names, active tab brackets, and the literal focus indicator preserve meaning in monochrome.
- Built viewport profiles at the reviewed boundaries. At narrow sizes the inspector appears as an overlay. Below the minimum, the shell shows a resize prompt and accepts quit. Route, mode, scope, range, focus, and an open help or inspector presentation are retained on recovery.
- Added a scoped terminal session and Crossterm event handling. The guard restores the screen, cursor visibility, styling, and raw mode on supported exits and errors. A bounded event batch coalesces pending resize or key input before drawing.
- Verified the implementation in Kitty with colour and with `NO_COLOR=1`. The read-only subagent reviewed the focus, event, and terminal code and found no blocking issues.

## Files changed

| Files | Changes |
| --- | --- |
| `Cargo.toml` and `Cargo.lock` | Ratatui 0.29.0, Crossterm 0.28.1, and Unix signal-hook 0.3.18 for interrupt and termination handling. |
| `src/main.rs`, `src/event.rs`, `src/terminal.rs` | Entrypoint, event batch and redraw loop, signal handling, and terminal session restoration. |
| `src/app.rs` | Route, focus, overlay, mode, scope, and range state. |
| `src/ui/` | Reviewed frame, viewport budgets, pane and modal rendering, palette, and shell controls. |
| `tests/pty_shell.py` | Linux PTY regression checks for resize, normal quit, signals, startup error, and cleanup. |
| `screenshots/m02/` | Six captures of the running shell. |
| [README](../README.md), [architecture](../ARCHITECTURE.md), and [performance](../PERFORMANCE.md) | Run and verification commands, current responsibilities, and rendering behaviour. |

## Technical decisions

Use Ratatui 0.29.0 with its matching Crossterm version and preserve Rust 1.85. The lockfile selects `instability` 0.3.10 after the first lock selected a release requiring Rust 1.88. Verified the final lock with the Rust 1.85.0 toolchain. Keep rendering state in ordinary terminal cells. Wide headline slots reserve two rows and render bold single-size text, so focus and resize behaviour can be checked with ordinary terminal rendering first.

The shell uses unloaded states for data panels. The inspector can be opened to verify its interaction and geometry. Worker selection, demo data and chart inspection depend on M03 and M04. The initial worker-history range follows the current mode until worker records exist. No provider or storage code was added.

## Problems encountered

- An early PTY resize could arrive during the first frame, before Crossterm installed its lazy resize listener. The first automated run reproduced a missed resize. Subscribing before drawing the first frame fixed it. The four PTY cases then passed in 12 consecutive runs.
- The capture environment initially inherited `NO_COLOR`. Used an isolated Kitty launch with it unset to verify RGB styling, then repeated the keyboard and resize walkthrough with `NO_COLOR=1` to verify the visible active tab and focus labels independently of colour.

## Validation and acceptance

| Check | Result |
| --- | --- |
| Keyboard focus in Kitty 0.51.1 under Sway 1.12 | Verified route keys, Tab and Shift+Tab, contextual Enter, Escape, and overlay containment. Help and wallet overlays preserve the active underlying pane. [Wide Overview](../screenshots/m02/overview-wide.png), [stacked Workers inspector](../screenshots/m02/workers-stacked.png), [compact History](../screenshots/m02/history-compact.png) |
| Resize recovery in Kitty | Resized from 144 × 40 through 80 × 24, 104 × 27, 60 × 17, and 64 × 20. Verified inspector focus survives shrink and recovery. Verified Worker History retained Solo, 7d, and chart focus after shrinking below minimum and back. [Below minimum](../screenshots/m02/resize-below-minimum.png), [recovered minimum](../screenshots/m02/recovered-minimum.png), [monochrome recovery](../screenshots/m02/monochrome-recovered-minimum.png) |
| Terminal cleanup in Kitty and the Linux PTY | In both Kitty walkthroughs Ctrl+C returned to the original screen with the same `stty -g` value. PTY assertions covered cursor-show and alternate-screen exit sequences, exact raw mode restoration, quit below minimum, SIGTERM status 143, and interactive startup preflight. Unit tests covered a partial enter and terminal output failure during restoration. |
| `cargo fmt --all -- --check`, `cargo build --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings` | Passed. |
| `cargo test --locked --offline` and `CARGO_TARGET_DIR=/tmp/hashvault-m02-msrv cargo +1.85.0 test --locked --offline` | Nine tests passed on both Rust 1.88.0 and 1.85.0. |
| `python3 tests/pty_shell.py` | Four cases passed on each of 12 consecutive runs against the final binary. |

All M02 acceptance criteria were met. The captures are from the shell, so their data panels are still unloaded. Kitty-sized headline text and plot graphics get their own capability and invalidation checks when those render paths are developed.

## Handoff

Use [HANDOFF.md](../HANDOFF.md) to continue from the verified shell on `codex/m02-application-shell`. M03 will supply deterministic data models and dashboard components, including the reported-roster and recorded-history cases. M03 awaits a separate instruction.
