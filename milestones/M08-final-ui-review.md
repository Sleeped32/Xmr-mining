# M08 — Final UI review

| Item | Value |
| --- | --- |
| Review date | 2026-12-06 |
| Status | Walkthrough and verification complete. UI approval pending. |
| Local branch | `codex/m08-final-ui-review` |
| Starting commit | `8f1b49b62519f2186eeecdb2a981ee3167d085c3` |
| Reviewed release commit | `81681261c56a5bfcba29731a29b8d989e55d1b78` |
| Release SHA-256 | `fc8ee833c65ed50e9d5a8b1144308f05a9dcd9eaa71aa607554cb05ca2131c2a` |
| Rendering environment | Kitty 0.51.1, isolated headless Sway 1.12, IBM Plex Mono |

The review used the offline wallet captures and roster replay. In the first pass the minimum Overview hid the `w Wallet` hint when chart focus replaced the payout strip with the sample. The reviewed release reserves space for the shortcut beside the sample and verifies it after resize. The regression check failed before the correction and passed afterward.

## Final screenshots

| View | Captures |
| --- | --- |
| Overview | [144 × 40](../screenshots/m08/overview-wide.png) · [104 × 28](../screenshots/m08/overview-compact.png) · [80 × 24](../screenshots/m08/overview-stacked.png) · [64 × 20 recovered](../screenshots/m08/minimum-recovered.png) |
| Workers | [Dense roster and inspector](../screenshots/m08/workers-dense.png) · [Filtered roster](../screenshots/m08/workers-filtered.png) · [Compact inspector](../screenshots/m08/workers-inspector-compact.png) |
| History | [Wallet chart](../screenshots/m08/history-wallet.png) · [Omitted worker and recorded sample](../screenshots/m08/history-worker.png) · [Archive picker at 64 × 20](../screenshots/m08/archive-picker-minimum.png) · [Empty Solo archive](../screenshots/m08/history-empty-solo.png) |
| Roster states | [Reported offline](../screenshots/m08/overview-offline.png) · [Stale at 64 × 20](../screenshots/m08/minimum-stale.png) · [Complete empty response](../screenshots/m08/minimum-empty.png) · [Unavailable](../screenshots/m08/minimum-unavailable.png) · [Dense viewport](../screenshots/m08/minimum-dense.png) |
| Overlays and resize | [Wallet details](../screenshots/m08/wallet-details.png) · [Wallet at 64 × 20](../screenshots/m08/wallet-minimum.png) · [Keyboard help](../screenshots/m08/keyboard-help.png) · [Below minimum](../screenshots/m08/below-minimum.png) |
| Cell renderers | [Braille, wide](../screenshots/m08/cell-overview.png) · [Braille at 64 × 20](../screenshots/m08/cell-minimum.png) · [ASCII, wide](../screenshots/m08/ascii-overview.png) |

## Kitty walkthrough results

| Check | Observed result |
| --- | --- |
| Overview and navigation | Opened Overview, Workers, and both History scopes. Checked Tab, Shift+Tab, contextual Enter and Escape, modal focus, wallet and Help overlays, and Collective/Solo switching. Verified the snapshot and chart capture times, payout ledger, and current roster. |
| Chart inspection | In 24h, Left/Right moved between `5.368 kH/s` at `06:11:30 UTC` and `5.698 kH/s` at `06:11:00 UTC`. The 7d and 30d ranges showed `7.453 kH/s` and `8.981 kH/s` at their latest samples. The range bounds held, Y-axis ticks included `kH/s`, and Solo showed a true zero. |
| Worker list and filtering | Opened the inspector from Overview and Workers. Verified uppercase matching, applying, cancelling printable shortcut edits, empty results, clearing, and the current-worker History shortcut. The dense list scrolled through 27 identities and the inspector showed the selected long name in full. |
| Roster transitions and archive | `worker-01` stayed in Overview while reported offline and during a failed refresh, then disappeared on omission. The archive showed **No longer reported** and opened the `5.95 kH/s` sample recorded offline at `05:55:45 UTC`. Left opened the earlier online sample. Verified complete empty, returned, unavailable, and dense states. The existing archive remained available while the roster was unavailable. |
| Resize and fallback | Tested 144 × 40, 104 × 28, 80 × 24, and 64 × 20. Returning from 60 × 17 preserved the picker draft, and a separate resize recovered the 7d selection, focus, and `w Wallet` hint. At 260 × 80 the raster cap selected the cell plot. Returning to 144 × 40 restored the Kitty graphics. Grayscale inspection of the minimum Braille capture confirmed the focus and worker states remained legible. |
| Terminal restoration | Completed the native and forced Braille walkthroughs, plus an ASCII smoke check. The native walkthrough matched 53 uploads with 53 scoped deletions. Braille and ASCII emitted no Kitty image commands. Tested `q`, Ctrl+C, SIGTERM, and `q` below minimum. Each restored the parent screen, cursor, and TTY mode. |

## Build and regression checks

- Formatting, locked offline debug and release builds, and strict Clippy passed.
- All 33 Rust tests passed on Rust 1.88.0 and 1.85.0.
- All eight PTY tests passed against the release binary in each of three modes. The modes were forced Braille, forced ASCII, and auto with an unanswered probe.

## Release performance check

The [M07 harness](../tests/bench_terminal.py) was rerun on the reviewed release with three native and three forced-cell repetitions. Its measurements cover application output, CPU, and memory through a drained PTY. The Kitty walkthrough separately checked the visible result and terminal restoration. [M07 measurement method](../PERFORMANCE.md#m07-release-benchmark)

| Workload | Native-protocol result | Forced Braille result |
| --- | --- | --- |
| Five-second idle | 0 output bytes and 0 observed CPU ticks in all runs | 0 output bytes and 0 observed CPU ticks in all runs |
| 32 cursor moves | 126,652 bytes, zero base uploads, 29 cursor updates | 4,450 bytes |
| Cursor output timing | 0.910 ms median run p95 to the last PTY read | 0.813 ms median run p95 |
| Peak RSS across complete runs | 5,752–5,788 KiB | 4,908–5,004 KiB |

[Per-run measurements and Kitty trace checks](evidence/M08-release.json)

## Approval gate

The release and screenshots above are the version presented for UI approval. Production API integration and persistent history are gated on the user's explicit approval. [Current handoff](../HANDOFF.md)
