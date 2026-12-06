# HashVaultTUI architecture

M02 implements the interactive shell and design system. The [design](UI-DESIGN.md) controls the screen structure, input, and presentation. The panels display unloaded states until M03 introduces demo data.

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
| `event.rs` | Convert Crossterm input and resize into app events. Subscribe to resize before the first frame. Wait for input or resize, batch queued events, and check for Unix interrupt and termination signals while idle. | M02 |
| `app.rs` | Own route, focus, modal, mining mode, filters, selection, range, and scroll state. Apply typed actions before computing a view model. | Minimal state in M02, data in M03, full interactions in M05 |
| `ui/` | Own profile breakpoints, width budgets, theme, widgets, and views. Render a read-only view model into a frame. Keep cell chart display separate from chart model and renderer capabilities. | Shell in M02, panels in M03, charts in M04 |
| `data/` | Own UI-facing domain data and deterministic scenarios. Own timestamps, units, and absence semantics independent of widget types. | M03 fixture data, chart series in M04 |

Keep view models ephemeral and calculate display values at the derivation boundary before drawing. Widgets may own ephemeral Ratatui scroll state when necessary, but the selected item is app state. Introduce modules and types when the owning milestone uses them.

## Domain and display contract

These are proposed model shapes and units for demo data. Rust identifiers can follow the implementation's conventions.

| Model | Contents and invariants |
| --- | --- |
| Section state | Optional snapshot plus last successful receipt and optional failure status. A section may be waiting, fresh, stale with retained values, or unavailable without prior values. Track age independently for wallet stats, wallet revenue, each mode's workers and each mode/range chart and local-history query. Use monotonic time for receipt age and a UTC timestamp for observation. Derive header state from the essential wallet, ledger, workers and chart sections actually used in the current view. Use local `Partial data` for absent sections and `Stale` for retained ageing sections. Missing individual fields retain their own display state. |
| Wallet summary | Per-mode current and average rates in integer H/s, provider share and hash counts in unsigned integer types wide enough for the recorded values, and optional event times. Zero is a value. The observed `lastShare=0` case means no share in demo mappings. |
| Wallet ledger | Unsigned atomic XMR inputs, collective/solo unconfirmed amounts tracked separately, and daily credited and paid values. Checked integer addition for the combined unconfirmed amount. Leave precision intact until formatting. Percentage display handles a missing or zero threshold. |
| Current worker roster | A complete response replaces the roster for its wallet and mode, including a successful empty array. Accept updates in order and discard a superseded result. A failed or incomplete worker section keeps the last complete roster visibly stale or marks it unavailable. Counts and selections derive only from that roster. |
| Worker observation | Worker identity, UTC capture time, optional reported state and rates, and other supported fields. Keep display name separate. The eventual provider mapping must define identity with wallet/mode scope and validate how duplicate or reused worker names are represented. |
| Local worker catalogue | Worker identities with local observations, independently queried by wallet and mode. Last-recorded time and current-roster membership are distinct. An authoritative fresh roster can distinguish a historical-only worker from returned offline workers. If the current roster is unknown, expose that uncertainty. |
| History chart | Mode, range, source, window start/end in UTC milliseconds, and ordered timestamped optional H/s samples. Use present points for cursor selection. The fixture can declare coverage gaps explicitly. Provider-specific cadence and sparse-series gap detection belong to an independently verified mapping. |
| Selection and navigation | Store worker IDs per mode and cursor timestamps per chart mode/range. Rows and pixel/cell offsets are derived against the current data and viewport. When a remembered selection cannot be displayed, use the fallback in the design. |

The primary fixture plays an online worker, the same worker still present with an offline flag and a nonzero rate, and a complete later response that omits it. The local catalogue retains its earlier observations through the transition. Include a failed or incomplete refresh between complete responses, an empty complete response, and a worker reporting again after a gap. The UI phase uses deterministic in-memory fixtures. Include an empty zero-valued solo mode, long worker names and a fleet large enough to scroll, missing scalar data, absent and stale sections, and zero-, one-, sparse- and dense-point charts. A test can pass an explicit clock value. The first implementation needs a fixture refresh interval and an age-display cadence driven by the UI. Choose a demo-only stale interval in M03 and test the boundary. Keep any future provider timers and rate-limit handling outside the UI.

## Kitty rendering

- M02 uses Ratatui 0.29.0 and Crossterm 0.28.1 for text rendering and terminal events. Use Ratatui's buffer model for the whole ordinary UI, with chart labels, status and selection kept in the frame. Resolve dependencies and terminal modes in M02. The planned input uses ordinary keys with no enhanced keyboard protocol requirement. [Ratatui rendering and buffers](https://ratatui.rs/concepts/rendering/under-the-hood/)
- M02 reserves two-row headline rectangles and renders ordinary bold text. With populated headline values, evaluate Kitty text sizing as a small presentation layer by probing it under exclusive terminal I/O and testing invalidation when neighbouring cells redraw, the route changes or the viewport resizes. Keep measurement, alignment and regular text independent of the protocol. [Kitty text sizing protocol](https://sw.kovidgoyal.net/kitty/text-sizing-protocol/)
- M04 builds a fully functional text/Unicode cell chart, including an ASCII line and marker fallback. The enhanced Kitty path uses one bounded image placement in the plot rectangle for the antialiased trace, fill and plot grid. Keep axis labels, controls and the exact point readout as text cells. Size the value gutter using the full numeric label and unit. Feed the cell and Kitty chart paths the same positions for labelled ticks and samples. Both paths use the same chart model, sample selection and gap rules. A dedicated M04 spike should validate ratatui-image or a minimal placement adapter before finalising the integration. [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/), [ratatui-image documentation](https://docs.rs/ratatui-image/latest/ratatui_image/)
- Probe graphics capability and cell pixel dimensions with a bounded wait under exclusive terminal I/O. Clear only app-owned placements on resize, route changes, overlays, errors and exit. Use the cell plot when capabilities are absent or when graphics fail. Cache a plot by data revision, time range, geometry and theme. Keep point inspection independent of raster re-uploads where practical. Validate these paths and resource use during M04/M07.

## Future data boundary

After explicit UI approval, connect a provider mapping that produces the same section snapshots. Network transport, error retry, scheduling, persistence and wallet identity mapping belong outside screen rendering. Make the UI read the same source-neutral shapes used by demo fixtures. The [API reference](HASHVAULT-API.md) records the current wallet endpoint and known uncertainties.

## Persistent worker history

After backend approval, append observations from successfully obtained worker samples to local storage. Keep source identity, reported values and observation timestamp together. Replacement of the current roster must never cascade to stored worker observations. If a worker drops out or a collection fails, its history shows missing coverage rather than fabricated zero or offline points. A worker that returns resumes observations under the validated identity with a gap. If there are no stored samples, expose the empty state. The storage and retention policy belong to the backend implementation. The UI can query an all-recorded-workers catalogue and an individual worker's time series without accessing network payloads or storage internals.
