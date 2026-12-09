mod api;
mod demo;
pub(crate) mod export;
mod history;
mod live;
mod store;

pub(crate) use history::{Range, Sample, Series, utc};

pub(crate) use demo::{Demo, RosterState};
pub(crate) use live::LiveConfig;

use serde::Deserialize;

pub(crate) enum DashboardData {
    Demo(Box<Demo>),
    Live(Box<live::Live>),
}

impl From<Demo> for DashboardData {
    fn from(demo: Demo) -> Self {
        Self::Demo(Box::new(demo))
    }
}

impl DashboardData {
    pub(crate) fn load(config: Option<LiveConfig>) -> std::io::Result<Self> {
        if let Some(config) = config {
            Ok(Self::Live(Box::new(live::Live::open(config)?)))
        } else {
            Demo::load().map(Self::from).map_err(std::io::Error::other)
        }
    }

    pub(crate) fn wallet(&self) -> Option<&str> {
        match self {
            Self::Demo(_) => None,
            Self::Live(live) => Some(live.wallet()),
        }
    }

    pub(crate) fn is_live(&self) -> bool {
        matches!(self, Self::Live(_))
    }

    pub(crate) fn live_status(&self) -> Option<String> {
        match self {
            Self::Demo(_) => None,
            Self::Live(live) => Some(live.status()),
        }
    }

    pub(crate) fn tick(&mut self, chart: Option<Range>) -> bool {
        match self {
            Self::Demo(_) => false,
            Self::Live(live) => live.tick(chart),
        }
    }

    pub(crate) fn refresh_or_replay(&mut self, advance: bool) -> bool {
        match self {
            Self::Demo(demo) => {
                if advance {
                    demo.next();
                } else {
                    demo.reset();
                }
                true
            }
            Self::Live(live) if !advance => {
                live.refresh();
                true
            }
            Self::Live(_) => false,
        }
    }

    pub(crate) fn prepare_worker_chart(&mut self, mode: Mode, range: Range, name: &str) {
        if let Self::Live(live) = self {
            live.prepare_worker_chart(mode, range, name);
        }
    }

    pub(crate) fn recorded_names(&self, mode: Mode) -> impl Iterator<Item = &str> {
        let (demo_rows, live_names) = match self {
            Self::Demo(demo) => (Some(demo.records(mode)), None),
            Self::Live(live) => (None, Some(live.names(mode))),
        };
        demo_rows
            .into_iter()
            .flatten()
            .map(|row| row.name.as_str())
            .chain(live_names.into_iter().flatten().map(String::as_str))
    }

    pub(crate) fn wallet_chart(&self, mode: Mode, range: Range) -> Series<'_> {
        match self {
            Self::Demo(demo) => demo.wallet_chart(mode, range),
            Self::Live(live) => live.wallet_chart(mode, range),
        }
    }

    pub(crate) fn worker_chart(&self, mode: Mode, range: Range, name: Option<&str>) -> Series<'_> {
        match self {
            Self::Demo(demo) => demo.worker_chart(mode, range, name),
            Self::Live(live) => live.worker_chart(mode, range, name),
        }
    }

    pub(crate) fn roster(&self, mode: Mode) -> &demo::Roster {
        match self {
            Self::Demo(demo) => demo.roster(mode),
            Self::Live(live) => live.roster(mode),
        }
    }

    pub(crate) fn stats(&self, mode: Mode) -> &Stats {
        match self {
            Self::Demo(demo) => demo.stats(mode),
            Self::Live(live) => live.stats(mode),
        }
    }

    pub(crate) fn revenue(&self) -> &Revenue {
        match self {
            Self::Demo(demo) => demo.revenue(),
            Self::Live(live) => live.revenue(),
        }
    }

    pub(crate) fn now_ms(&self) -> u64 {
        match self {
            Self::Demo(demo) => demo.now_ms(),
            Self::Live(_) => live::now_ms(),
        }
    }

    pub(crate) fn chart_label(&self, range: Range) -> String {
        match self {
            Self::Demo(demo) => format!("HashVault · ends {}", demo.chart_capture_label()),
            Self::Live(live) => live.chart_label(range),
        }
    }

    pub(crate) fn awaiting_first_response(&self) -> bool {
        matches!(self, Self::Demo(demo) if demo.awaiting_first_response())
    }

    pub(crate) fn demo(&self) -> Option<&Demo> {
        match self {
            Self::Demo(demo) => Some(demo),
            Self::Live(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Mode {
    #[default]
    Collective,
    Solo,
}

impl Mode {
    pub(crate) const ALL: [Self; 2] = [Self::Collective, Self::Solo];

    pub(crate) fn index(self) -> usize {
        usize::from(self == Self::Solo)
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Collective => "Collective",
            Self::Solo => "Solo",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Stats {
    #[serde(rename = "hashRate")]
    pub(crate) rate: Option<u64>,
    #[serde(rename = "avg1hashRate")]
    pub(crate) avg_1h: Option<u64>,
    #[serde(rename = "avg3hashRate")]
    pub(crate) avg_3h: Option<u64>,
    #[serde(rename = "avg6hashRate")]
    pub(crate) avg_6h: Option<u64>,
    #[serde(rename = "avg24hashRate")]
    pub(crate) avg_24h: Option<u64>,
    pub(crate) last_share: Option<u64>,
    pub(crate) valid_shares: Option<u64>,
    pub(crate) invalid_shares: Option<u64>,
    pub(crate) stale_shares: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Worker {
    pub(crate) name: String,
    #[serde(flatten)]
    pub(crate) stats: Stats,
    pub(crate) offline: Option<bool>,
    pub(crate) last_heart_beat: Option<u64>,
    pub(crate) active_miners: Option<u64>,
}

impl Worker {
    pub(crate) fn state(&self) -> &'static str {
        match self.offline {
            Some(true) => "Offline",
            Some(false) => "Online",
            None => "Unknown",
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Revenue {
    pub(crate) confirmed_balance: Option<u64>,
    pub(crate) payout_threshold: Option<u64>,
    pub(crate) daily_credited: Option<u64>,
    pub(crate) daily_paid: Option<u64>,
    unconfirmed_balance: Option<ModeAmounts>,
}

#[derive(Debug, Deserialize)]
struct ModeAmounts {
    collective: Option<Total>,
    solo: Option<Total>,
}

#[derive(Debug, Deserialize)]
struct Total {
    total: Option<u64>,
}

impl Revenue {
    pub(crate) fn unconfirmed(&self, mode: Mode) -> Option<u64> {
        let amounts = self.unconfirmed_balance.as_ref()?;
        match mode {
            Mode::Collective => amounts.collective.as_ref()?.total,
            Mode::Solo => amounts.solo.as_ref()?.total,
        }
    }

    pub(crate) fn unconfirmed_total(&self) -> Option<u64> {
        self.unconfirmed(Mode::Collective)?
            .checked_add(self.unconfirmed(Mode::Solo)?)
    }

    /// Payout progress in tenths of a percent, rounded at the display boundary.
    pub(crate) fn payout(&self) -> Option<u128> {
        let threshold = u128::from(self.payout_threshold?);
        let confirmed = u128::from(self.confirmed_balance?);
        (threshold > 0).then(|| (confirmed * 1_000 + threshold / 2) / threshold)
    }
}
