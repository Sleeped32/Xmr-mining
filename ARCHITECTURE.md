# HashVaultTUI architecture

The terminal reads the same dashboard model from two sources. The offline demo reads embedded wallet captures and a deterministic replay. The live source reads HashVault on a background thread and keeps local worker observations in SQLite. The [design](UI-DESIGN.md) controls the screen structure, input, and presentation.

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
| `graphics/` | Probe Kitty capability and cell size, rasterise the chart plot, and manage the app's image. | M04 |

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

The initial demo loads the [anonymised HashVault snapshot](src/data/fixtures/hashvault-wallet.json). A manual 30-second replay step simulates an offline flag with a nonzero rate, a failed refresh, omission, a complete empty response, reappearance, a separate cold-start roster, and a dense long-name fleet. The replay distinguishes an explicit failure from the 60-second age threshold and steps a virtual clock rather than a wall-clock poller. The recorded catalogue appends an observation on each complete response for workers it contains. The cold-start scene has its own empty roster and preserves the playback archive. Resetting the replay starts again from the capture.

Current-roster and archive selection are independent and keyed by fixture worker alias per mode. Wallet plots use the embedded `stats` chart responses and retain separate cursors per mode and range. Their time window includes every provider bucket and leaves the tail blank up to capture time. Worker plots use that worker's recorded observations and retain their own range and cursor. Both plot elapsed time and preserve gaps and true zeroes. See the [capture evidence](HASHVAULT-API.md#m04-chart-capture).

The app owns each list's applied name filter and the active edit draft. The compact archive picker and the wide catalogue share one pane and selected identity. The archive reads recorded observations independently of the current roster, which supplies the membership status shown beside each identity.

## Kitty rendering

- M02 uses Ratatui 0.29.0 and Crossterm 0.28.1 for text rendering and terminal events. Use Ratatui's buffer model for the whole ordinary UI, with chart labels, status and selection kept in the frame. Resolve dependencies and terminal modes in M02. The planned input uses ordinary keys with no enhanced keyboard protocol requirement. [Ratatui rendering and buffers](https://ratatui.rs/concepts/rendering/under-the-hood/)
- Wide Overview reserves a two-row slot for the current rate. A cursor-position probe enables Kitty text sizing. The adapter writes the enlarged number and leaves its unit at ordinary size. Before a redraw it restores the ordinary cells, or clears the old footprint on resize, so Ratatui can draw routes and overlays consistently. Cell and compact modes keep the ordinary value. [Kitty text sizing protocol](https://sw.kovidgoyal.net/kitty/text-sizing-protocol/)
- The shared plot input drives a Braille or ASCII cell chart and, in Kitty, a bounded PNG containing the antialiased trace, fill, and grid. Axis labels, range controls, and the exact sample readout are text cells. The complete cell plot is present beneath the image. [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/)
- The adapter probes with exclusive terminal I/O before subscribing to input events. It uses a bounded timeout and retains startup keys gathered during the probe. It retains one base plot and a narrow transparent cursor strip under distinct app-owned image numbers. Equal data and geometry retain the base. Cursor movement refreshes the strip only when its pixel position changes. The adapter clears both images on resize, overlays, routes without a plot, and exit. [Release measurements](PERFORMANCE.md)

## Live data boundary

The live client fetches `workers=true&chart=false` periodically and requests the selected wallet chart period independently. A background thread keeps HTTPS requests out of the terminal input loop. The live source applies complete rosters per mode. A missing, malformed, or duplicate-name roster section retains the last complete rows as stale. An empty array replaces the current roster with an empty list. The [API reference](HASHVAULT-API.md) records the endpoint and known uncertainties.

## Persistent worker history

SQLite stores worker rates and reported state under wallet, mining mode, case-sensitive worker name, and local observation time. The current roster lives separately in memory and SQLite observations never backfill it. The archive enumerates previously recorded identities across restarts and caches only the selected series window for rendering. An omitted worker or failed poll leaves missing coverage in the chart. Workers with the same name under the same wallet and mode form one history because the documented endpoint supplies a name as the worker identity.
