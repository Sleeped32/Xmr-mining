use std::{
    borrow::Cow,
    env, fs, io,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use super::{
    Mode, Range, Revenue, Sample, Series, Stats,
    api::{self, HashVault, Point, Snapshot},
    demo::Roster,
    history::{WalletChart, utc},
    store::HistoryStore,
};

const POLL_INTERVAL: Duration = Duration::from_secs(30);
const MANUAL_MINIMUM: Duration = Duration::from_secs(5);

pub(crate) struct LiveConfig {
    wallet: String,
    path: PathBuf,
}

impl LiveConfig {
    pub(crate) fn from_env() -> io::Result<Option<Self>> {
        let Some(raw) = env::var_os("HASHVAULT_WALLET") else {
            return Ok(None);
        };
        let wallet = raw.to_str().unwrap_or_default().trim();
        if !valid_wallet(wallet) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid Monero wallet in HASHVAULT_WALLET",
            ));
        }
        let path = if let Some(path) =
            env::var_os("HASHVAULT_HISTORY_DB").filter(|path| !path.is_empty())
        {
            PathBuf::from(path)
        } else {
            let data_home = env::var_os("XDG_DATA_HOME")
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
                .or_else(|| {
                    env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
                })
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::NotFound,
                        "Set HASHVAULT_HISTORY_DB to a local SQLite path",
                    )
                })?;
            data_home.join("hashvault-tui/history.sqlite3")
        };
        Ok(Some(Self {
            wallet: wallet.to_owned(),
            path,
        }))
    }
}

fn valid_wallet(wallet: &str) -> bool {
    const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    matches!(wallet.len(), 95 | 106)
        && wallet.starts_with(['4', '8'])
        && wallet.bytes().all(|byte| BASE58.contains(&byte))
}

enum Job {
    Snapshot,
    Chart(Range),
}

enum Update {
    Snapshot(u64, Result<Box<Snapshot>, api::Error>),
    Chart(Range, u64, Result<Vec<Point>, api::Error>),
}

struct WorkerWindow {
    key: (Mode, Range, String),
    end: u64,
    samples: Vec<Sample>,
}

pub(crate) struct Live {
    wallet: String,
    store: HistoryStore,
    rosters: [Roster; 2],
    stats: [Stats; 2],
    revenue: Revenue,
    names: [Vec<String>; 2],
    charts: [Option<WalletChart>; 3],
    chart_failed: [bool; 3],
    worker: Option<WorkerWindow>,
    jobs: Sender<Job>,
    updates: Receiver<Update>,
    busy: bool,
    next_snapshot: Instant,
    last_request: Option<Instant>,
    next_chart: [Instant; 3],
    last_poll: Option<u64>,
    provider_status: String,
    write_failed: bool,
    read_failed: bool,
}

impl Live {
    pub(super) fn open(config: LiveConfig) -> io::Result<Self> {
        Self::start(config.wallet, &config.path, HashVault::new())
    }

    pub(crate) fn wallet(&self) -> &str {
        &self.wallet
    }

