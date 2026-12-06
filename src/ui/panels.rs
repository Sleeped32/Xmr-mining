use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Gauge, Paragraph, Wrap},
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    app::App,
    data::{Mode, RosterState, Worker},
};

use super::{panel, text, theme::*};

pub(super) fn rate(raw: Option<u64>) -> String {
    match raw {
        None => "—".into(),
        Some(value) if value < 1_000 => format!("{value} H/s"),
        Some(value) => {
            let hundredths = (u128::from(value) + 5) / 10;
            format!("{}.{:02} kH/s", hundredths / 100, hundredths % 100)
        }
    }
}

pub(super) fn amount(raw: Option<u64>) -> String {
    raw.map_or_else(
        || "—".into(),
        |value| {
            let whole = value / 1_000_000_000_000;
            let fraction = value % 1_000_000_000_000;
            if fraction == 0 {
                whole.to_string()
            } else {
                format!("{whole}.{fraction:012}")
                    .trim_end_matches('0')
                    .to_owned()
            }
        },
    )
}

pub(super) fn percent(progress: Option<u128>) -> String {
    progress.map_or_else(
        || "—".into(),
        |value| format!("{}.{:01}%", value / 10, value % 10),
    )
}

fn count(raw: Option<u64>) -> String {
    let Some(value) = raw else {
        return "—".into();
    };
    let value = value.to_string();
    let mut grouped = String::with_capacity(value.len() + value.len() / 3);
    for (index, digit) in value.chars().enumerate() {
        if index != 0 && (value.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn age(timestamp: Option<u64>, now_ms: u64) -> String {
    let Some(seconds) = timestamp
        .filter(|stamp| *stamp > 0)
        .and_then(|stamp| now_ms.checked_sub(stamp))
        .map(|ms| ms / 1_000)
    else {
        return "—".into();
    };
    if seconds >= 3_600 {
        format!("{}h {}m", seconds / 3_600, seconds % 3_600 / 60)
    } else if seconds >= 60 {
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    } else {
        format!("{seconds}s")
    }
}

fn last_share(worker: &Worker, now_ms: u64) -> String {
    if worker.stats.last_share == Some(0) {
        "No share".into()
    } else {
        age(worker.stats.last_share, now_ms)
    }
}

fn worker_color(worker: &Worker) -> Color {
    match worker.offline {
        Some(true) => CORAL,
        Some(false) => GREEN,
        None => AMBER,
    }
}

pub(super) fn fleet(app: &App) -> String {
    let roster = app.demo.roster(app.mode);
    match roster.state(app.demo.now_ms()) {
        RosterState::Unavailable => "Count unavailable".into(),
        RosterState::Stale => format!("{} last reported", roster.rows().len()),
        RosterState::Fresh => {
            let online = roster
                .rows()
                .iter()
                .filter(|worker| worker.offline == Some(false))
                .count();
            format!("{online} / {} online", roster.rows().len())
        }
    }
}

pub(super) fn fleet_breakdown(app: &App) -> String {
    let roster = app.demo.roster(app.mode);
    match roster.state(app.demo.now_ms()) {
        RosterState::Unavailable => "Worker roster unavailable".into(),
        RosterState::Stale => format!(
            "Stale · last complete {} ago",
            age(roster.last_complete(), app.demo.now_ms())
        ),
        RosterState::Fresh => {
            let offline = roster
                .rows()
                .iter()
                .filter(|worker| worker.offline == Some(true))
                .count();
            let unknown = roster
                .rows()
                .iter()
                .filter(|worker| worker.offline.is_none())
                .count();
            if unknown == 0 {
                format!("{offline} reported offline")
            } else {
                format!("{offline} offline · {unknown} unknown")
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Column {
    Name,
    State,
    Rate,
    Hour,
    Valid,
    Invalid,
    Stale,
    Share,
}

impl Column {
    fn title(self) -> &'static str {
        match self {
            Self::Name => "Worker",
            Self::State => "State",
            Self::Rate => "Now",
            Self::Hour => "1h avg",
            Self::Valid => "Valid",
            Self::Invalid => "Invalid",
            Self::Stale => "Stale",
            Self::Share => "Last share",
        }
    }

    fn cell(self, worker: &Worker, width: u16, now_ms: u64) -> String {
        match self {
            Self::Name => elide(&worker.name, width.saturating_sub(1)),
            Self::State => worker.state().into(),
            Self::Rate => rate(worker.stats.rate),
            Self::Hour => rate(worker.stats.avg_1h),
            Self::Valid => count(worker.stats.valid_shares),
            Self::Invalid => count(worker.stats.invalid_shares),
            Self::Stale => count(worker.stats.stale_shares),
            Self::Share => last_share(worker, now_ms),
        }
    }

    fn alignment(self) -> Alignment {
        if matches!(self, Self::Name | Self::State) {
            Alignment::Left
        } else {
            Alignment::Right
        }
    }
}

pub(super) fn elide(value: &str, width: u16) -> String {
    let width = usize::from(width);
    if Span::raw(value).width() <= width {
        return value.into();
    }
    if width == 0 {
        return String::new();
    }
    let mut prefix = String::new();
    let mut used = 1;
    for segment in value.graphemes(true) {
        used += Span::raw(segment).width();
        if used > width {
            break;
        }
        prefix.push_str(segment);
    }
    prefix.push('…');
    prefix
}

fn visible_window(len: usize, selected: usize, height: u16) -> std::ops::Range<usize> {
    let visible = len.min(usize::from(height));
    let start = (selected + 1).saturating_sub(visible).min(len - visible);
    start..start + visible
}

pub(super) fn roster(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool) {
    let roster = app.demo.roster(app.mode);
    let status = roster.state(app.demo.now_ms());
    let (title, color) = match status {
        RosterState::Fresh => ("Reported workers", TEXT),
        RosterState::Stale => ("Last reported workers · STALE", AMBER),
        RosterState::Unavailable => ("Worker data unavailable", AMBER),
    };
    let inside = panel(frame, area, title, color, focused);
    if roster.rows().is_empty() {
        let message = match (status, app.mode) {
            (RosterState::Unavailable, _) => "No complete worker response",
            (RosterState::Stale, _) => "Last complete roster was empty",
            (RosterState::Fresh, Mode::Collective) => "No collective workers reported",
            (RosterState::Fresh, Mode::Solo) => "No solo workers reported",
        };
        text(frame, inside.inner(Margin::new(1, 0)), message, color);
        return;
    }
    let rows = app.roster_rows().collect::<Vec<_>>();
    if rows.is_empty() {
        text(
            frame,
            inside.inner(Margin::new(1, 0)),
            "No reported workers match",
            MUTED,
        );
        return;
    }

    use Column::*;
    let columns: &[(u16, Column)] = if area.width >= 120 {
        &[
            (24, Name),
            (12, State),
            (13, Rate),
            (13, Hour),
            (10, Valid),
            (8, Invalid),
            (8, Stale),
            (12, Share),
        ]
    } else if area.width >= 84 {
        &[(31, Name), (14, State), (18, Rate), (18, Hour), (19, Share)]
    } else if area.width >= 78 {
        &[(36, Name), (18, State), (21, Rate), (25, Share)]
    } else {
        &[(42, Name), (22, State), (36, Rate)]
    };
    let [head, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inside);
    let filtered = !app.roster_query().is_empty();
    let show_footer = body.height > 1
        && (rows.len() > usize::from(body.height) || status == RosterState::Stale || filtered);
    let selected = app
        .selected_worker()
        .and_then(|worker| rows.iter().position(|row| row.name == worker.name));
    let shown = visible_window(
        rows.len(),
        selected.unwrap_or(0),
        body.height - u16::from(show_footer),
    );
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), head);
    let slots = Layout::horizontal(
        columns
            .iter()
            .map(|(width, _)| Constraint::Percentage(*width)),
    )
    .split(head.inner(Margin::new(1, 0)));
    for (slot, (_, column)) in slots.iter().zip(columns) {
        frame.render_widget(
            Paragraph::new(column.title())
                .alignment(column.alignment())
                .style(Style::default().fg(MUTED)),
            *slot,
        );
    }

    for (offset, index) in shown.clone().enumerate() {
        let y = body.y + offset as u16;
        let row = Rect::new(body.x, y, body.width, 1);
        let worker = rows[index];
        let current = selected == Some(index);
        if current {
            frame.render_widget(Block::default().style(Style::default().bg(SELECTED)), row);
            if focused {
                text(frame, Rect::new(row.x, y, 1, 1), "▏", CYAN);
            }
        }
        for (slot, (_, column)) in slots.iter().zip(columns) {
            let value = column.cell(worker, slot.width, app.demo.now_ms());
            let color = if matches!(column, State) {
                worker_color(worker)
            } else {
                TEXT
            };
            frame.render_widget(
                Paragraph::new(value)
                    .alignment(column.alignment())
                    .style(Style::default().fg(color)),
                Rect::new(slot.x, y, slot.width, 1),
            );
        }
    }
    if show_footer {
        let line = if filtered {
            format!(
                "{} · {} reported",
                match_count(&shown, rows.len()),
                roster.rows().len()
            )
        } else {
            format!(
                "{}–{} of {} reported",
                shown.start + 1,
                shown.end,
                rows.len()
            )
        };
        let line = if status == RosterState::Stale && !filtered && rows.len() <= shown.len() {
            fleet_breakdown(app)
        } else if status == RosterState::Stale {
            format!("{line} · {}", fleet_breakdown(app))
        } else {
            line
        };
        text(
            frame,
            Rect::new(
                body.x + 1,
                body.bottom() - 1,
                body.width.saturating_sub(2),
                1,
            ),
            line,
            color,
        );
    }
}

fn match_count(shown: &std::ops::Range<usize>, total: usize) -> String {
    if total == 1 {
        "1 match".into()
    } else if shown.len() == total {
        format!("{total} matches")
    } else {
        format!("{}–{} of {total} matches", shown.start + 1, shown.end)
    }
}

pub(super) fn inspector(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool) {
    let inside = panel(frame, area, "Worker inspector", TEXT, focused);
    let Some(worker) = app.selected_worker() else {
        text(
            frame,
            inside.inner(Margin::new(1, 0)),
            "No worker selected",
            MUTED,
        );
        return;
    };
    let stats = &worker.stats;
    let now = app.demo.now_ms();
    let lines = vec![
        Line::from(vec![
            Span::styled(&worker.name, bold(TEXT)),
            Span::raw("  "),
            Span::styled(worker.state(), bold(worker_color(worker))),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Reported rate  ", Style::default().fg(MUTED)),
            Span::styled(rate(stats.rate), bold(ORANGE)),
        ]),
        Line::raw(""),
        Line::from(format!(
            "1h avg  {}     3h avg  {}",
            rate(stats.avg_1h),
            rate(stats.avg_3h)
        )),
        Line::from(format!(
            "6h avg  {}     24h avg {}",
            rate(stats.avg_6h),
            rate(stats.avg_24h)
        )),
        Line::raw(""),
        Line::from(format!(
            "Last share {}   Heartbeat {}",
            last_share(worker, now),
            age(worker.last_heart_beat, now)
        )),
        Line::from(format!("Active miners {}", count(worker.active_miners))),
        Line::raw(""),
        Line::from(Span::styled("Reported share counters", bold(TEXT))),
        Line::from(format!(
            "Valid {}   Invalid {}   Stale {}",
            count(stats.valid_shares),
            count(stats.invalid_shares),
            count(stats.stale_shares)
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: false }),
        inside.inner(Margin::new(1, 0)),
    );
}

pub(super) fn wallet(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool) {
    let inside = panel(frame, area, "Wallet and payout   XMR", TEXT, focused);
    let revenue = app.demo.revenue();
    let [balances, payout, daily] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inside);
    value_rows(
        frame,
        balances,
        &[
            ("Confirmed", amount(revenue.confirmed_balance)),
            ("Unconfirmed", amount(revenue.unconfirmed_total())),
            ("Threshold", amount(revenue.payout_threshold)),
        ],
    );
    let progress = revenue.payout();
    let display = percent(progress);
    let width = u16::try_from(display.len()).unwrap_or(u16::MAX);
    let [label, meter, result] = Layout::horizontal([
        Constraint::Length(10),
        Constraint::Min(0),
        Constraint::Length(width.saturating_add(1)),
    ])
    .areas(payout.inner(Margin::new(1, 0)));
    text(frame, label, "Payout", MUTED);
    if let Some(progress) = progress {
        frame.render_widget(
            Gauge::default()
                .ratio(progress.min(1_000) as f64 / 1_000.0)
                .gauge_style(Style::default().fg(ORANGE).bg(CHROME))
                .label(""),
            meter,
        );
    }
    frame.render_widget(
        Paragraph::new(display)
            .alignment(Alignment::Right)
            .style(bold(ORANGE)),
        result,
    );
    value_rows(
        frame,
        daily,
        &[
            ("Daily credited", amount(revenue.daily_credited)),
            ("Daily paid", amount(revenue.daily_paid)),
        ],
    );
}

pub(super) fn shares(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let inside = panel(frame, area, "Wallet share counters", TEXT, false);
    let stats = app.demo.stats(app.mode);
    value_rows(
        frame,
        inside,
        &[
            ("Valid", count(stats.valid_shares)),
            ("Invalid", count(stats.invalid_shares)),
            ("Stale", count(stats.stale_shares)),
        ],
    );
}

fn value_rows(frame: &mut Frame<'_>, area: Rect, values: &[(&str, String)]) {
    let area = area.inner(Margin::new(1, 0));
    let [names, numbers] =
        Layout::horizontal([Constraint::Percentage(46), Constraint::Percentage(54)]).areas(area);
    for (row, (label, value)) in (0..area.height).zip(values) {
        text(
            frame,
            Rect::new(names.x, names.y + row, names.width, 1),
            *label,
            MUTED,
        );
        frame.render_widget(
            Paragraph::new(value.as_str())
                .alignment(Alignment::Right)
                .style(bold(TEXT)),
            Rect::new(numbers.x, numbers.y + row, numbers.width, 1),
        );
    }
}

pub(super) fn filter_row(frame: &mut Frame<'_>, area: Rect, query: &str, draft: Option<&str>) {
    let label = "Name filter  ";
    let available = area.width.saturating_sub(label.len() as u16);
    let (value, color) = if let Some(draft) = draft {
        let mut start = draft.len();
        let mut width = 1;
        for (offset, grapheme) in draft.grapheme_indices(true).rev() {
            width += Span::raw(grapheme).width();
            if width > usize::from(available) {
                break;
            }
            start = offset;
        }
        (format!("{}▏", &draft[start..]), CYAN)
    } else if query.is_empty() {
        ("All".into(), MUTED)
    } else {
        (elide(query, available), TEXT)
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(label, Style::default().fg(MUTED)),
            Span::styled(value, bold(color)),
        ])),
        area,
    );
}

