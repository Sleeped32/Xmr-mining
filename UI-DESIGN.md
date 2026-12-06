# HashVaultTUI visual design

HashVaultTUI opens on a chart-led Overview. The first screen answers three questions in order: how fast the selected wallet mode is mining, how close the wallet is to payout, and which workers need attention. Workers gives the selected rig room for inspection. History gives the hashrate trace room for investigation. The primary target is a Kitty window on a Sway laptop.

## Supplied design references

| Reference | Contribution to the design | Choice for this dashboard |
| --- | --- | --- |
| [Image 1](references/image.png) | Its overview makes the hashrate plot and fleet table easy to find in a dense screen. | Keep both on the first screen. Use one labelled counter strip for shares and give the chart the largest visual area. |
| [Image 2](references/image%281%29.png) | A compact secondary column lets operational context sit beside the chart. | Use a right-hand wallet ledger where the width allows it and expose that ledger at any size through `w`. Keep all worker rows on the same table baseline. |
| [Image 3](references/image%282%29.png) | A prominent current rate, quiet surrounding panels, and a visible row selection establish a clear order of attention. | Use one accented current rate, subdued rules, and a selection background plus an explicit row marker. |
| [Image 4](references/image%283%29.png) | Attention cues and a compact right rail give exceptions a place in the layout. | Put reported offline workers early in the table, maintain one navigation bar, and use a dedicated inspector for the selected worker. |

A fleet-first split would make constant worker triage faster, but would give the plot fewer columns. A sidebar would put full navigation labels within easy reach, at a recurring cost on a tiled laptop. The selected three-view shell gives wide columns to the plot, keeps workers immediately visible, and collapses the wallet ledger without shrinking the text.

## Kitty mockups

These are static terminal mockups rendered in Kitty using demo values. The [M01 report](milestones/M01-ui-design.md) documents the validation. The chart shown is the cell-rendered baseline.

| Mockup | Viewport | Design demonstrated |
| --- | --- | --- |
| [Overview, wide](screenshots/m01/overview-wide.png) | 136 × 36 | Current rate and averages, chart, wallet ledger, counters, and selected offline worker. |
| [Overview, stacked](screenshots/m01/overview-stacked.png) | 80 × 24 | The wallet summary becomes one line and worker state remains visible. |
| [Workers, wide](screenshots/m01/workers-wide.png) | 136 × 36 | Larger demo fleet with offline and unknown rows, plus an open worker inspector. |
| [History, compact](screenshots/m01/history-compact.png) | 104 × 28 | A wallet history range, visible data gap, and a selected point. |

## Layout and sizes

The shell owns the top navigation, source and freshness status, and contextual footer. Use a one- or two-cell horizontal inset to match the profile's width. The shell measures terminal columns and rows after every resize event. Pick the first matching row below. Heights count terminal rows, and plots and lists use the extra cells available after their minimum regions fit.

| Profile | Size | Overview composition | Workers and History |
| --- | --- | --- | --- |
| Wide | ≥128 × 32 | Top status and five-row metric shelf. A roughly 70/30 chart/ledger split with a two-cell gutter, followed by a one-line share strip and the fleet table. Chart and ledger share the middle band, at least 12 rows. | Workers can place an open inspector to the right of its scrollable list. History uses full width with space for a time axis and selected point below the plot. |
| Compact | ≥104 × 27 | Same order with denser chrome. Keep the chart/ledger split, give the ledger at least 36 columns, and use a middle band of at least nine rows. Condense the payout display to one row. Keep the three rate values and omit the Overview table's 1h-average column. | An open inspector overlays the list. History reduces axis labels before shrinking the plotting area. |
| Stacked | ≥64 × 20 | Current rate, 3h average and worker count share a compact shelf. Use a full-width chart, then a one-line wallet summary or the `w` shortcut when needed. Fleet retains name, state, and current rate. At 80 columns or wider it also shows last share. At the minimum reserve a header and at least one scrollable worker row. | Worker details and the wallet ledger use scrollable overlays. History can use two time labels and its selected-point line. |
| Below minimum | <64 columns or <20 rows | Keep a short resize notice and expose quit. At exceptionally small sizes, clip the notice at a valid character boundary. | Keep current view, mode, selection, and modal state so the previous context returns on resize. |

At 64 × 20, budget three shell rows, two metric rows, seven chart rows, one wallet row, four fleet rows, and two footer rows. Use the remaining row as a gap. Shorten footer hints before removing an action, and keep quit and wallet access visible.

Overview is a self-contained scan, with only the fleet table scrolling when it exceeds its height. The Worker view adds a name filter and a larger table. The inspector shows the selected worker's reported state, current and windowed rates, last share and heartbeat, active-miner count, and share counters. History is wallet hashrate by selected mode and range. The app remembers selections as the viewport changes. Large values and long names use display-cell-aware truncation, and full labels remain readable in details, wrapped where they exceed the inspector width.

## Visual system

- Use Kitty's configured monospace font. The mockups use IBM Plex Mono. Align numbers on their right edge and place units adjacent to numbers or in a shared labelled heading. Use ordinary Unicode lines and blocks, with an ASCII fallback for line art, markers, and plots.
- Start with graphite base `#13181D`, raised surface `#1A2229`, top and bottom bars `#1D262E`, foreground `#ECF0ED`, and secondary text `#A9B7BF`. Rules use `#34424B`, the plot grid `#35434B`, and the chart and current rate use orange `#FFAB66`.
- Use cold green `#82D6B0` for `Online`, warm coral `#FF8E87` for `Offline`, and amber `#F3C783` for stale or partial-data notices. Always include the corresponding label. Draw focused table selection with `>` and background `#413127`. Bracket the active tab and use a distinct diamond or ASCII marker for the chart cursor.
- Give the current hashrate the only orange numeric headline. Wallet balance, worker state, and the plain axis labels stay readable without decorative icons, additional card frames, or gradients. Use thin separators and small groups of blank cells to keep the scan lanes clear.

