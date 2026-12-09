# M10 visual and UX refinement plan

**Date** 2026-12-08 · **Depends on** M09 (`e3ac4aa`) · **Status** Approved on 2026-12-08. M10 ships Scope A, Scope B, items 23 (inspector sparkline), 32 (CSV/JSON export), 38 (grouped help overlay), and additive mouse support. The Overview rail fix folds the share counters in. Pool-wide stats (M11), USD earnings (M12), and the background collector (M13) are approved and follow M10.

**Goal** Close the visual gaps verified in the 2026-12-08 vision review and layer in keyboard-first quality-of-life features, without changing data contracts or collection behavior.

**Evidence** A vision-capable subagent (`opencode-go/hy4-flash`, the best-output/lowest-cost vision model tested) reviewed full-screen Kitty captures of all three tabs against [UI-DESIGN.md](../../../UI-DESIGN.md). Every checkable transcription matched an independent tmux ground-truth capture of the live app, and the defects below were either cross-confirmed by a second model or verified in source. Scope A items are those verified findings.

## Progress (updated 2026-12-09)

Branch `opencode/m10-visual-ux` (scope base `82274a1`, tip `ee29ca2`, pushed). Gate: `CARGO_TARGET_DIR="$PWD/target/check-m10" ./scripts/check.sh` exit 0 — 55 Rust tests, 8 PTY checks, strict Clippy.

**Landed**
- A1 rail fold-in, A5 clock labels — `a005a33`
- A2 grouped Workers panels + fleet shares, A4 state chips, B15 share quality, 23 inspector sparkline — `7cb38ba`
- A3 focused-marker inset (both render paths) — `3ecfdcd`
- B7 Esc clears the filter first, B8 j/k/h/l, B9 g/G jumps, B12 `s` sort cycle, B14 Space pause, B20 `c`/`C` OSC 52 copy — `ee29ca2`
- A6 closed as a capture-method artifact, not a defect: a pointer-free framebuffer capture shows no caret; the bar seen in the reviewed screenshots was the mouse pointer. No code change.
- B10 (Enter deep-link) and B11 (`h` worker history) verified already implemented.

**Remaining**
- B13 filter match count; B16 hashrate-drop marker; B17 payout ETA; B18 freshness gradations; B19 dynamic terminal title; B21 live-mode hint; B22 refresh status line.
- Promoted items: 32 CSV/JSON export; 38 grouped `?` help overlay.
- Mouse support (additive, keyboard stays primary).
- Final validation (fresh wide + 64 × 20 Kitty captures), the `milestones/M10` report, updated handoff, and the merge to `main`.

## Scope A — Verified visual fixes (M10 core)

1. **Overview rail density.** `Wallet and payout` runs roughly half empty below the payout track while `Wallet share counters` sits in a compressed strip underneath. Fold the counters into the rail's empty lower half — the approved approach — restoring the documented 70/30 density.
2. **Workers vertical balance.** Fleet rows end about a quarter of the way down while borders run to the bottom of both panels. Space out the fleet and inspector rows, or bound them in grouped blocks.
3. **History marker inset.** Pull the focused sample cursor-line and diamond one cell inward from the plot's right border so the affordances stay unambiguous.
4. **Worker-state chips.** Render `Online`/offline as an explicit chip (background or boundary plus label) in both tables, replacing the bare `● Online`.
5. **Clock labeling.** The header (`DEMO · 06 Dec 05:55 UTC`) and the chart subtitle (`06 Dec 06:12 UTC`) read as contradictory. Label one as capture time and the other as window end.
6. **Caret artifact.** A visible I-beam appears in the sub-header row on all tabs even though `terminal.rs` sends `Hide` at startup. Reproduce in a clean Kitty window first; fix only if real. Suspects: kitty-graphics `MoveTo` interplay, or a capture-method artifact.

## Scope B — UX quick wins (approved M10 core; all small)

