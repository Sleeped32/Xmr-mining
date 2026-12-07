use serde::Deserialize;

use super::{Mode, Range, Revenue, Series, Stats, Worker, history::WalletCharts};

const STALE_AFTER_MS: u64 = 60_000;
const STEP_MS: u64 = 30_000;
const FIXTURE: &str = include_str!("fixtures/hashvault-wallet.json");

#[derive(Deserialize)]
struct Capture {
    captured_at_ms: u64,
    capture_label: String,
    collective: Stats,
    solo: Stats,
    revenue: Revenue,
    #[serde(rename = "collectiveWorkers")]
    collective_workers: Option<Vec<Worker>>,
    #[serde(rename = "soloWorkers")]
    solo_workers: Option<Vec<Worker>>,
}

impl Capture {
    fn roster(&self, mode: Mode) -> Option<Vec<Worker>> {
        match mode {
            Mode::Collective => self.collective_workers.clone(),
            Mode::Solo => self.solo_workers.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RosterState {
    Fresh,
    Stale,
    Unavailable,
}

#[derive(Debug)]
pub(crate) struct Observation {
    pub(crate) at_ms: u64,
    pub(crate) worker: Worker,
}

#[derive(Debug)]
pub(crate) struct RecordedWorker {
    pub(crate) name: String,
    pub(crate) observations: Vec<Observation>,
}

#[derive(Default)]
pub(crate) struct Roster {
    reported: Option<Vec<Worker>>,
    received_ms: Option<u64>,
    attempted_ms: Option<u64>,
    failed: bool,
    pub(crate) records: Vec<RecordedWorker>,
}

impl Roster {
    fn apply(&mut self, rows: Option<Vec<Worker>>, at_ms: u64) {
        self.apply_snapshot(rows, at_ms, true);
    }

    pub(super) fn apply_live(&mut self, rows: Option<Vec<Worker>>, at_ms: u64) {
        self.apply_snapshot(rows, at_ms, false);
    }

    fn apply_snapshot(&mut self, rows: Option<Vec<Worker>>, at_ms: u64, keep_demo_history: bool) {
        if self.attempted_ms.is_some_and(|previous| at_ms <= previous) {
            return;
        }
        self.attempted_ms = Some(at_ms);
        let Some(mut rows) = rows else {
            self.failed = true;
            return;
        };
        rows.sort_by_cached_key(|worker| {
            let priority = match worker.offline {
                Some(true) => 0,
                None => 1,
                Some(false) => 2,
            };
            (priority, worker.name.to_ascii_lowercase())
        });
        for worker in rows.iter().filter(|_| keep_demo_history) {
            let observation = Observation {
                at_ms,
                worker: worker.clone(),
            };
            if let Some(record) = self
                .records
                .iter_mut()
                .find(|record| record.name == worker.name)
            {
                record.observations.push(observation);
            } else {
                self.records.push(RecordedWorker {
                    name: worker.name.clone(),
                    observations: vec![observation],
                });
            }
        }
        if keep_demo_history {
            self.records.sort_by(|a, b| a.name.cmp(&b.name));
        }
        self.reported = Some(rows);
        self.received_ms = Some(at_ms);
        self.failed = false;
    }

    pub(crate) fn rows(&self) -> &[Worker] {
        self.reported.as_deref().unwrap_or_default()
    }

    pub(crate) fn state(&self, now_ms: u64) -> RosterState {
        match self.received_ms {
            None => RosterState::Unavailable,
            Some(received) if self.failed || now_ms.saturating_sub(received) >= STALE_AFTER_MS => {
                RosterState::Stale
            }
            Some(_) => RosterState::Fresh,
        }
    }

    pub(crate) fn last_complete(&self) -> Option<u64> {
        self.received_ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Capture,
    Offline,
    Failed,
    Omitted,
    Empty,
    Returned,
    Unavailable,
    Dense,
}

impl Scene {
    fn next(self) -> Self {
        match self {
            Self::Capture => Self::Offline,
            Self::Offline => Self::Failed,
            Self::Failed => Self::Omitted,
            Self::Omitted => Self::Empty,
            Self::Empty => Self::Returned,
            Self::Returned => Self::Unavailable,
            Self::Unavailable => Self::Dense,
            Self::Dense => Self::Capture,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Capture => "API capture",
            Self::Offline => "Reported offline",
            Self::Failed => "Refresh failed",
            Self::Omitted => "Worker omitted",
            Self::Empty => "Complete empty roster",
            Self::Returned => "Worker returned",
            Self::Unavailable => "Roster unavailable",
            Self::Dense => "Long roster",
        }
    }
}

pub(crate) struct Demo {
    capture: Capture,
    wallet_charts: WalletCharts,
    now_ms: u64,
    scene: Scene,
    rosters: [Roster; 2],
    before_first_response: Roster,
}

impl Demo {
    pub(crate) fn load() -> serde_json::Result<Self> {
        let capture = serde_json::from_str(FIXTURE)?;
        let mut demo = Self {
            capture,
            wallet_charts: WalletCharts::load()?,
            now_ms: 0,
            scene: Scene::Capture,
            rosters: std::array::from_fn(|_| Roster::default()),
            before_first_response: Roster::default(),
        };
        demo.reset();
        Ok(demo)
    }

    pub(crate) fn reset(&mut self) {
        self.scene = Scene::Capture;
        self.now_ms = self.capture.captured_at_ms;
        self.rosters = std::array::from_fn(|_| Roster::default());
        for mode in Mode::ALL {
            self.rosters[mode.index()].apply(self.capture.roster(mode), self.now_ms);
        }
    }

    pub(crate) fn next(&mut self) {
        self.scene = self.scene.next();
        if self.scene == Scene::Capture {
            self.reset();
            return;
        }
        self.now_ms = self.now_ms.saturating_add(STEP_MS);
        let roster = &mut self.rosters[Mode::Collective.index()];
        let mut rows = self.capture.collective_workers.clone().unwrap_or_default();
        match self.scene {
            Scene::Offline => {
                if let Some(worker) = rows.first_mut() {
                    worker.offline = Some(true);
                    worker.active_miners = Some(0);
                }
            }
            Scene::Failed => {
                roster.apply(None, self.now_ms);
                self.rosters[Mode::Solo.index()].apply(None, self.now_ms);
                return;
            }
            Scene::Omitted => {
                if !rows.is_empty() {
                    rows.remove(0);
                }
            }
            Scene::Empty => rows.clear(),
            // This is a separate cold-start view. The ongoing replay's roster is untouched.
            Scene::Unavailable => return,
            Scene::Dense => {
                if let Some(example) = rows.first().cloned() {
                    for number in 1..=25 {
                        let mut worker = example.clone();
                        worker.name = format!("demo-{number:02}-auxiliary-render-room-worker");
                        worker.offline = match number {
                            1 => Some(true),
                            2 => None,
                            _ => Some(false),
                        };
                        if worker.offline.is_none() {
                            worker.stats.avg_1h = None;
                            worker.stats.last_share = None;
                        }
                        rows.push(worker);
                    }
                }
            }
            Scene::Returned | Scene::Capture => {}
        }
        roster.apply(Some(rows), self.now_ms);
        self.rosters[Mode::Solo.index()].apply(self.capture.roster(Mode::Solo), self.now_ms);
    }

    pub(crate) fn wallet_chart(&self, mode: Mode, range: Range) -> Series<'_> {
        self.wallet_charts.series(mode, range)
    }

    pub(crate) fn chart_capture_label(&self) -> &str {
        &self.wallet_charts.capture_label
    }

    pub(crate) fn worker_chart(&self, mode: Mode, range: Range, name: Option<&str>) -> Series<'_> {
        let record = name.and_then(|name| self.records(mode).iter().find(|row| row.name == name));
        Series::worker(record, self.now_ms, range, STEP_MS)
    }

    pub(crate) fn records(&self, mode: Mode) -> &[RecordedWorker] {
        &self.rosters[mode.index()].records
    }

    pub(crate) fn roster(&self, mode: Mode) -> &Roster {
        if self.awaiting_first_response() {
            &self.before_first_response
        } else {
            &self.rosters[mode.index()]
        }
    }

    pub(crate) fn stats(&self, mode: Mode) -> &Stats {
        match mode {
            Mode::Collective => &self.capture.collective,
            Mode::Solo => &self.capture.solo,
        }
    }

    pub(crate) fn revenue(&self) -> &Revenue {
        &self.capture.revenue
    }

    pub(crate) fn now_ms(&self) -> u64 {
        self.now_ms
    }

    pub(crate) fn capture_label(&self) -> &str {
        &self.capture.capture_label
    }

    pub(crate) fn scene_label(&self) -> &'static str {
        self.scene.title()
    }

    pub(crate) fn awaiting_first_response(&self) -> bool {
        self.scene == Scene::Unavailable
    }

    pub(crate) fn replaying(&self) -> bool {
        self.scene != Scene::Capture
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_retains_real_rates_and_distinguishes_empty_solo() {
        let demo = Demo::load().unwrap();
        assert_eq!(demo.stats(Mode::Collective).rate, Some(10_075));
        assert_eq!(demo.stats(Mode::Collective).avg_3h, Some(9_604));
        assert_eq!(demo.roster(Mode::Collective).rows().len(), 2);
        assert_eq!(demo.stats(Mode::Solo).rate, Some(0));
        assert_eq!(
            demo.roster(Mode::Solo).state(demo.now_ms),
            RosterState::Fresh
        );
        assert!(demo.roster(Mode::Solo).rows().is_empty());
    }

    #[test]
    fn replay_keeps_offline_then_omits_without_deleting_history() {
        let mut demo = Demo::load().unwrap();
        demo.next();
        let row = &demo.roster(Mode::Collective).rows()[0];
        assert_eq!(row.name, "worker-01");
        assert_eq!(row.offline, Some(true));
        assert_eq!(row.stats.rate, Some(5_950));
        demo.next();
        assert_eq!(
            demo.roster(Mode::Collective).state(demo.now_ms),
            RosterState::Stale
        );
        assert_eq!(demo.roster(Mode::Collective).rows().len(), 2);
        demo.next();
        let roster = demo.roster(Mode::Collective);
        assert_eq!(roster.rows().len(), 1);
        assert_eq!(roster.records[0].observations.len(), 2);
        demo.next();
        assert!(demo.roster(Mode::Collective).rows().is_empty());
        assert_eq!(
            demo.roster(Mode::Collective).state(demo.now_ms),
            RosterState::Fresh
        );
        demo.next();
        assert_eq!(
            demo.roster(Mode::Collective).records[0].observations.len(),
            3
        );
        demo.next();
        assert_eq!(
            demo.roster(Mode::Collective).state(demo.now_ms),
            RosterState::Unavailable
        );
    }

    #[test]
    fn cold_start_view_preserves_the_playback_archive() {
        let mut demo = Demo::load().unwrap();
        while demo.scene != Scene::Returned {
            demo.next();
        }
        let before = demo.roster(Mode::Collective).records[0].observations.len();
        demo.next();
        assert_eq!(
            demo.roster(Mode::Collective).state(demo.now_ms),
            RosterState::Unavailable
        );
        assert!(demo.roster(Mode::Collective).records.is_empty());
        assert_eq!(
            demo.rosters[Mode::Collective.index()].records[0]
                .observations
                .len(),
            before
        );
        demo.next();
        assert_eq!(demo.roster(Mode::Collective).rows().len(), 27);
        let worker = demo
            .roster(Mode::Collective)
            .records
            .iter()
            .find(|row| row.name == "worker-01")
            .unwrap();
        assert_eq!(worker.observations.len(), before + 1);
    }

    #[test]
    fn absent_or_out_of_order_updates_leave_the_last_complete_roster() {
        let demo = Demo::load().unwrap();
        let mut roster = Roster::default();
        roster.apply(demo.capture.roster(Mode::Collective), 100);
        roster.apply(Some(Vec::new()), 99);
        assert_eq!(roster.rows().len(), 2);
        assert_eq!(roster.state(100 + STALE_AFTER_MS - 1), RosterState::Fresh);
        assert_eq!(roster.state(100 + STALE_AFTER_MS), RosterState::Stale);
        roster.apply(None, 105);
        roster.apply(Some(Vec::new()), 102);
        assert_eq!(roster.state(106), RosterState::Stale);
        assert_eq!(roster.last_complete(), Some(100));
        assert_eq!(roster.rows().len(), 2);
        roster.apply(Some(Vec::new()), 106);
        assert_eq!(roster.state(106), RosterState::Fresh);
        assert!(roster.rows().is_empty());
        assert_eq!(roster.records.len(), 2);
    }
}
