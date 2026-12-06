# HashVaultTUI architecture

The M00 binary prints a startup message and exits. M01 defines the UI contracts below. M02 will introduce the interactive shell. The [design](UI-DESIGN.md) controls the screen structure, input, and presentation.

## Ownership and data flow

~~~text
terminal events + demo clock  →  application updates  →  screen view model
                                          ↑                      ↓
                                   section snapshots          Ratatui frame
                                   from demo scenarios        and chart surface
~~~

| Target module | Owns | First use |
| --- | --- | --- |
| `main.rs` | Start the terminal session, run the application, report errors after restoring the terminal. | M02 |
| `terminal.rs` | A single session guard for raw mode, alternate screen, cursor visibility, and cleanup. Expose the current viewport and restore after normal exit, failed partial entry, and recoverable app errors. | M02 |
| `event.rs` | Convert Crossterm input and resize into app events. Wait with a timeout until the next visible update is due, and coalesce pending resize/input before a draw. | M02 |
| `app.rs` | Own route, focus, modal, mining mode, filters, selection, range, and scroll state. Apply typed actions before computing a view model. | Minimal state in M02, data in M03, full interactions in M05 |
| `ui/` | Own profile breakpoints, width budgets, theme, widgets, and views. Render a read-only view model into a frame. Keep cell chart display separate from chart model and renderer capabilities. | Shell in M02, panels in M03, charts in M04 |
| `data/` | Own UI-facing domain data and deterministic scenarios. Own timestamps, units, and absence semantics independent of widget types. | M03 fixture data, chart series in M04 |

Keep view models ephemeral and calculate display values at the derivation boundary before drawing. Widgets may own ephemeral Ratatui scroll state when necessary, but the selected item is app state. Introduce modules and types when the owning milestone uses them.

## Domain and display contract

These are proposed model shapes and units for demo data. Rust identifiers can follow the implementation's conventions.

| Model | Contents and invariants |
| --- | --- |
| Section state | Optional snapshot plus last successful receipt and optional failure status. A section may be waiting, fresh, stale with retained values, or unavailable without prior values. Track age independently for wallet stats, wallet revenue, each mode's workers and each mode/range chart. Use monotonic time for receipt age and a UTC timestamp for observation. Derive header state from the essential wallet, ledger, workers and chart sections actually used in the current view. Use local `Partial data` for absent sections and `Stale` for retained ageing sections. Missing individual fields retain their own display state. |
| Wallet summary | Per-mode current and average rates in integer H/s, provider share and hash counts in unsigned integer types wide enough for the recorded values, and optional event times. Zero is a value. The observed `lastShare=0` case means no share in demo mappings. |
| Wallet ledger | Unsigned atomic XMR inputs, collective/solo unconfirmed amounts tracked separately, and daily credited and paid values. Checked integer addition for the combined unconfirmed amount. Leave precision intact until formatting. Percentage display handles a missing or zero threshold. |
| Worker snapshot | A mode and fixture worker ID identify the row. Keep display name separate, plus optional provider offline flag, rates, share timestamps, heartbeat, active miners, and counters. Avoid inferring state from time or rate. The eventual backend will establish real identity semantics when mapping provider data. |
| History chart | Mode, range, source, window start/end in UTC milliseconds, and ordered timestamped optional H/s samples. Use present points for cursor selection. The fixture can declare coverage gaps explicitly. Provider-specific cadence and sparse-series gap detection belong to an independently verified mapping. |
| Selection and navigation | Store worker IDs per mode and cursor timestamps per chart mode/range. Rows and pixel/cell offsets are derived against the current data and viewport. When a remembered selection cannot be displayed, use the fallback in the design. |

The standard demo scenario is a deterministic collective fleet with online and offline workers, the latter retaining a positive reported rate. Include an empty zero-valued solo mode, long worker names and a fleet large enough to scroll, missing scalar data, absent and stale sections, and zero-, one-, sparse- and dense-point charts. A test can pass an explicit clock value. The first implementation needs a fixture refresh interval and an age-display cadence driven by the UI. Choose a demo-only stale interval in M03 and test the boundary. Keep any future provider timers and rate-limit handling outside the UI.

## Kitty rendering

- M02 uses Ratatui with Crossterm for text rendering and terminal events. Use Ratatui's buffer model for the whole ordinary UI, with chart labels, status and selection kept in the frame. Resolve dependencies and terminal modes in M02. The planned input uses ordinary keys with no enhanced keyboard protocol requirement. [Ratatui rendering and buffers](https://ratatui.rs/concepts/rendering/under-the-hood/)
- M04 builds the text/Unicode cell chart first, including ASCII line and marker fallbacks for configurations where Unicode symbols are unsuitable. Feed cell and pixel renderers the same time and rate domains, visible samples, selected point, and gap locations. Profile changes may reduce ticks or the sample density, with the selected point always inspectable by timestamp.
- Treat Kitty graphics as an optional enhancement over a bounded plot rectangle. In a focused M04 spike, try ratatui-image for protocol capability and placement, using a minimal raster drawing path first. Add Plotters only if the spike establishes a concrete need. Probe protocol and cell pixel size with a bounded wait while terminal I/O is exclusively owned. Compose image lifetime with resize and overlay behaviour. Track only placements/images owned by the app, and clear them on geometry or route changes, failure and exit. A modal covering the chart temporarily uses the cell chart under the modal to keep overlays opaque. Use the cell renderer after a failed probe, missing dimensions or a runtime image error. [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/), [ratatui-image documentation](https://docs.rs/ratatui-image/latest/ratatui_image/)
- Cache plot raster output by data revision, window, geometry and theme. Keep the cursor and its readout independent of an image upload. Limit concurrent rendering work to the latest needed plot. If safe placement, cleanup or measurable value proves poor, ship the cell renderer for the UI review and record the outcome.

## Future data boundary

After explicit UI approval, connect a provider mapping that produces the same section snapshots. Network transport, error retry, scheduling, persistence and wallet identity mapping belong outside screen rendering. Make the UI read the same source-neutral shapes used by demo fixtures. The [API reference](HASHVAULT-API.md) records the current wallet endpoint and known uncertainties.
