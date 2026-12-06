# HashVaultTUI visual design

Overview is a dense Kitty dashboard with four top readouts, a wide hashrate plot, a payout and share-counter rail, and a full-width table of the workers HashVault currently reports. Workers opens the current fleet and its inspector. History can show the wallet chart or a local worker archive, including workers that disappeared from the provider's roster.

## Supplied design references

| Reference | Visual contribution |
| --- | --- |
| [Image 1](references/image.png) | A wide chart beside smaller fact panels, with a fleet table aligned across the bottom. Use that density and clearly differentiated panels. |
| [Image 2](references/image%281%29.png) | Strong chart typography and a payout track that can be read at a glance. Put payout fraction and underlying amounts together in one ledger. |
| [Image 3](references/image%282%29.png) | A large, accented current hashrate and a visible selected row. Give the hero and chart warm outlines, and bracket other content with cool, quieter rules. |
| [Image 4](references/image%283%29.png) | A high-density operational sidebar and attention cues. Use explicit worker-state chips and give the History archive its own scoped rail. |

Use one navigation bar. The Overview rail is limited to wallet information. History is a focused archive and chart workspace. Switch context without duplicating tabs in a permanent sidebar.

## Kitty mockups

These are terminal-rendered design specimens with simulated data. The filled plots are Kitty image placements and the wide metrics use Kitty-sized text. The [revision report](milestones/M01-design-revision.md) records the validation.

| View | Size | Design specimen |
| --- | --- | --- |
| [Overview, wide](screenshots/m01-revised/overview-wide.png) | 144 × 40 | Full chart and ledger, visual priority for current rate, and the current roster with one reported offline worker. |
| [Overview, stacked](screenshots/m01-revised/overview-stacked.png) | 80 × 24 | Two-row hero, filled chart, compact payout strip, and current worker table. |
| [Workers, wide](screenshots/m01-revised/workers-wide.png) | 144 × 40 | Current roster and grouped details for a worker that HashVault still reports as offline. |
| [Worker history](screenshots/m01-revised/history-workers.png) | 132 × 36 | Recorded worker catalogue, including a worker no longer reported, with gaps and stored observations on the same time scale. |

## Current roster and local archive

- A complete successful wallet worker response replaces the current list for the mode it covers. Use exactly those reported rows in Overview and Workers, including those explicitly marked offline. Keep the provider's hashrate and offline flag independent. When a later complete response omits a worker, remove its row and update counts immediately. The user observes that offline entries typically remain visible for about ten minutes before HashVault omits them. Membership follows the response.
- If a response is missing the worker section, incomplete, or failed, mark the section stale or unavailable and retain the last complete list if there is one. A successful complete empty list clears the roster. The stale label qualifies the retained rows and counts.
- In History, **Wallet** uses the provider wallet chart. **Worker history** uses the local catalogue and observations for the selected wallet and mode. Its worker picker lists every locally recorded worker, including workers absent from a fresh complete roster. Label absence as **No longer reported**, reported rows by their last provider flag, and an unavailable or stale current roster as **Current status unknown**. Show when local data was first and last recorded where relevant and leave unobserved time blank.
- Opening History from a current row selects the same worker in the archive. A worker with no stored samples opens a **No local history yet** state. A missing roster or failed poll is a gap in coverage. Recorded zeroes and recorded offline states remain inspectable at their actual timestamps.
- The UI phase demonstrates these states with fixtures. Real local history begins with successful observations after production collection is approved and running. The wallet chart supplies wallet history only.

## Layout and sizes

| Profile | Size | Overview | Workers and History |
| --- | --- | --- | --- |
| Wide | ≥128 × 32 | Four KPI cards. Roughly 70/30 plot and wallet/share rail with a one-cell gutter. Full-width table below with worker, state, current rate, 1h average, valid, invalid, stale, and last share. | Reported fleet table and grouped inspector side by side. Worker History uses a catalogue rail and a full-height plot/readout. Wallet History uses the plot without the catalogue. |
| Compact | ≥104 × 27 | Same groups, shorter KPI shelf and 36-column ledger where it fits. Combine the two right-rail panels into a single wallet panel where height requires it. Move share counters to `w` in that profile. Omit table share columns before state, rate, or last share. | Use an inspector overlay in Workers. History uses a compact archive picker when the plot needs the width. |
| Stacked | ≥64 × 20 | Group the current rate, 3h average and worker count in a single hero panel. Chart spans the width above a payout strip and the current roster. Retain the last-share column from 80 columns upward. | Details and the archive picker open as scrollable overlays. History keeps both scope choices and an exact point readout. |
| Below minimum | <64 columns or <20 rows | Render a short resize notice and honour quit. | Keep view, mode, focus, and selections for restoration after resize. |

At 64 × 20 use three shell rows, a three-row hero, a six-row chart, a one-row wallet shortcut or summary, five worker rows including title and headers, and two footer rows. Use single-cell text, fewer time ticks, and thinner framing before shrinking the content. Let the table scroll to its selected row. Keep the worker name, state, and latest reported rate visible.

