use std::borrow::Cow;

use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::{Mode, demo::RecordedWorker};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Range {
    #[default]
    Day,
    Week,
    Month,
}

impl Range {
    pub(crate) const ALL: [Self; 3] = [Self::Day, Self::Week, Self::Month];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Day => "24h",
            Self::Week => "7d",
            Self::Month => "30d",
        }
    }

    pub(crate) fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Day, true) | (Self::Month, false) => Self::Week,
            (Self::Week, true) => Self::Month,
            (Self::Week, false) => Self::Day,
            _ => self,
        }
    }

    pub(super) fn duration(self) -> u64 {
        let days = match self {
            Self::Day => 1,
            Self::Week => 7,
            Self::Month => 30,
        };
        days * 86_400_000
    }

    pub(super) fn wallet_spacing(self) -> u64 {
        match self {
            Self::Day => 30_000,
            Self::Week => 600_000,
            Self::Month => 1_800_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sample {
    pub(crate) ts: u64,
    pub(crate) rate: Option<u64>,
    pub(crate) offline: Option<bool>,
}

pub(crate) struct Series<'a> {
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) gap_after: u64,
    pub(crate) points: Cow<'a, [Sample]>,
}

impl<'a> Series<'a> {
    pub(crate) fn worker(
        record: Option<&RecordedWorker>,
        end: u64,
        range: Range,
        step_ms: u64,
    ) -> Self {
        let points = record
            .into_iter()
            .flat_map(|record| &record.observations)
            .map(|item| Sample {
                ts: item.at_ms,
                rate: item.worker.stats.rate,
                offline: item.worker.offline,
            })
            .collect();

        Self {
            start: end.saturating_sub(range.duration()),
            end,
            gap_after: step_ms,
            points: Cow::Owned(points),
        }
    }

    pub(crate) fn visible(&self) -> &[Sample] {
        let start = self.points.partition_point(|point| point.ts < self.start);
        let stop = self.points.partition_point(|point| point.ts <= self.end);
        &self.points[start..stop]
    }

    pub(crate) fn select(&self, target: Option<u64>) -> Option<Sample> {
        let mut points = self.visible().iter().filter(|point| point.rate.is_some());
        match target {
            Some(ts) => points.min_by_key(|point| point.ts.abs_diff(ts)).copied(),
            None => points.next_back().copied(),
        }
    }

    pub(crate) fn adjacent(&self, current: u64, forward: bool) -> Option<Sample> {
        let mut points = self.visible().iter().filter(|point| point.rate.is_some());
        if forward {
            points.find(|point| point.ts > current).copied()
        } else {
            points.rev().find(|point| point.ts < current).copied()
        }
    }
}

#[derive(Deserialize)]
struct ProviderCharts {
    captured_at: DateTime<Utc>,
    day: Vec<(u64, Option<u64>, Option<u64>)>,
    week: Vec<(u64, Option<u64>, Option<u64>)>,
    month: Vec<(u64, Option<u64>, Option<u64>)>,
}

type ModeSeries = [Vec<Sample>; 2];

pub(super) struct WalletCharts {
    pub(super) capture_label: String,
    ranges: [WalletChart; 3],
}

impl WalletCharts {
    pub(super) fn load() -> serde_json::Result<Self> {
        let source: ProviderCharts =
            serde_json::from_str(include_str!("fixtures/hashvault-charts.json"))?;
        let captured_at_ms =
            u64::try_from(source.captured_at.timestamp_millis()).unwrap_or_default();
        Ok(Self {
            capture_label: source.captured_at.format("%d %b %H:%M UTC").to_string(),
            ranges: [source.day, source.week, source.month]
                .map(|rows| WalletChart::new(rows, captured_at_ms)),
        })
    }

    pub(super) fn series(&self, mode: Mode, range: Range) -> Series<'_> {
        self.ranges[range as usize].series(mode, range)
    }
}

pub(super) struct WalletChart {
    pub(super) captured_at_ms: u64,
    points: ModeSeries,
}

impl WalletChart {
    pub(super) fn new(mut rows: Vec<(u64, Option<u64>, Option<u64>)>, captured_at_ms: u64) -> Self {
        rows.retain(|(ts, _, _)| *ts <= captured_at_ms);
        rows.sort_by_key(|(ts, _, _)| *ts);
        rows.dedup_by_key(|(ts, _, _)| *ts);
        let points = Mode::ALL.map(|mode| {
            rows.iter()
                .map(|&(ts, collective, solo)| Sample {
                    ts,
                    rate: if mode == Mode::Collective {
                        collective
                    } else {
                        solo
                    },
                    offline: None,
                })
                .collect()
        });
        Self {
            captured_at_ms,
            points,
        }
    }

    pub(super) fn series(&self, mode: Mode, range: Range) -> Series<'_> {
        let points = &self.points[mode.index()];
        let end = self.captured_at_ms;
        let nominal_start = end.saturating_sub(range.duration());
        // Include the provider's first bucket and the unobserved tail up to capture time.
        let start = points
            .first()
            .map_or(nominal_start, |point| point.ts.min(nominal_start));
        Series {
            start,
            end,
            gap_after: range.wallet_spacing(),
            points: Cow::Borrowed(points),
        }
    }
}

pub(crate) fn utc(ts: u64, format: &str) -> String {
    i64::try_from(ts)
        .ok()
        .and_then(DateTime::<Utc>::from_timestamp_millis)
        .map_or_else(|| "—".into(), |date| date.format(format).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captured_ranges_keep_both_modes_and_provider_zeroes() {
        let charts = WalletCharts::load().unwrap();
        for (range, count) in [
            (Range::Day, 2880),
            (Range::Week, 1009),
            (Range::Month, 1441),
        ] {
            let collective = charts.series(Mode::Collective, range);
            let solo = charts.series(Mode::Solo, range);
            assert_eq!(collective.points.len(), count);
            assert_eq!(solo.points.len(), count);
            assert_eq!(collective.visible().len(), count);
            assert_eq!(solo.visible().len(), count);
            assert_eq!(collective.end, solo.end);
            assert!(collective.visible().last().unwrap().ts < collective.end);
            assert!(solo.visible().iter().any(|point| point.rate == Some(0)));
            assert!(
                collective
                    .visible()
                    .windows(2)
                    .all(|pair| pair[0].ts < pair[1].ts)
            );
        }
    }
}
