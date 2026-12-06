# M02 application shell implementation plan

**Goal** Build a runnable Kitty shell with tested route and pane focus, viewport recovery, and terminal restoration.

**Design** [Revised visual design](../../../UI-DESIGN.md) and [independent review](../../../milestones/M01-production-review.md) set the acceptance criteria. Use Ratatui and Crossterm, preserve the Rust 1.85 floor, and keep the shell independent of mining data.

1. **Terminal and event loop.** Own raw mode and the alternate screen in a scoped terminal session. Restore cursor, screen, and input mode on normal exit, partial entry errors, and loop errors. Handle Ctrl+C as a key and SIGINT/SIGTERM on the target OS. Use an event-driven loop with bounded input batching, and draw again only after input changes or resize.
2. **Route and focus state.** Define three routes, stable pane focus for each route, mode and range state, and help and wallet overlays. Test default/remembered focus, Tab and Shift+Tab, Enter and Escape, modal containment, available controls, and below-minimum input without mutating view state.
3. **Design system and layout.** Render the reviewed palette, navigation, framed regions, literal focus marker, contextual footer, and the four viewport classifications. Reserve two rows for headline values and render ordinary bold labels. Use [Ratatui rendering](https://ratatui.rs/concepts/rendering/under-the-hood/) for rendering structure. Keep the chart, wallet data, and roster bodies as truthful shell states.
4. **Verification and handoff.** Exercise the real binary in a PTY and Kitty. Verify key sequences, visible focus, recovery down and back over the viewport thresholds, raw mode and screen restoration, and error handling. Record facts and the handoff cut point, then stop at M02.

**Review focus** Partial terminal setup, recognised hotkeys with modifiers and releases, a popup taking modal input, resize while inspecting a worker pane, and a resize below the minimum while History retains scope and range.