**Keyboard and navigation**
7. `Esc` as universal back: closes the overlay and clears the active filter.
8. `h/j/k/l` alongside arrow keys everywhere.
9. `g`/`G` (or Home/End) jump to the first/last fleet row.
10. Enter on an Overview row deep-links to Workers with that worker selected.
11. A key on the inspector opens History scoped to that worker.
12. `s` cycles table sort: name, current rate, last share, stale.
13. Incremental type-to-filter with a live match count.
14. `Space` pauses auto-refresh for reading, with a `PAUSED` badge.

**Information, from existing fields only**
15. Share-quality percentage (stale + invalid vs valid) per worker and fleet-wide.
16. Hashrate-drop marker when a worker's current rate falls well below its 1 h average.
17. Payout ETA extrapolated from the recent credited rate against the 0.005 threshold.
18. Fleet-strip freshness gradations: green under 60 s, amber under 5 min, red stale.

**Environment (kitty/Sway)**
19. Dynamic terminal title (`HashVault · 10.08 kH/s · 2/2 online`); the title currently stays at the launch program name.
20. `c` copies the wallet address and `C` the selected worker name via OSC 52 (also works over SSH).

**Onboarding and state**
21. Without `HASHVAULT_WALLET`, a one-line footer hint shows how to enable live mode.
22. Refresh status line: last attempt age, a spinner during fetch, and a short error text on failure.

## Promoted from the backlog on 2026-12-08

23. **Inspector sparkline** — per-worker 24 h mini-chart drawn from local SQLite history. (M)
32. **CSV/JSON export** — export worker history into the XDG data dir, with the path shown. (S)
38. **Grouped `?` help overlay** — grouped by tab with one-line descriptions. (S)

## Scope C — Remaining backlog

**Data and metrics**
24. Worker first-seen and session age in the inspector. (S)
25. Previous-period ghost line on the wallet chart. (M)
26. Plot smoothing toggle. (S)
27. Daily and weekly credited-XMR projection readout. (S)
28. Demo replay speed keys and jump-to-start. (S)

**Configuration and persistence**
29. XDG config file: default tab, range, refresh cadence, accent choices. (M)
30. Wallet profiles: save and switch multiple wallets in-UI; stored locally only. (M)
31. History retention setting with prune and vacuum maintenance. (S)
33. Local worker aliases displayed in both tables. (S)
34. Relative/absolute timestamp toggle (`t`). (S)

**Notifications**
35. `notify-send` on worker offline/recovery, toggleable. (M)
36. OSC 9/777 as the transport-independent fallback. (S)
37. Per-worker alert thresholds. (M)

**Help and empty states**
39. Empty-state guidance lines per tab. (S)

## Decisions recorded on 2026-12-08

- **Mouse support** (click and scroll) — approved for M10; additive only, the keyboard stays primary.
- **Pool-wide stats and network hashrate** — approved as **M11**; requires new HashVault endpoints documented in [HASHVAULT-API.md](../../../HASHVAULT-API.md) first.
- **USD/fiat earnings** — approved as **M12**; requires choosing an external price API (dependency and privacy trade-off) at that milestone's start.
- **Background collector service** (systemd user unit) — approved as **M13**; an architectural decision per [ARCHITECTURE.md](../../../ARCHITECTURE.md); changes when data is captured.
- **Multi-wallet aggregate view** — still parked; depends on wallet profiles (30).

## Non-goals for M10

No new external APIs, no background collection service, no theme engine, no changes to the documented wallet requests, and no new dependencies. Mouse support stays additive — the keyboard remains the primary interface.

## Validation

`CARGO_TARGET_DIR="$PWD/target/check-m10" ./scripts/check.sh` (formatting, locked offline debug and release builds, strict Clippy, the Rust test suite, and the offline PTY checks) plus fresh Kitty captures for each changed view at wide and 64 × 20, and a `milestones/M10-…` report recording the Git range, decisions, validation, and the updated handoff.
