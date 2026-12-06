use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use super::{Mode, Sample, Worker};

/// Schema version stored in SQLite's `user_version` pragma.
const SCHEMA_VERSION: i64 = 1;

/// One row per (wallet, mode, polling time). A row records an explicit chart
/// gap: a tick at which the mode was polled, regardless of whether any worker
/// was observed. The composite primary key doubles as the covering index for
/// the gap lookups in [`HistoryStore::samples`].
const SCHEMA_SQL: &str = "\
CREATE TABLE polls (
    wallet TEXT    NOT NULL,
    mode   INTEGER NOT NULL,
    at_ms  INTEGER NOT NULL,
    PRIMARY KEY (wallet, mode, at_ms)
) WITHOUT ROWID;

CREATE TABLE observations (
    wallet  TEXT    NOT NULL,
    mode    INTEGER NOT NULL,
    name    TEXT    NOT NULL,
    at_ms   INTEGER NOT NULL,
    rate    INTEGER,
    offline INTEGER,
    PRIMARY KEY (wallet, mode, name, at_ms)
) WITHOUT ROWID;
";

/// SQLite-backed persistence for per-worker polling history.
///
/// Identity is the case-sensitive worker `name` scoped to a `wallet` and a
/// mining [`Mode`]. Rates are stored as 64-bit integers and re-interpreted
/// bit-for-bit so the full `u64` range round-trips without loss.
pub(crate) struct HistoryStore {
    conn: Connection,
}

