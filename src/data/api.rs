use std::{collections::HashSet, fmt, time::Duration};

use serde::Deserialize;
use serde_json::Value;

use super::{Range, Revenue, Stats, Worker};

const BASE: &str = "https://api.hashvault.pro/v3/monero";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    Http(u16),
    Transport,
    Response,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(status) => write!(f, "HashVault HTTP {status}"),
            Self::Transport => f.write_str("HashVault connection failed"),
            Self::Response => f.write_str("Invalid HashVault response"),
        }
    }
}

pub(super) struct Snapshot {
    pub(super) stats: [Option<Stats>; 2],
    pub(super) revenue: Option<Revenue>,
    pub(super) rosters: [Option<Vec<Worker>>; 2],
}

#[derive(Deserialize)]
pub(super) struct Point {
    pub(super) ts: u64,
    pub(super) ch: Option<u64>,
    pub(super) sh: Option<u64>,
}

pub(super) struct HashVault {
    agent: ureq::Agent,
    base: String,
}

impl HashVault {
    pub(super) fn new() -> Self {
        Self::at_base(BASE.to_owned())
    }

    pub(super) fn at_base(base: String) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(10)))
            .max_redirects(0)
            .http_status_as_error(false);
        #[cfg(test)]
        let config = if base.starts_with("http://127.0.0.1:") {
            config.proxy(None)
        } else {
            config
        };
        let agent = config.build().into();
        Self { agent, base }
    }

    pub(super) fn snapshot(&self, wallet: &str) -> Result<Snapshot, Error> {
        decode_snapshot(&self.get(wallet, "workers=true&chart=false")?)
    }

    pub(super) fn chart(&self, wallet: &str, range: Range) -> Result<Vec<Point>, Error> {
        let query = match range {
            Range::Day => "poolType=false",
            Range::Week => "poolType=false&period=weekly",
            Range::Month => "poolType=false&period=monthly",
        };
        #[derive(Deserialize)]
        struct Reply {
            chart: Vec<Point>,
        }
        serde_json::from_slice::<Reply>(&self.get(wallet, query)?)
            .map(|reply| reply.chart)
            .map_err(|_| Error::Response)
    }

    fn get(&self, wallet: &str, query: &str) -> Result<Vec<u8>, Error> {
        let url = format!("{}/wallet/{wallet}/stats?{query}", self.base);
        let mut response = self.agent.get(&url).call().map_err(|_| Error::Transport)?;
        if !response.status().is_success() {
            return Err(Error::Http(response.status().as_u16()));
        }
        response
            .body_mut()
            .read_to_vec()
            .map_err(|_| Error::Transport)
    }
}

fn decode_snapshot(payload: &[u8]) -> Result<Snapshot, Error> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Reply {
        collective: Option<Value>,
        solo: Option<Value>,
        revenue: Option<Value>,
        collective_workers: Option<Value>,
        solo_workers: Option<Value>,
    }
    let reply: Reply = serde_json::from_slice(payload).map_err(|_| Error::Response)?;
    let stats = [reply.collective, reply.solo].map(decode_section);
    let revenue = decode_section(reply.revenue);
    let rosters = [reply.collective_workers, reply.solo_workers].map(decode_roster);
    if stats.iter().all(Option::is_none) && rosters.iter().all(Option::is_none) && revenue.is_none()
    {
        return Err(Error::Response);
    }
    Ok(Snapshot {
        stats,
        revenue,
        rosters,
    })
}

fn decode_section<T: serde::de::DeserializeOwned>(section: Option<Value>) -> Option<T> {
    serde_json::from_value(section?).ok()
}

fn decode_roster(section: Option<Value>) -> Option<Vec<Worker>> {
    let workers: Vec<Worker> = decode_section(section)?;
    let mut names = HashSet::with_capacity(workers.len());
    // A partially decoded list cannot be used to infer that a worker disappeared.
    workers
        .iter()
        .all(|worker| !worker.name.trim().is_empty() && names.insert(worker.name.as_str()))
        .then_some(workers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_and_zero_are_present_and_an_empty_roster_is_authoritative() {
        let reply = decode_snapshot(
            br#"{
            "collectiveWorkers": [{"name":"rig-a","offline":true,"hashRate":0}],
            "soloWorkers": []
        }"#,
        )
        .unwrap();
        let collective = reply.rosters[0].as_ref().unwrap();
        assert_eq!(collective[0].offline, Some(true));
        assert_eq!(collective[0].stats.rate, Some(0));
        assert!(reply.rosters[1].as_ref().unwrap().is_empty());
    }

    #[test]
    fn incomplete_and_duplicate_rosters_are_independent_of_complete_modes() {
        let reply = decode_snapshot(
            br#"{
            "collectiveWorkers": [{"name":"rig-a"},{"name":"rig-a"}],
            "soloWorkers": []
        }"#,
        )
        .unwrap();
        assert!(reply.rosters[0].is_none());
        assert_eq!(reply.rosters[1].as_ref().unwrap().len(), 0);
        let reply = decode_snapshot(br#"{"collectiveWorkers":[{"name":"rig-a"},{}]}"#);
        assert!(reply.is_err());
    }
}