    fn start(wallet: String, path: &Path, client: HashVault) -> io::Result<Self> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(parent)?;
        }
        let store = HistoryStore::open(path).map_err(io::Error::other)?;
        let names = load_names(&store, &wallet).map_err(io::Error::other)?;
        let (jobs, commands) = mpsc::channel();
        let (results, updates) = mpsc::channel();
        let request_wallet = wallet.clone();
        thread::Builder::new()
            .name("hashvault-http".into())
            .spawn(move || {
                while let Ok(job) = commands.recv() {
                    let update = match job {
                        Job::Snapshot => {
                            let result = client.snapshot(&request_wallet).map(Box::new);
                            Update::Snapshot(now_ms(), result)
                        }
                        Job::Chart(range) => {
                            let result = client.chart(&request_wallet, range);
                            Update::Chart(range, now_ms(), result)
                        }
                    };
                    if results.send(update).is_err() {
                        break;
                    }
                }
            })?;
        let now = Instant::now();
        Ok(Self {
            wallet,
            store,
            names,
            jobs,
            updates,
            rosters: Default::default(),
            stats: Default::default(),
            revenue: Revenue::default(),
            charts: Default::default(),
            chart_failed: [false; 3],
            worker: None,
            busy: false,
            next_snapshot: now,
            last_request: None,
            next_chart: [now; 3],
            last_poll: None,
            provider_status: "Awaiting HashVault".into(),
            write_failed: false,
            read_failed: false,
        })
    }

    pub(super) fn tick(&mut self, chart: Option<Range>) -> bool {
        let changed = match self.updates.try_recv() {
            Ok(update) => {
                self.busy = false;
                self.apply(update);
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                if self.provider_status == "HashVault collector stopped" {
                    return false;
                }
                self.apply_snapshot(now_ms(), Err(api::Error::Transport));
                self.provider_status = "HashVault collector stopped".into();
                return true;
            }
        };
        if self.busy {
            return changed;
        }

        let now = Instant::now();
        let job = if now >= self.next_snapshot {
            self.last_request = Some(now);
            self.next_snapshot = now + POLL_INTERVAL;
            Some(Job::Snapshot)
        } else if let Some(range) = chart.filter(|range| now >= self.next_chart[*range as usize]) {
            self.next_chart[range as usize] = now + Duration::from_millis(range.wallet_spacing());
            Some(Job::Chart(range))
        } else {
            None
        };
        if let Some(job) = job {
            self.busy = self.jobs.send(job).is_ok();
        }
        changed
    }

    pub(super) fn refresh(&mut self) {
        // Repeated key presses cannot schedule overlapping requests or hammer the provider.
        self.next_snapshot = self
            .last_request
            .map_or_else(Instant::now, |at| at + MANUAL_MINIMUM);
        self.provider_status = "HashVault refresh requested".into();
    }

    fn apply(&mut self, update: Update) {
        match update {
            Update::Snapshot(at, result) => self.apply_snapshot(at, result),
            Update::Chart(range, at, result) => {
                let index = range as usize;
                self.chart_failed[index] = result.is_err();
                if let Ok(points) = result {
                    let rows = points
                        .into_iter()
                        .map(|point| (point.ts, point.ch, point.sh))
                        .collect();
                    self.charts[index] = Some(WalletChart::new(rows, at));
                }
            }
        }
    }

    fn apply_snapshot(&mut self, at: u64, result: Result<Box<Snapshot>, api::Error>) {
        let at = self
            .last_poll
            .map_or(at, |previous| at.max(previous.saturating_add(1)));
        self.last_poll = Some(at);
        let mut rows = [None, None];
        match result {
            Ok(snapshot) => {
                let is_partial = snapshot.rosters.iter().any(Option::is_none)
                    || snapshot.stats.iter().any(Option::is_none)
                    || snapshot.revenue.is_none();
                self.provider_status = if is_partial {
                    "Partial HashVault response".into()
                } else {
                    format!("HashVault refreshed · {}", utc(at, "%H:%M UTC"))
                };
                for (current, update) in self.stats.iter_mut().zip(snapshot.stats) {
                    if let Some(update) = update {
                        *current = update;
                    }
                }
                if let Some(revenue) = snapshot.revenue {
                    self.revenue = revenue;
                }
                rows = snapshot.rosters;
            }
            Err(error) => self.provider_status = error.to_string(),
        }
        self.write_failed = self
            .store
            .record(&self.wallet, at, [rows[0].as_deref(), rows[1].as_deref()])
            .is_err();
        if !self.write_failed {
            match load_names(&self.store, &self.wallet) {
                Ok(names) => self.names = names,
                Err(_) => self.write_failed = true,
            }
        }
        for (roster, update) in self.rosters.iter_mut().zip(rows) {
            roster.apply_live(update, at);
        }
        self.worker = None;
    }

    pub(super) fn status(&self) -> String {
        if self.write_failed {
            return "SQLite history write failed".into();
        }
        if self.read_failed {
            return "SQLite history read failed".into();
        }
        self.provider_status.clone()
    }

    pub(super) fn roster(&self, mode: Mode) -> &Roster {
        &self.rosters[mode.index()]
    }
    pub(super) fn names(&self, mode: Mode) -> &[String] {
        &self.names[mode.index()]
    }
    pub(super) fn stats(&self, mode: Mode) -> &Stats {
        &self.stats[mode.index()]
    }
    pub(super) fn revenue(&self) -> &Revenue {
        &self.revenue
    }

    pub(super) fn chart_label(&self, range: Range) -> String {
        let i = range as usize;
        match (&self.charts[i], self.chart_failed[i]) {
            (Some(chart), true) => {
                format!("Stale · {}", utc(chart.captured_at_ms, "%d %b %H:%M UTC"))
            }
            (Some(chart), false) => format!(
                "HashVault · {}",
                utc(chart.captured_at_ms, "%d %b %H:%M UTC")
            ),
            (None, true) => "HashVault chart unavailable".into(),
            (None, false) => "Awaiting HashVault chart".into(),
        }
    }

    pub(super) fn wallet_chart(&self, mode: Mode, range: Range) -> Series<'_> {
        self.charts[range as usize]
            .as_ref()
            .map_or_else(|| empty_series(range), |chart| chart.series(mode, range))
    }

    pub(super) fn prepare_worker_chart(&mut self, mode: Mode, range: Range, name: &str) {
        if self.worker.as_ref().is_some_and(|window| {
            window.key.0 == mode && window.key.1 == range && window.key.2 == name
        }) {
            return;
        }
        let end = now_ms().max(self.last_poll.unwrap_or_default());
        let result = self.store.samples(
            &self.wallet,
            mode,
            name,
            end.saturating_sub(range.duration()),
            end,
        );
        self.read_failed = result.is_err();
        self.worker = Some(WorkerWindow {
            key: (mode, range, name.to_owned()),
            end,
            samples: result.unwrap_or_default(),
        });
    }

    pub(super) fn worker_chart(&self, mode: Mode, range: Range, name: Option<&str>) -> Series<'_> {
        let Some(window) = self.worker.as_ref().filter(|window| {
            window.key.0 == mode && window.key.1 == range && Some(window.key.2.as_str()) == name
        }) else {
            return empty_series(range);
        };
        Series {
            start: window.end.saturating_sub(range.duration()),
            end: window.end,
            gap_after: 45_000,
            points: Cow::Borrowed(&window.samples),
        }
    }
}