impl HistoryStore {
    /// Opens (or creates) the database at `path`, migrating to the current
    /// schema version when the file is new.
    pub(crate) fn open(path: &Path) -> rusqlite::Result<Self> {
        let mut conn = Connection::open(path)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        match version {
            0 => {
                let tx = conn.transaction()?;
                tx.execute_batch(SCHEMA_SQL)?;
                tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
                tx.commit()?;
            }
            SCHEMA_VERSION => {}
            other => {
                return Err(rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error {
                        code: rusqlite::ffi::ErrorCode::NotADatabase,
                        extended_code: 0,
                    },
                    Some(format!(
                        "HistoryStore schema version {other} is not supported (expected {SCHEMA_VERSION})"
                    )),
                ));
            }
        }
        Ok(Self { conn })
    }

    pub(crate) fn record(
        &mut self,
        wallet: &str,
        at_ms: u64,
        rosters: [Option<&[Worker]>; 2],
    ) -> rusqlite::Result<()> {
        let at_ms = at_ms as i64;
        let tx = self.conn.transaction()?;

        // A poll is recorded at most once per (wallet, at_ms): a retry must be
        // a no-op rather than appending or overwriting earlier observations.
        let already: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM polls WHERE wallet = ?1 AND at_ms = ?2 LIMIT 1",
                params![wallet, at_ms],
                |row| row.get(0),
            )
            .optional()?;
        if already.is_some() {
            return Ok(());
        }

        for mode in Mode::ALL {
            let mode_i64 = mode.index() as i64;
            // Every mode tick is remembered as an explicit chart gap, even when
            // the roster was missing (None) or empty (Some([])).
            tx.execute(
                "INSERT INTO polls (wallet, mode, at_ms) VALUES (?1, ?2, ?3)",
                params![wallet, mode_i64, at_ms],
            )?;

            let Some(rows) = rosters[mode.index()] else {
                continue;
            };
            let mut stmt = tx.prepare(
                "INSERT INTO observations (wallet, mode, name, at_ms, rate, offline)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for worker in rows {
                stmt.execute(params![
                    wallet,
                    mode_i64,
                    worker.name.as_str(),
                    at_ms,
                    rate_to_sql(worker.stats.rate),
                    offline_to_sql(worker.offline),
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub(crate) fn names(&self, wallet: &str, mode: Mode) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT name FROM observations
             WHERE wallet = ?1 AND mode = ?2
             ORDER BY name",
        )?;
        let names = stmt
            .query_map(params![wallet, mode.index() as i64], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(names)
    }

    pub(crate) fn samples(
        &self,
        wallet: &str,
        mode: Mode,
        name: &str,
        start_ms: u64,
        end_ms: u64,
    ) -> rusqlite::Result<Vec<Sample>> {
        let mode_i64 = mode.index() as i64;
        let start = start_ms as i64;
        let end = end_ms as i64;

        let observations = {
            let mut stmt = self.conn.prepare(
                "SELECT at_ms, rate, offline FROM observations
                 WHERE wallet = ?1 AND mode = ?2 AND name = ?3
                   AND at_ms >= ?4 AND at_ms <= ?5
                 ORDER BY at_ms",
            )?;
            let rows = stmt.query_map(params![wallet, mode_i64, name, start, end], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })?;
            rows.collect::<rusqlite::Result<Vec<(i64, Option<i64>, Option<i64>)>>>()?
        };

        // No observations in the window: return empty rather than emitting
        // synthetic gaps.
        if observations.is_empty() {
            return Ok(Vec::new());
        }

        let polls = {
            let mut stmt = self.conn.prepare(
                "SELECT at_ms FROM polls
                 WHERE wallet = ?1 AND mode = ?2 AND at_ms >= ?3 AND at_ms <= ?4
                 ORDER BY at_ms",
            )?;
            let rows = stmt.query_map(params![wallet, mode_i64, start, end], |row| {
                row.get::<_, i64>(0)
            })?;
            rows.collect::<rusqlite::Result<Vec<i64>>>()?
        };

        // Merge observations with every poll tick. Ticks without an observation
        // become explicit gap samples (rate and offline both unknown). Ticks
        // before the first observation in the window are skipped.
        let first_ts = observations[0].0;
        let mut out = Vec::with_capacity(polls.len());
        let mut observed = observations.into_iter().peekable();
        for ts in polls {
            if ts < first_ts {
                continue;
            }
            if observed.peek().is_some_and(|(obs_ts, _, _)| *obs_ts == ts) {
                let (_, rate, offline) = observed.next().expect("peeked observation");
                out.push(Sample {
                    ts: ts as u64,
                    rate: sql_to_rate(rate),
                    offline: sql_to_offline(offline),
                });
            } else {
                out.push(Sample {
                    ts: ts as u64,
                    rate: None,
                    offline: None,
                });
            }
        }
        Ok(out)
    }
}

fn rate_to_sql(rate: Option<u64>) -> Option<i64> {
    rate.map(|rate| rate as i64)
}

fn sql_to_rate(raw: Option<i64>) -> Option<u64> {
    raw.map(|raw| raw as u64)
}

fn offline_to_sql(offline: Option<bool>) -> Option<i64> {
    offline.map(i64::from)
}

fn sql_to_offline(raw: Option<i64>) -> Option<bool> {
    raw.map(|value| value != 0)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::HistoryStore;
    use crate::data::{Mode, Sample, Stats, Worker};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    /// A database file in a fresh temp directory, removed on drop. Tests never
    /// touch the user's production database.
    struct TempDb {
        path: PathBuf,
    }

    impl TempDb {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join("hashvault-tui-store-tests");
            std::fs::create_dir_all(&dir).unwrap();
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = dir.join(format!("{tag}-{}-{id}.db", std::process::id()));
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDb {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    fn worker(name: &str, rate: Option<u64>, offline: Option<bool>) -> Worker {
        Worker {
            name: name.to_string(),
            stats: Stats {
                rate,
                avg_1h: None,
                avg_3h: None,
                avg_6h: None,
                avg_24h: None,
                last_share: None,
                valid_shares: None,
                invalid_shares: None,
                stale_shares: None,
            },
            offline,
            last_heart_beat: None,
            active_miners: None,
        }
    }

    #[test]
    fn names_are_scoped_to_wallet_and_mode_and_sorted() {
        let db = TempDb::new("names");
        let mut store = HistoryStore::open(db.path()).unwrap();

        // Record out of order and across modes/wallets to prove stable,
        // case-sensitive scoping.
        let collective = [
            worker("beta", Some(20), None),
            worker("Alpha", Some(30), None),
            worker("alpha", Some(40), None),
        ];
        store
            .record("wallet-A", 1000, [Some(&collective), None])
            .unwrap();
        let solo = [worker("gamma", Some(50), None)];
        store.record("wallet-A", 2000, [None, Some(&solo)]).unwrap();
        let other = [worker("zeta", Some(60), None)];
        store
            .record("wallet-B", 3000, [Some(&other), None])
            .unwrap();

        assert_eq!(
            store.names("wallet-A", Mode::Collective).unwrap(),
            vec!["Alpha", "alpha", "beta"]
        );
        assert_eq!(store.names("wallet-A", Mode::Solo).unwrap(), vec!["gamma"]);
        assert_eq!(
            store.names("wallet-B", Mode::Collective).unwrap(),
            vec!["zeta"]
        );
        assert!(store.names("wallet-B", Mode::Solo).unwrap().is_empty());
    }

    #[test]
    fn offline_to_omitted_gap_persists_after_reopen() {
        let db = TempDb::new("reopen");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let online = [worker("w1", Some(5_950), Some(false))];
        store.record("w", 1000, [Some(&online), None]).unwrap();
        let offline = [worker("w1", Some(5_950), Some(true))];
        store.record("w", 2000, [Some(&offline), None]).unwrap();
        // w1 is omitted from the third poll.
        let omitted = [worker("w2", Some(100), Some(false))];
        store.record("w", 3000, [Some(&omitted), None]).unwrap();
        drop(store);

        let store = HistoryStore::open(db.path()).unwrap();
        assert_eq!(
            store.names("w", Mode::Collective).unwrap(),
            vec!["w1", "w2"]
        );
        assert_eq!(
            store
                .samples("w", Mode::Collective, "w1", 1000, 3000)
                .unwrap(),
            vec![
                Sample {
                    ts: 1000,
                    rate: Some(5_950),
                    offline: Some(false)
                },
                Sample {
                    ts: 2000,
                    rate: Some(5_950),
                    offline: Some(true)
                },
                Sample {
                    ts: 3000,
                    rate: None,
                    offline: None
                },
            ]
        );
    }

    #[test]
    fn empty_and_missing_do_not_destroy_records() {
        let db = TempDb::new("empty-missing");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let rows = [worker("w1", Some(10), Some(false))];
        store.record("w", 1000, [Some(&rows), None]).unwrap();
        // Authoritative empty collective, then a failed/missing collective.
        store.record("w", 2000, [Some(&[]), None]).unwrap();
        store.record("w", 3000, [None, Some(&[])]).unwrap();

        assert_eq!(
            store
                .samples("w", Mode::Collective, "w1", 1000, 3000)
                .unwrap(),
            vec![
                Sample {
                    ts: 1000,
                    rate: Some(10),
                    offline: Some(false)
                },
                Sample {
                    ts: 2000,
                    rate: None,
                    offline: None
                },
                Sample {
                    ts: 3000,
                    rate: None,
                    offline: None
                },
            ]
        );
    }

    #[test]
    fn gaps_between_observations_cover_omitted_ticks() {
        let db = TempDb::new("gaps");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let first = [worker("w1", Some(1), Some(false))];
        store.record("w", 1000, [Some(&first), None]).unwrap();
        // w1 omitted from the middle poll.
        let middle = [worker("w2", Some(2), Some(false))];
        store.record("w", 2000, [Some(&middle), None]).unwrap();
        let last = [
            worker("w1", Some(3), Some(false)),
            worker("w2", Some(4), Some(false)),
        ];
        store.record("w", 3000, [Some(&last), None]).unwrap();

        assert_eq!(
            store
                .samples("w", Mode::Collective, "w1", 1000, 3000)
                .unwrap(),
            vec![
                Sample {
                    ts: 1000,
                    rate: Some(1),
                    offline: Some(false)
                },
                Sample {
                    ts: 2000,
                    rate: None,
                    offline: None
                },
                Sample {
                    ts: 3000,
                    rate: Some(3),
                    offline: Some(false)
                },
            ]
        );
    }

    #[test]
    fn retry_of_same_timestamp_is_idempotent() {
        let db = TempDb::new("retry");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let first = [worker("w1", Some(10), Some(false))];
        store.record("w", 1000, [Some(&first), None]).unwrap();

        // A conflicting retry at the same timestamp must not append w2 nor
        // overwrite w1.
        let retry = [worker("w2", Some(99), Some(true))];
        store.record("w", 1000, [Some(&retry), None]).unwrap();

        assert_eq!(store.names("w", Mode::Collective).unwrap(), vec!["w1"]);
        assert_eq!(
            store
                .samples("w", Mode::Collective, "w1", 1000, 1000)
                .unwrap(),
            vec![Sample {
                ts: 1000,
                rate: Some(10),
                offline: Some(false)
            }]
        );
        assert!(
            store
                .samples("w", Mode::Collective, "w2", 1000, 1000)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn full_u64_rate_round_trips() {
        let db = TempDb::new("u64");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let rows = [worker("w1", Some(u64::MAX), Some(false))];
        store.record("w", 1000, [Some(&rows), None]).unwrap();

        assert_eq!(
            store
                .samples("w", Mode::Collective, "w1", 1000, 1000)
                .unwrap(),
            vec![Sample {
                ts: 1000,
                rate: Some(u64::MAX),
                offline: Some(false)
            }]
        );
    }

    #[test]
    fn zero_and_unknown_are_independent() {
        let db = TempDb::new("zero-unknown");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let rows = [
            worker("zero", Some(0), Some(false)),
            worker("unknown", None, None),
        ];
        store.record("w", 1000, [Some(&rows), None]).unwrap();

        assert_eq!(
            store
                .samples("w", Mode::Collective, "zero", 1000, 1000)
                .unwrap(),
            vec![Sample {
                ts: 1000,
                rate: Some(0),
                offline: Some(false)
            }]
        );
        assert_eq!(
            store
                .samples("w", Mode::Collective, "unknown", 1000, 1000)
                .unwrap(),
            vec![Sample {
                ts: 1000,
                rate: None,
                offline: None
            }]
        );
    }

    #[test]
    fn no_observations_in_window_returns_empty() {
        let db = TempDb::new("empty-window");
        let mut store = HistoryStore::open(db.path()).unwrap();

        let rows = [worker("w1", Some(10), None)];
        store.record("w", 1000, [Some(&rows), None]).unwrap();

        assert!(
            store
                .samples("w", Mode::Collective, "nope", 0, 5000)
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .samples("w", Mode::Collective, "w1", 0, 999)
                .unwrap()
                .is_empty()
        );
    }
}