## Visual system

- Use a dark ink base `#0B111A`, chrome `#101924`, panel `#121D2A`, plot `#101925`, and rule `#35475B`. Text is `#EDF3F7` or `#ACC0D1`. Use a warm rule on the collective/current-rate card and wallet plot. The header owns the active tab, demo/source status, wallet identity, and mode.
- Use `#FFAA6C` for the hashrate hero and wallet trace, `#79DCE4` for local history, `#77DBB0` for reported online, `#FF9693` for reported offline, and `#FFD389` for source/freshness warnings. Pair each status colour with a literal label. A selected worker has a coloured left edge and selected background, and the active tab has a filled key-and-name label.
- Give high-priority values a two-row Kitty text treatment within a reserved region when supported. Keep an ordinary bold text fallback. Use the user's configured monospace font. Samples use IBM Plex Mono. Align amounts and counters by their right edge, with H/s or kH/s in the value or heading.
- Use a high-contrast continuous line, restrained area fill, and subtle grid. Colours and panel outlines indicate hierarchy. Shape, labelling, borders, and spacing carry the same hierarchy in the cell fallback.

## Keyboard and state

| Key | Action |
| --- | --- |
| `1` / `2` / `3` | Open Overview / Workers / History and restore that view's focus and valid selection. |
| `Tab` / `Shift+Tab` | Cycle available panes. Overview alternates worker table and plot. Worker History alternates catalogue and plot. Overlay focus stays inside the overlay. |
| `↑` / `↓` | Move through the focused live roster or recorded catalogue, or scroll an open compact overlay. |
| `←` / `→` | Inspect the previous or next available point when the plot is focused. |
| `[` / `]` | Choose 24h, 7d, or 30d, bounded at both ends. Preserve wallet range per mode and local chart range per selected worker. |
| `Enter` | Open the selected current worker's inspector, open the Overview plot in Wallet History, or apply a History catalogue selection and focus its plot. |
| `h` / `v` | Open local History for the selected current worker, or switch Wallet/Worker history when already on the History tab. |
| `m` | Switch Collective/Solo. Revenue is wallet-wide. Restore the applicable worker selection for the new mode. |
| `w` / `?` | Open wallet and share details or key help. |
| `/` | Edit a name filter in Workers and in the Worker History catalogue. Enter applies the query, Escape reverts edits, and an empty query clears it. |
| `Esc` | Cancel editing, dismiss an overlay or inspector, or return to Overview. |
| `q` / `Ctrl+C` | Quit and restore the terminal. Printable shortcuts remain literal text while editing a filter. |

Overview starts with its worker table focused. Sort live rows by reported offline, unknown, and then reported online, with case-insensitive name ordering. Retain a valid worker selection by identity. If a complete refresh removes it, select the first remaining visible row or clear selection and close its current inspector. The history catalogue and selected historical worker are independent of live roster membership.

## Metrics and chart contract

| Display | Source and rule |
| --- | --- |
| Hashrate now, 3h and 24h average | Mode wallet `hashRate`, `avg3hashRate`, and `avg24hashRate`. Worker now and 1h average use the worker's `hashRate` and `avg1hashRate`. Format native H/s or kH/s consistently. |
| Reported fleet | Count the active mode array and flag derivations for the same snapshot. When present, unknown flags remain their own state. Mark stale retained data. |
| Last share, heartbeat and active miners | Worker `lastShare`, `lastHeartBeat`, and `activeMiners`. Derive ages from valid timestamps. A known zero last-share timestamp renders `No share`. |
| Confirmed, unconfirmed and payout threshold | Wallet `revenue.confirmedBalance`, `unconfirmedBalance.{collective,solo}.total`, and `payoutThreshold` in XMR atomic units. Combine unconfirmed only when both parts exist. Preserve up to twelve decimal places. |
| Payout, daily credited and daily paid | Confirmed divided by a positive threshold when both inputs are present. The bar clips at 100% and the label may exceed it. Keep daily credit and payment separate using `dailyCredited` and `dailyPaid`. |
| Shares | Provider `validShares`, `invalidShares`, and `staleShares`. Wallet and worker labels identify the scope. These are provider counters without a daily or session baseline. |
| Wallet history | Provider `chart.ts` with `ch` or `sh` by mode. The reference has one daily point and weekly/monthly request URLs. Full demo series are simulated. |
| Worker history | Local successful observations by worker, timestamp, and mode. Plot recorded rates and show the provider state at the selected sample. Indicate current membership separately on the catalogue row. |

Use a zero-based rate axis and time-proportional X coordinates in UTC. Keep true zero samples on the baseline. Break the line and fill across unavailable intervals, including time after the final observation. For dense data, preserve low and high points by time bucket without joining across gaps. Provide an exact UTC timestamp and rate for an inspected point. The cell fallback uses the same data and fits into the same layout. [Wallet API evidence](HASHVAULT-API.md), [rendering and data architecture](ARCHITECTURE.md)
