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

These are terminal-rendered design specimens with simulated data. The filled plots are Kitty image placements and the wide metrics use Kitty-sized text. The [production-readiness review](milestones/M01-production-review.md) records the independent critique and the applied changes.

| View | Size | Design specimen |
| --- | --- | --- |
| [Overview, wide](screenshots/m01-revised/overview-wide.png) | 144 × 40 | Full chart and ledger, explicit rate ticks, and roster focus with a reported offline worker. |
| [Overview, stacked](screenshots/m01-revised/overview-stacked.png) | 80 × 24 | Chart focus with an exact sample readout. The selected worker remains marked in the table. |
| [Workers, wide](screenshots/m01-revised/workers-wide.png) | 144 × 40 | 27 reported workers, a visible scroll range, a truncated long name, and an open inspector. |
| [Worker history](screenshots/m01-revised/history-workers.png) | 132 × 36 | Recorded catalogue includes an omitted worker, with a gap and stored samples shown to scale. |
| [Minimum Overview](screenshots/m01-revised/overview-minimum.png) | 64 × 20 | Stale roster, two visible rows, exact chart units, and footer actions. |
| [Below minimum](screenshots/m01-revised/below-minimum.png) | 60 × 17 | Resize prompt, preserved destination, and quit key. |
| [Empty Worker History](screenshots/m01-revised/history-empty.png) | 104 × 27 | A currently reported worker opened from Workers has no stored samples yet. |
| [Roster state specimens](screenshots/m01-revised/roster-empty-states.png) | Panel comparison | A complete empty roster has a known zero count. An unavailable roster before a first successful response has an unknown count. |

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
| Stacked | ≥64 × 20 | Group the current rate, 3h average and worker count in a single hero panel. Chart spans the width above a payout strip and the current roster. Retain the last-share column from 80 columns upward. When the chart has focus, its sample readout uses the payout strip space while `w` stays visible. The strip returns when focus moves to the table. | Details and the archive picker open as scrollable overlays. History keeps both scope choices and an exact point readout. |
| Below minimum | <64 columns or <20 rows | Render a short resize notice and honour quit. | Keep view, mode, focus, and selections for restoration after resize. |

At 64 × 20 use three shell rows, a three-row hero, a six-row chart, a one-row wallet shortcut or sample, five worker rows including title and headers, and two footer rows. Put the stale age and visible row range in the roster heading when applicable so both data rows stay visible. Use single-cell text, fewer time ticks, and thinner framing before shrinking content. Let the table scroll to its selected row. Keep the worker name, state, and latest reported rate visible.

## Visual system

- Use a dark ink base `#0B111A`, chrome `#101924`, panel `#121D2A`, plot `#101925`, and rule `#35475B`. Text is `#EDF3F7` or `#ACC0D1`. Use a warm rule on the collective/current-rate card and wallet plot. The header owns the active tab, demo/source status, wallet identity, and mode.
- Use `#FFAA6C` for the hashrate hero and wallet trace, `#79DCE4` for local history, `#77DBB0` for reported online, `#FF9693` for reported offline, and `#FFD389` for source/freshness warnings. Pair each status colour with a literal label. Use a selected-row background independently of focus. Mark the active pane with a cyan outline and the literal word `Focus`. The focused roster has a left selection edge. The focused plot has a cursor line and sample marker. The active tab has a filled key-and-name label.
- Give the current hashrate a two-row Kitty text treatment in wide Overview when supported. Its unit stays at ordinary size. Keep an ordinary bold text fallback. Use the user's configured monospace font. Samples use IBM Plex Mono. Align amounts and counters by their right edge, with H/s or kH/s in the value or heading.
- Use a high-contrast continuous line, restrained area fill, and subtle grid. Colours and panel outlines indicate hierarchy. Shape, labelling, borders, and spacing carry the same hierarchy in the cell fallback.

## Keyboard and state

| Key | Action |
| --- | --- |
| `1` / `2` / `3` | Open Overview / Workers / History and restore that view's focus and valid selection. |
| `Tab` / `Shift+Tab` | Cycle available panes. Overview alternates worker table and plot. Worker History alternates catalogue and plot, opening the picker in compact and stacked layouts. While a filter is being edited, the editor keeps focus. |
| `↑` / `↓` | Move through the focused live roster or recorded catalogue, or scroll an open compact overlay. |
| `←` / `→` | Inspect the previous or next available point when the plot is focused. |
| `[` / `]` | Choose 24h, 7d, or 30d, bounded at both ends. Preserve wallet range per mode and local chart range per selected worker. |
| `Enter` | Open the selected current worker's inspector, open the Overview plot in Wallet History, or apply a History catalogue selection and focus its plot. |
| `h` / `v` | Open local History for the selected current worker, or switch Wallet/Worker history when already on the History tab. |
| `m` | Switch Collective/Solo. Revenue is wallet-wide. Restore the applicable worker selection for the new mode. |
| `w` / `?` | Open wallet and share details or key help. |
| `/` | Edit a name filter in Workers or Worker History. Enter applies a case-insensitive substring match, Escape cancels the draft, and Ctrl+U clears the draft. Apply an empty query to show all names. |
| `Esc` | Cancel editing, dismiss an overlay or inspector, or return to Overview. |
| `q` / `Ctrl+C` | Quit and restore the terminal. Printable shortcuts remain literal text while editing a filter. |