pub(super) fn catalogue(frame: &mut Frame<'_>, area: Rect, app: &App, focused: bool, picker: bool) {
    let title = if picker {
        "Archive picker"
    } else {
        "Recorded workers"
    };
    let inside = panel(frame, area, title, TEXT, focused);
    let [filter, body] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inside);
    filter_row(
        frame,
        filter.inner(Margin::new(1, 0)),
        app.archive_query(),
        app.filter_draft(),
    );
    let roster = app.demo.roster(app.mode);
    let names = app.archive_names().collect::<Vec<_>>();
    if names.is_empty() {
        let message = if app.demo.records(app.mode).is_empty() {
            "No local history yet"
        } else {
            "No recorded workers match"
        };
        text(frame, body.inner(Margin::new(1, 0)), message, MUTED);
        return;
    }
    let selected = names
        .iter()
        .position(|&name| Some(name) == app.selected_history());
    let show_count = body.height > 1
        && (names.len() > usize::from(body.height) || !app.archive_query().is_empty());
    let shown = visible_window(
        names.len(),
        selected.unwrap_or(0),
        body.height - u16::from(show_count),
    );
    for (offset, index) in shown.clone().enumerate() {
        let worker_name = names[index];
        let row = Rect::new(body.x, body.y + offset as u16, body.width, 1);
        if selected == Some(index) {
            frame.render_widget(Block::default().style(Style::default().bg(SELECTED)), row);
            if focused {
                text(frame, Rect::new(row.x, row.y, 1, 1), "▏", CYAN);
            }
        }
        let (label, color) = if roster.state(app.demo.now_ms()) != RosterState::Fresh {
            ("Current status unknown", AMBER)
        } else if let Some(worker) = roster
            .rows()
            .iter()
            .find(|worker| worker.name == worker_name)
        {
            let text = match worker.offline {
                Some(true) => "Reported offline",
                Some(false) => "Reported online",
                None => "Current status unknown",
            };
            (text, worker_color(worker))
        } else {
            ("No longer reported", AMBER)
        };
        let [name, state] = Layout::horizontal([Constraint::Min(0), Constraint::Length(22)])
            .areas(row.inner(Margin::new(1, 0)));
        text(
            frame,
            name,
            elide(worker_name, name.width.saturating_sub(1)),
            TEXT,
        );
        text(frame, state, label, color);
    }
    if show_count {
        let count = if app.archive_query().is_empty() {
            format!(
                "{}–{} of {} recorded",
                shown.start + 1,
                shown.end,
                names.len()
            )
        } else {
            match_count(&shown, names.len())
        };
        let row = Rect::new(body.x, body.bottom() - 1, body.width, 1).inner(Margin::new(1, 0));
        text(frame, row, count, MUTED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_distinguishes_missing_zero_and_positive() {
        assert_eq!(rate(Some(10_075)), "10.08 kH/s");
        assert_eq!(rate(Some(0)), "0 H/s");
        assert_eq!(rate(None), "—");
        assert_eq!(amount(Some(1)), "0.000000000001");
        assert_eq!(amount(Some(0)), "0");
        assert_eq!(amount(None), "—");
    }

    #[test]
    fn scroll_and_elision_keep_names_and_selection_inside() {
        assert_eq!(visible_window(27, 20, 6), 15..21);
        assert_eq!(elide("é界ab", 4), "é界…");
        assert_eq!(elide("a", 0), "");
    }
}
