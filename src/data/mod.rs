mod demo;
mod history;
mod store;

pub(crate) use history::{Range, Sample, Series, utc};

pub(crate) use demo::{Demo, RosterState};
pub(crate) use store::HistoryStore;

use serde::Deserialize;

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

#[derive(Clone, Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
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