## Keyboard and state

| Key | Action |
| --- | --- |
| `1` / `2` / `3` | Open Overview / Workers / History and restore that view's focus and last valid selection. |
| `Tab` / `Shift+Tab` | Cycle between plot and worker table on Overview. Other views start on their primary control. Inside an open overlay it stays within the overlay. |
| `↑` / `↓` | Move in the focused worker table, or scroll an open compact overlay. Worker rows scroll into view. |
| `←` / `→` | Move to the previous or next available time sample when the plot is focused. |
| `[` / `]` | Step through 24h, 7d, and 30d on views with a chart, bounded at both ends. Overview and History share the chosen range for each mode. |
| `Enter` | Open the selected worker from either table and show its inspector. On the Overview plot, open History with the current range and point. |
| `m` | Switch Collective/Solo for stats, chart, and workers. Revenue stays wallet-wide and its individual unconfirmed amounts are labelled where shown. |
| `w` / `?` | Open the wallet ledger and share counters, or open key help. Keep `w` available at narrow sizes even when the payout row is abbreviated. |
| `/` | Edit a case-insensitive worker-name filter in Workers. Enter applies the query, Escape restores the previous query, and applying an empty query clears it. |
| `Esc` | Cancel filter input or close the topmost overlay or inspector. Otherwise return from Workers or History to Overview. |
| `q` / `Ctrl+C` | Quit and restore the terminal. The filter editor treats bare `q` and other unmodified character shortcuts as text. |

Overview starts with the worker table focused, and History opens on its plot. The fleet list puts reported offline first, unknown state next, and reported online last, with case-insensitive name ordering and a stable identity tie-breaker. Keep the selected identity across updates and resize. If a filter, mode change, or update removes it, choose the first visible row or clear selection when the list is empty. Close an inspector whose worker was removed, and return focus to the list. At wide sizes the open inspector follows the selected row. Within a stacked overlay, arrows scroll its content.

## Metrics and provenance

Wallet modes select the same branches in stats, workers, and chart. Overview and detail show real zeroes as zero, missing scalar fields as `—`, and an empty worker list with specific text. `No worker data` describes a missing collection. `No solo workers reported` describes an available empty solo collection. A failed or ageing refresh keeps the last known values under a visible freshness label. Mark affected sections and show the oldest relevant successful update age in the header, labelled as such when sections update at different times.

| Display | Source and display rule |
| --- | --- |
| Hashrate now, 3h avg, 24h avg | Mode wallet `hashRate`, `avg3hashRate`, `avg24hashRate`, in H/s. Format in H/s or kH/s as appropriate. The Overview table's 1h average uses worker `avg1hashRate`. |
| Workers reported and online | Mode worker array length and count of entries with `offline=false`. Show unknown state separately in the summary when present and qualify retained counts as stale when the worker section is stale. Use provider flag for each worker and keep the last reported rate independent. A positive rate can appear with `Offline`. |
| Last share and heartbeat | Derive age from `lastShare` and `lastHeartBeat` against the display clock. A known zero last-share timestamp displays `No share`. Missing, future, or invalid timestamps display `—`. |
| Confirmed, unconfirmed and payout threshold | Wallet `revenue.confirmedBalance`, `unconfirmedBalance.{collective,solo}.total`, and `payoutThreshold` in XMR atomic units. Display combined unconfirmed only with both mode amounts, otherwise show the available breakdown and a missing total. Keep 12-digit precision in the ledger, trimming insignificant trailing zeroes. |
| Payout progress | Confirmed / positive threshold. Show the derived percent when both inputs are valid. The bar saturates at 100% and the numeric label may exceed 100%. |
| Daily credited and paid | Wallet `dailyCredited` and `dailyPaid` in XMR. Keep both labels so credit and payment remain distinguishable. |
| Share counts | Mode wallet or selected worker `validShares`, `invalidShares` and `staleShares`. Label them as provider counters with their current scope. The UI has no reset or period baseline for these counters. |
| Wallet history | `chart.ts` as UTC epoch milliseconds and `ch` / `sh` in H/s for the active mode. The supplied source includes one daily point plus weekly/monthly request URLs. The simulated 7d and 30d series demonstrate the proposed UI, with provider payloads still unverified. |
| Demo and snapshot age | Demo identifies the source of all fixtures. Derive freshness from timing of the last successful section update. Local app time is used for age. History axis timestamps use UTC. |

Price, fiat values, miner temperature and power, latency, estimated earnings, pool luck, and network and pool-wide stats need additional evidence or instrumentation. Keep them outside these three views. See the [API reference](HASHVAULT-API.md) for the source and uncertainty by field.

## Chart behaviour

Use a 0-based kH/s axis with a readable upper tick at or above the plotted maximum. Keep the time domain proportional to timestamps across the selected range. Render available zero points on the baseline and explicit data gaps as breaks. When points outnumber the plot columns, preserve minimum and maximum points per time bucket in their original order and keep gap boundaries. A single point gets a marker and insufficient data gets a message. Use distinct markers for the selected point and its timestamp/value outside the plot. Left/right traverses available points. On a range change select the nearest available point to the old timestamp, or the latest point when there was no selection.

Use the cell chart on every terminal as the implementation baseline. The optional Kitty graphics path can improve line antialiasing and shape clarity while sharing scales and state. See [Architecture](ARCHITECTURE.md#kitty-rendering) for the rendering and fallback contract and [Performance](PERFORMANCE.md) for the M04/M07 checks.