fn load_names(store: &HistoryStore, wallet: &str) -> rusqlite::Result<[Vec<String>; 2]> {
    Ok([
        store.names(wallet, Mode::Collective)?,
        store.names(wallet, Mode::Solo)?,
    ])
}

pub(super) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default()
}

fn empty_series(range: Range) -> Series<'static> {
    let end = now_ms();
    Series {
        start: end.saturating_sub(range.duration()),
        end,
        gap_after: range.wallet_spacing(),
        points: Cow::Borrowed(&[]),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::{
        app::{App, HistoryScope, Route},
        data::DashboardData,
        ui::{self, charts::CellStyle, layout::Profile},
    };

    #[test]
    fn offline_omission_and_restart_through_http_sqlite_and_display() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let service = thread::spawn(move || {
            let mut polls = [
                r#"{"collectiveWorkers":[{"name":"rig-old","hashRate":950,"offline":true},{"name":"rig-stay","hashRate":1300,"offline":false}],"soloWorkers":[]}"#,
                r#"{"collectiveWorkers":[{"name":"rig-stay"},{}],"soloWorkers":[]}"#,
                r#"{"collectiveWorkers":[{"name":"rig-stay","hashRate":1300,"offline":false}],"soloWorkers":[]}"#,
                r#"{"collectiveWorkers":[],"soloWorkers":[]}"#,
            ].into_iter();
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = String::new();
                {
                    let mut headers = BufReader::new(&mut stream);
                    headers.read_line(&mut request).unwrap();
                    loop {
                        let mut line = String::new();
                        if headers.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                            break;
                        }
                    }
                }
                assert!(request.starts_with("GET /wallet/fixture-wallet/stats?"));
                let (body, done) = if request.contains("workers=true&chart=false") {
                    let body = polls.next().expect("four wallet polls expected");
                    (body, polls.len() == 0)
                } else {
                    assert!(request.contains("poolType=false"));
                    (r#"{"chart":[]}"#, false)
                };
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
                if done {
                    break;
                }
            }
        });
        let root = env::temp_dir().join(format!(
            "hashvault-live-{}-{}",
            std::process::id(),
            now_ms()
        ));
        let db = root.join("history.sqlite3");
        let mut app = test_app(&db, &url);

        advance_poll(&mut app);
        let screen = render(&app);
        assert!(
            screen.contains("rig-old")
                && screen.contains("○ Offline")
                && screen.contains("950 H/s")
        );

        advance_poll(&mut app);
        let screen = render(&app);
        assert!(screen.contains("STALE") && screen.contains("rig-old"));

        advance_poll(&mut app);
        let screen = render(&app);
        assert!(screen.contains("rig-stay") && !screen.contains("rig-old"));
        press(&mut app, KeyCode::Char('3'));
        press(&mut app, KeyCode::Char('v'));
        assert!(render(&app).contains("No longer reported"));
        press(&mut app, KeyCode::Enter);
        app.prepare_worker_chart();
        let (_, sample) = app.chart(HistoryScope::Worker);
        let sample = sample.unwrap();
        assert_eq!((sample.rate, sample.offline), (Some(950), Some(true)));
        assert!(render(&app).contains("0.95 kH/s  Offline"));

        press(&mut app, KeyCode::Char('1'));
        advance_poll(&mut app);
        let screen = render(&app);
        assert!(screen.contains("No collective workers reported") && !screen.contains("rig-stay"));
        service.join().unwrap();
        drop(app);

        let mut reopened = test_app(&db, &url);
        assert!(!render(&reopened).contains("rig-old"));
        press(&mut reopened, KeyCode::Char('3'));
        press(&mut reopened, KeyCode::Char('v'));
        press(&mut reopened, KeyCode::Enter);
        reopened.prepare_worker_chart();
        let (_, restored) = reopened.chart(HistoryScope::Worker);
        assert_eq!(restored, Some(sample));
        assert!(render(&reopened).contains("0.95 kH/s  Offline"));
        drop(reopened);
        fs::remove_dir_all(root).unwrap();
    }

    fn test_app(db: &Path, url: &str) -> App {
        let live = Live::start(
            "fixture-wallet".into(),
            db,
            HashVault::at_base(url.to_owned()),
        )
        .unwrap();
        App::new(DashboardData::Live(Box::new(live)))
    }

    fn advance_poll(app: &mut App) {
        let last = if let DashboardData::Live(live) = &mut app.data {
            live.next_snapshot = Instant::now();
            live.last_poll
        } else {
            unreachable!()
        };
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            app.tick();
            if matches!(&app.data, DashboardData::Live(live) if live.last_poll != last) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("local HTTP poll did not return");
    }

    fn press(app: &mut App, code: KeyCode) {
        app.handle_key(KeyEvent::from(code), Profile::Wide);
    }

    fn render(app: &App) -> String {
        let mut terminal = Terminal::new(TestBackend::new(144, 40)).unwrap();
        terminal
            .draw(|frame| {
                ui::render(frame, app, Profile::Wide, CellStyle::Braille);
            })
            .unwrap();
        assert!(matches!(app.route, Route::Overview | Route::History));
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }
}