The footer names the destination of the Tab key and the arrow/Enter action for the active pane. Fit these hints ahead of secondary shortcuts at narrow sizes. Preserve the underlying row or sample selection when focus moves. At the minimum retain Tab, the active arrows, Enter, and quit. Restore the prior focus and selection after a below-minimum resize. Use the same pane identity when a split panel becomes an overlay.

Overview starts with its worker table focused. Sort live rows by reported offline, unknown, and then reported online, with case-insensitive name ordering. Retain a valid worker selection by identity. If a complete refresh removes it, select the first remaining visible row or clear selection and close its current inspector. The history catalogue and selected historical worker are independent of live roster membership.

Workers and Worker History remember their filters independently for each mining mode. Filtering Workers leaves the Overview list and fleet totals intact. The `h` shortcut opens the selected worker's local chart and clears an archive filter that would hide that worker. At compact sizes, Escape closes the picker and returns to the chart.

## Status and layout acceptance

| Condition | Visible behaviour required in implementation |
| --- | --- |
| No complete roster yet | Start with a waiting state. On failure show **Worker data unavailable** and an unknown count. |
| Complete empty roster | Show **No collective workers reported** or the corresponding solo label and zero reported. Recompute counts and close any obsolete inspector. |
| Failed or incomplete refresh after success | Keep the last complete rows and counts, label the roster **Stale**, and show its last complete age. Align the fleet metric with the last reported count even when wallet data is newer. |
| Worker history is empty | Show **No local history yet** for a worker with no stored records. Show **No samples in this range** when its records are outside the window, with range controls available. |
| More rows than the roster can display | Show a visible row range and count. Keep the selected row within it when scrolling or resizing. Expand long names in the inspector and preserve state and rate alignment in the table. |
| Plot and table both available | Verify Tab and Shift+Tab, contextual arrows and Enter, selection retention, and visible focus in colour and monochrome. |
| Below minimum and back | Render the resize message and quit. On return restore route, mode, focus, range, and a still-valid selected identity. |

## Metrics and chart contract

| Display | Source and rule |
| --- | --- |
| Hashrate now, 3h and 24h average | Mode wallet `hashRate`, `avg3hashRate`, and `avg24hashRate`. Worker now and 1h average use the worker's `hashRate` and `avg1hashRate`. Format native H/s or kH/s consistently. |
| Reported fleet | Count the active mode array and flag derivations for the same snapshot. When present, unknown flags remain their own state. Mark stale retained data. |
| Last share, heartbeat and active miners | Worker `lastShare`, `lastHeartBeat`, and `activeMiners`. Derive ages from valid timestamps. A known zero last-share timestamp renders `No share`. |
| Confirmed, unconfirmed and payout threshold | Wallet `revenue.confirmedBalance`, `unconfirmedBalance.{collective,solo}.total`, and `payoutThreshold` in XMR atomic units. Combine unconfirmed only when both parts exist. Preserve up to twelve decimal places. |
| Payout, daily credited and daily paid | Confirmed divided by a positive threshold when both inputs are present. The bar clips at 100% and the label may exceed it. Keep daily credit and payment separate using `dailyCredited` and `dailyPaid`. |
| Shares | Provider `validShares`, `invalidShares`, and `staleShares`. Wallet and worker labels identify the scope. These are provider counters without a daily or session baseline. |
| Wallet history | Provider `chart.ts` with `ch` or `sh` by mode. The offline demo embeds three [captured HashVault series](HASHVAULT-API.md#m04-chart-capture) for 24h, 7d, and 30d and labels their capture time. |
| Worker history | Local successful observations by worker, timestamp, and mode. Plot recorded rates and show the provider state at the selected sample. Indicate current membership separately on the catalogue row. |

Use a zero-based rate axis and time-proportional X coordinates in UTC. Label every visible Y-axis tick with its unit, including zero. A 16 top tick reads `16 kH/s`, and the baseline reads `0 kH/s`. Reserve a right-aligned gutter sized to the longest formatted tick plus a gap. At short heights reduce the tick count before shortening a label. Use the same axis unit for Wallet and Worker History in both renderers. Keep true zero samples on the baseline. Break the line and fill across unavailable intervals, including time after the final observation. For dense data, preserve low and high points by time bucket without joining across gaps. Provide an exact UTC timestamp and rate for an inspected point. The cell fallback uses the same data and fits into the same layout. [Wallet API evidence](HASHVAULT-API.md), [rendering and data architecture](ARCHITECTURE.md)
