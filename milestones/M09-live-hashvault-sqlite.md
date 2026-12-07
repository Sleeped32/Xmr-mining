# M09 — Live HashVault and SQLite worker history

| Item | Value |
| --- | --- |
| Status | Complete on 2026-12-07 |
| Branch | `codex/hashvault-live-backend` |
| Verified implementation range | `4c08d23fc426b8f4637162710e43ae7759875b84..54d815ecfd3d32f7b202b897404deb20dc29a384` |
| SQLite store source | OpenCode commit `3468e970449e330b85491bd5a3ff4655845cc078` |
| Approved M08 release | `81681261c56a5bfcba29731a29b8d989e55d1b78` |
| Verified release SHA-256 | `4dc217ed0dc7d7c30e903ec13a619302bcec53aa7c1d4100c4d481633b1e6d94` |

## Implementation decisions

- The HTTPS worker polls wallet statistics and worker lists about every 30 seconds and requests the selected wallet chart independently. The dashboard applies complete rosters by mining mode. A missing or invalid section keeps the last complete roster marked stale.
- Bundled SQLite stores worker rates and reported state by wallet, mining mode, worker name, and observation time. The current roster lives in memory. Worker History reads the selected time window from the database and preserves gaps. [Implementation plan](../docs/superpowers/plans/2026-12-06-live-backend.md) · [Architecture](../ARCHITECTURE.md#persistent-worker-history)

## Live HashVault verification

Sent the four documented GET requests to `/v3/monero/wallet/{address}/stats` using `curl --max-time 15` and the supplied wallet. The raw responses, wallet address, worker names, and temporary database were kept out of Git. [API reference](../HASHVAULT-API.md#wallet-statistics-requests)

| Query | Observed result |
| --- | --- |
| `workers=true&chart=false` | HTTP 200. Wallet statistics for both modes and revenue were present. Two collective workers were reported online and the solo roster was empty. |
| `poolType=false` | HTTP 200. The 24h chart returned 2,880 points. |
| `poolType=false&period=weekly` | HTTP 200. The 7d chart returned 1,009 points. |
| `poolType=false&period=monthly` | HTTP 200. The 30d chart returned 1,441 points. |

Ran the release binary in a private 144 × 40 tmux PTY with Braille rendering and `HASHVAULT_HISTORY_DB` set to a fresh temporary path. Overview agreed with the worker identities written to SQLite, Solo showed the complete empty roster, and the wallet view rendered an inspectable sample in all three ranges. The refresh and Help shortcuts responded during collection. Two polls produced four collective observations and zero solo observations.

Exited and reopened the app with the same database. Worker History enumerated the recorded identities and rendered a sample with its original pre-restart timestamp. The earlier observations remained in SQLite, `PRAGMA user_version` returned 1, and `PRAGMA integrity_check` returned `ok`. Both exits returned status 0 and restored the PTY attributes. The validation directory and database were removed afterward.

## Regression checks and acceptance

- `CARGO_TARGET_DIR="$PWD/target/check-m09-preview" ./scripts/check.sh` passed on Rust 1.88.0. Formatting, locked offline debug and release builds, strict Clippy, all 44 Rust tests, and all eight offline PTY tests passed.
- `env -u HASHVAULT_WALLET CARGO_TARGET_DIR="$PWD/target/check-m09-rust185" cargo +1.85.0 test --locked --offline --quiet` passed all 44 Rust tests.

| Acceptance criterion | Result |
| --- | --- |
| Reported offline rows stay in Overview. An incomplete poll retains the previous roster as stale. | Passed with deterministic HTTP responses through the app and SQLite. The live snapshot contained two online workers. |
| A later complete response removes omitted workers. A complete empty response clears the roster. | Passed with deterministic HTTP responses. The live Solo response also verified rendering of a complete empty roster. |
| Recorded history survives omission and restart. | Passed through deterministic HTTP and SQLite. The live restart also reopened an exact sample recorded before exit. |

The live check was a short validation of provider compatibility and persistence. Offline, stale, and omission transitions were covered by the deterministic test sequence.
