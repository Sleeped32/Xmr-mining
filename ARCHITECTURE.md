# HashVaultTUI architecture

M00 consists of the `hashvault-tui` binary in `src/main.rs`. It prints a startup message and exits without changing terminal modes. The repository uses a single Cargo package with a committed lockfile.

## Intended component responsibilities

| Area | Responsibility |
| --- | --- |
| Entrypoint | Start the application and surface fatal errors after restoring terminal state. |
| Application state | Own the current data snapshot, user-visible navigation and selection state, and normal exit decision. |
| Terminal lifecycle | Set up the terminal, own the active session, and restore modes on normal exit and handled failures. Validate cleanup paths when the shell is introduced. |
| Event handling | Read input and resize events and drive demo updates. Let the application handle state transitions so the renderer can focus on presentation. |
| UI | Lay out and render UI-facing state and its empty, missing, and offline cases. Make chart and advanced graphics decisions during M01. |
| Data | Define UI-facing mining data separately from demo generation. Preserve units and the distinction between zero, unavailable, and offline. |
| Future provider integration | Translate provider responses into UI-facing data at a source boundary after UI approval. Keep I/O, refresh timing, and persistence out of render code. |

As these areas become useful, use `app.rs`, `terminal.rs`, and `event.rs` for the shell, `ui/` for rendering, and `data/` for model definitions and demo scenarios. Agree field shapes and interaction state during M01 before introducing these modules.

## Data and rendering flow

The intended flow is demo data → application state → rendering. Terminal events and demo updates change state through the application. Dashboard components read a consistent snapshot and draw within their allotted area. Demo inputs should support repeatable active, offline, empty, and missing-data states without embedding presentation choices or real wallet details.

Ratatui and Crossterm are the intended foundation for the interactive shell. Evaluate Kitty Graphics Protocol, ratatui-image, and Plotters when the design establishes chart requirements, and consider Tracing when diagnostic needs arise. Verify version compatibility when adding dependencies. Tokio, Reqwest, Serde, and Rusqlite remain candidates for an approved backend. Avoid provider abstractions until shared data needs justify them.

See the [UI objectives](UI-DESIGN.md), [API vocabulary](HASHVAULT-API.md), and [performance considerations](PERFORMANCE.md).
