use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use super::{DashboardData, Mode, Range, Sample, utc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportFormat {
    Csv,
    Json,
}

pub(crate) fn default_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            let home = std::env::var_os("HOME").unwrap_or_default();
            Path::new(&home).join(".local/share")
        });
    base.join("hashvault-tui")
}

pub(crate) fn write(
    data: &DashboardData,
    mode: Mode,
    range: Range,
    format: ExportFormat,
    dir: &Path,
) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_millis() as u64)
        .unwrap_or(0);
    let stamp = utc(now_ms, "%Y%m%d-%H%M%S");
    let path = dir.join(format!(
        "history-{}-{stamp}.{}",
        range.label(),
        match format {
            ExportFormat::Csv => "csv",
            ExportFormat::Json => "json",
        }
    ));
    let mut names: Vec<String> = data.recorded_names(mode).map(str::to_owned).collect();
    if names.is_empty() {
        names = data
            .roster(mode)
            .rows()
            .iter()
            .map(|worker| worker.name.clone())
            .collect();
    }
    let mut series = Vec::with_capacity(names.len());
    for name in &names {
        let chart = data.worker_chart(mode, range, Some(name));
        series.push((name.as_str(), chart.points.to_vec()));
    }
    let bytes = match format {
        ExportFormat::Csv => csv_bytes(&series),
        ExportFormat::Json => json_bytes(mode, range, &series),
    };
    fs::write(&path, bytes)?;
    Ok(path)
}

fn csv_cell(value: &str) -> String {
    if value.contains(',') || value.contains('"') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn state(offline: Option<bool>) -> &'static str {
    match offline {
        Some(true) => "offline",
        Some(false) => "online",
        None => "unknown",
    }
}

fn csv_bytes(series: &[(&str, Vec<Sample>)]) -> String {
    let mut out = String::from("worker,timestamp_utc,rate_h_s,offline\n");
    for (name, points) in series {
        let name = csv_cell(name);
        for point in points {
            let rate = point
                .rate
                .map(|value| value.to_string())
                .unwrap_or_default();
            out.push_str(&format!(
                "{name},{},{rate},{}\n",
                utc(point.ts, "%Y-%m-%d %H:%M:%S UTC"),
                state(point.offline)
            ));
        }
    }
    out
}

fn json_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn json_bytes(mode: Mode, range: Range, series: &[(&str, Vec<Sample>)]) -> String {
    let mut out = String::from("{\"mode\":\"");
    out.push_str(match mode {
        Mode::Collective => "collective",
        Mode::Solo => "solo",
    });
    out.push_str("\",\"range\":\"");
    out.push_str(range.label());
    out.push_str("\",\"workers\":[");
    for (index, (name, points)) in series.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":\"{}\",\"samples\":[",
            json_escape(name)
        ));
        for (sample, point) in points.iter().enumerate() {
            if sample > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"ts\":\"{}\",\"rate\":{},\"state\":\"{}\"}}",
                utc(point.ts, "%Y-%m-%d %H:%M:%S UTC"),
                point
                    .rate
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "null".into()),
                state(point.offline)
            ));
        }
        out.push_str("]}");
    }
    out.push_str("]}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DashboardData;

    #[test]
    fn csv_and_json_exports_write_recorded_history() {
        let data = DashboardData::load(None).expect("demo data loads");
        let dir = std::env::temp_dir().join(format!("hv-export-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let csv = write(&data, Mode::Collective, Range::Day, ExportFormat::Csv, &dir)
            .expect("csv export");
        assert!(
            csv.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("history-24h-")
        );
        let text = fs::read_to_string(&csv).expect("csv readable");
        assert!(text.contains("worker,timestamp_utc,rate_h_s,offline"));
        assert!(text.contains("worker-01"));

        let json = write(
            &data,
            Mode::Collective,
            Range::Day,
            ExportFormat::Json,
            &dir,
        )
        .expect("json export");
        let text = fs::read_to_string(&json).expect("json readable");
        assert!(text.contains("\"workers\":["));
        assert!(text.contains("\"name\":\"worker-01\""));

        let _ = fs::remove_dir_all(&dir);
    }
}
