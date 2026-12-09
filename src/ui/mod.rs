pub(crate) mod charts;
pub(crate) mod layout;
mod panels;
mod theme;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

use crate::app::{App, HistoryScope, Overlay, Pane, Range, Route};
use charts::{CellStyle, Plot};
use layout::Profile;
use theme::*;

#[derive(Default)]
pub(crate) struct Presentation {
    pub(crate) plot: Option<Plot>,
    pub(crate) headline: Option<Headline>,
    pub(crate) hits: Vec<Hit>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HitAction {
    Route(Route),
    Select { first: usize, archive: bool },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    pub(crate) area: Rect,
    pub(crate) action: HitAction,
}

pub(crate) struct Headline {
    pub(crate) area: Rect,
    pub(crate) number: String,
    pub(crate) unit: &'static str,
    pub(crate) foreground: Color,
    pub(crate) background: Color,
}

pub(crate) fn render(
    frame: &mut Frame<'_>,
    app: &App,
    profile: Profile,
    cell_style: CellStyle,
) -> Presentation {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(INK).fg(TEXT)),
        area,
    );
    if profile == Profile::BelowMinimum {
        below_minimum(frame, area, app.route);
        return Presentation::default();
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(area);
    let mut hits = Vec::new();
    header_bar(frame, header, app, &mut hits);
    let body = body.inner(Margin::new(
        if profile == Profile::Stacked { 1 } else { 2 },
        0,
    ));
    let picker = app.archive_picker(profile);
    let modal = app.overlay.is_some() || app.inspector_overlay(profile) || picker;
    let mut presentation = match app.route {
        Route::Overview => overview(frame, body, app, profile, cell_style, &mut hits),
        Route::Workers => {
            workers(frame, body, app, profile, modal, &mut hits);
            Presentation::default()
        }
        Route::History => Presentation {
            plot: history(frame, body, app, profile, cell_style, &mut hits),
            headline: None,
            hits: Vec::new(),
        },
    };
    footer_bar(frame, footer, app, profile);
    if let Some(overlay) = app.overlay {
        overlay_body(frame, area, app, overlay);
    } else if app.inspector_overlay(profile) {
        let region = layout::centered(area, 66, 16);
        frame.render_widget(Clear, region);
        panels::inspector(frame, region, app, true);
    } else if picker {
        let region = layout::centered(area, area.width.saturating_sub(4).min(76), 16);
        frame.render_widget(Clear, region);
        panels::catalogue(frame, region, app, true, true, &mut Vec::new());
    }
    if modal {
        hits.clear();
    }
    presentation.hits = hits;
    if modal {
        Presentation::default()
    } else {
        presentation
    }
}

fn header_bar(frame: &mut Frame<'_>, area: Rect, app: &App, hits: &mut Vec<Hit>) {
    let [nav, divider, context] = Layout::vertical([Constraint::Length(1); 3]).areas(area);
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), area);
    let nav = nav.inner(Margin::new(1, 0));
    let [links, source] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(if nav.width >= 104 { 33 } else { 6 }),
    ])
    .areas(nav);
    let mut items = vec![
        Span::styled(" HV ", bold(INK).bg(ORANGE)),
        Span::styled("  HashVault ", bold(TEXT)),
    ];
    let mut tab_x = links.x;
    for span in &items {
        tab_x += span.width() as u16;
    }
    if nav.width >= 104 {
        items.push(Span::styled(" / MONERO     ", Style::default().fg(MUTED)));
        tab_x += 14;
    }
    for (index, route) in Route::ALL.into_iter().enumerate() {
        let style = if app.route == route {
            bold(INK).bg(ORANGE)
        } else {
            Style::default().fg(MUTED)
        };
        let label = if app.route == route {
            format!("[{} {}]", index + 1, route.title())
        } else {
            format!(" {} {} ", index + 1, route.title())
        };
        hits.push(Hit {
            area: Rect::new(tab_x, links.y, label.len() as u16, 1),
            action: HitAction::Route(route),
        });
        tab_x += label.len() as u16 + 1;
        items.push(Span::styled(label, style));
        items.push(Span::raw(" "));
    }
    frame.render_widget(Paragraph::new(Line::from(items)), links);
    let (source_label, context_text) = if let Some(demo) = app.data.demo() {
        let label = if demo.replaying() {
            "REPLAY".into()
        } else if nav.width >= 104 {
            format!("DEMO · captured {}", demo.capture_label())
        } else {
            "DEMO".into()
        };
        let context = if nav.width < 104 && !demo.replaying() {
            format!("Wallet · captured {}", demo.capture_label())
        } else {
            format!("Wallet demo · {}", demo.scene_label())
        };
        (label, context)
    } else {
        ("LIVE".into(), app.data.live_status().unwrap_or_default())
    };
    frame.render_widget(
        Paragraph::new(source_label)
            .style(bold(AMBER))
            .alignment(Alignment::Right),
        source,
    );
    rule(frame, divider);
    let [wallet, mode] = Layout::horizontal([Constraint::Min(0), Constraint::Length(21)])
        .areas(context.inner(Margin::new(2, 0)));
    text(frame, wallet, context_text, MUTED);
    frame.render_widget(
        Paragraph::new(format!("[m] {}", app.mode.title()))
            .style(Style::default().fg(MUTED))
            .alignment(Alignment::Right),
        mode,
    );
}

fn overview(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &App,
    profile: Profile,
    cell_style: CellStyle,
    hits: &mut Vec<Hit>,
) -> Presentation {
    let chart_focused = app.focus() == Pane::Chart && app.overlay.is_none();
    let roster_focused = app.focus() == Pane::Roster && app.overlay.is_none();
    let stats = app.data.stats(app.mode);
    if profile == Profile::Stacked {
        let [hero, plot, strip, roster] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(1),
            Constraint::Length(5),
        ])
        .areas(area);
        let inside = panel(frame, hero, "Hashrate", ORANGE, false);
        let current = panels::rate(stats.rate);
        let [now, average, fleet] = Layout::horizontal([
            Constraint::Percentage(39),
            Constraint::Percentage(31),
            Constraint::Percentage(30),
        ])
        .areas(inside.inner(Margin::new(1, 0)));
        frame.render_widget(Paragraph::new(current).style(bold(ORANGE)), now);
        text(
            frame,
            average,
            format!("3h {}", panels::rate(stats.avg_3h)),
            MUTED,
        );
        text(frame, fleet, panels::fleet(app), MUTED);
        let rendered = render_chart(
            frame,
            plot,
            app,
            HistoryScope::Wallet,
            chart_focused,
            true,
            cell_style,
        );
        let [summary, wallet] = Layout::horizontal([Constraint::Min(0), Constraint::Length(8)])
            .spacing(1)
            .areas(strip.inner(Margin::new(1, 0)));
        text(
            frame,
            summary,
            if chart_focused {
                sample_label(app.chart(HistoryScope::Wallet).1, HistoryScope::Wallet)
                    .unwrap_or_else(|| "No wallet samples".to_owned())
            } else {
                format!(
                    "Confirmed {} XMR",
                    panels::amount(app.data.revenue().confirmed_balance)
                )
            },
            MUTED,
        );
        text(
            frame,
            wallet,
            Line::from_iter([
                Span::styled("w", Style::default().fg(ORANGE)),
                Span::raw(" Wallet"),
            ]),
            MUTED,
        );
        panels::roster(frame, roster, app, roster_focused, hits);
        return Presentation {
            plot: rendered,
            headline: None,
            hits: Vec::new(),
        };
    }

    let is_wide = profile == Profile::Wide;
    let reported = app.data.roster(app.mode).rows().len();
    let roster_limit = if is_wide { (area.height / 3).max(6) } else { 6 };
    let roster_height =
        (reported + 3 + usize::from(reported > 3)).clamp(5, usize::from(roster_limit)) as u16;
    let [_, metrics, _, mid, _, roster] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(5),
        Constraint::Length(1),
        Constraint::Min(9),
        Constraint::Length(1),
        Constraint::Length(roster_height),
    ])
    .areas(area);
    let cards: [Rect; 4] = Layout::horizontal([
        Constraint::Percentage(32),
        Constraint::Percentage(20),
        Constraint::Percentage(20),
        Constraint::Percentage(28),
    ])
    .spacing(1)
    .areas(metrics);
    let title = format!("{} hashrate", app.mode.title());
    let mut headline = None;
    for (i, (title, value)) in [
        (title.as_str(), panels::rate(stats.rate)),
        ("3h average", panels::rate(stats.avg_3h)),
        ("24h average", panels::rate(stats.avg_24h)),
        ("Reported fleet", panels::fleet(app)),
    ]
    .into_iter()
    .enumerate()
    {
        let accent = if i == 0 { ORANGE } else { TEXT };
        let inside = panel(frame, cards[i], title, accent, false).inner(Margin::new(1, 0));
        let [first, middle, last] = Layout::vertical([Constraint::Length(1); 3]).areas(inside);
        frame.render_widget(Paragraph::new(value.as_str()).style(bold(accent)), middle);
        if i == 0 && is_wide {
            headline = headline_slot(first, value.as_str());
        } else if i == 3 {
            text(frame, last, panels::fleet_breakdown(app), MUTED);
        }
    }
    let [plot, rail] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(if is_wide {
            (area.width / 10 * 3).max(36)
        } else {
            36
        }),
    ])
    .spacing(1)
    .areas(mid);
    let rendered = render_chart(
        frame,
        plot,
        app,
        HistoryScope::Wallet,
        chart_focused,
        false,
        cell_style,
    );
    // Fold the share counters into the wallet rail's lower half.
    if is_wide && rail.height >= 14 {
        panels::wallet(frame, rail, app, false, true);
    } else {
        panels::wallet(frame, rail, app, false, false);
    }
    panels::roster(frame, roster, app, roster_focused, hits);
    Presentation {
        plot: rendered,
        headline,
        hits: Vec::new(),
    }
}

fn headline_slot(first: Rect, value: &str) -> Option<Headline> {
    let (number, unit) = value.split_once(' ')?;
    let unit = match unit {
        "H/s" => "H/s",
        "kH/s" => "kH/s",
        _ => return None,
    };
    let width = u16::try_from(number.len() * 2 + 1 + unit.len()).ok()?;
    (first.height == 1 && width <= first.width).then(|| Headline {
        area: Rect::new(first.x, first.y, width, 2),
        number: number.to_owned(),
        unit,
        foreground: ORANGE,
        background: PANEL,
    })
}

fn workers(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &App,
    profile: Profile,
    modal: bool,
    hits: &mut Vec<Hit>,
) {
    let [_, summary, _, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(4),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);
    let summary = panel(frame, summary, "Current fleet", TEXT, false);
    let [status, filter] =
        Layout::vertical([Constraint::Length(1); 2]).areas(summary.inner(Margin::new(1, 0)));
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(panels::fleet(app), bold(TEXT)),
            Span::raw("   "),
            Span::styled(
                panels::fleet_breakdown(app),
                Style::default().fg(panels::fleet_freshness(app)),
            ),
        ])),
        status,
    );
    panels::filter_row(
        frame,
        filter,
        app.roster_query(),
        app.filter_draft(),
        app.filter_match_hint(),
    );
    if profile == Profile::Wide {
        let [roster, details] =
            Layout::horizontal([Constraint::Percentage(61), Constraint::Percentage(39)])
                .spacing(1)
                .areas(body);
        panels::roster(
            frame,
            roster,
            app,
            !modal && app.focus() == Pane::Roster,
            hits,
        );
        panels::inspector(
            frame,
            details,
            app,
            !modal && app.focus() == Pane::Inspector,
        );
    } else {
        panels::roster(frame, body, app, !modal, hits);
    }
}

fn history(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &App,
    profile: Profile,
    cell_style: CellStyle,
    hits: &mut Vec<Hit>,
) -> Option<Plot> {
    let [scope, _, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);
    let tab = |label, selected| {
        Span::styled(
            label,
            if selected {
                bold(INK).bg(CYAN)
            } else {
                Style::default().fg(MUTED)
            },
        )
    };
    let is_worker = app.history_scope == HistoryScope::Worker;
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            tab(if is_worker { " Wallet " } else { "[Wallet]" }, !is_worker),
            Span::raw("  "),
            tab(
                if is_worker {
                    "[Worker history]"
                } else {
                    " Worker history "
                },
                is_worker,
            ),
            Span::styled("  v Scope", Style::default().fg(MUTED)),
        ])),
        scope.inner(Margin::new(1, 0)),
    );
    let plot_focus = app.focus() == Pane::Chart && app.overlay.is_none();
    if !is_worker {
        return render_chart(
            frame,
            body,
            app,
            HistoryScope::Wallet,
            plot_focus,
            false,
            cell_style,
        );
    }

    let plot = if profile == Profile::Wide {
        let [catalogue, plot] = Layout::horizontal([Constraint::Length(40), Constraint::Min(0)])
            .spacing(1)
            .areas(body);
        panels::catalogue(
            frame,
            catalogue,
            app,
            app.focus() == Pane::Catalogue && app.overlay.is_none(),
            false,
            hits,
        );
        plot
    } else {
        body
    };
    render_chart(
        frame,
        plot,
        app,
        HistoryScope::Worker,
        plot_focus,
        false,
        cell_style,
    )
}

fn render_chart(
    frame: &mut Frame<'_>,
    area: Rect,
    app: &App,
    scope: HistoryScope,
    focused: bool,
    separate_readout: bool,
    cell_style: CellStyle,
) -> Option<Plot> {
    let (series, sample) = app.chart(scope);
    let (title, source, accent) = match scope {
        HistoryScope::Wallet => (
            "Wallet hashrate history",
            app.data.chart_label(app.range()),
            ORANGE,
        ),
        HistoryScope::Worker => (
            "Recorded worker hashrate",
            worker_chart_source(&series, app.data.is_live()),
            CYAN,
        ),
    };
    let title = if scope == HistoryScope::Worker {
        let budget = area.width.saturating_sub(12 + title.len() as u16);
        app.selected_history().map_or_else(
            || title.to_owned(),
            |name| format!("{title} · {}", panels::elide(name, budget)),
        )
    } else {
        title.to_owned()
    };
    let inside = panel(frame, area, &title, accent, focused);
    let readout_rows =
        u16::from(focused && !separate_readout && inside.height >= 5 && sample.is_some());
    let [bar, body, readout] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(readout_rows),
    ])
    .areas(inside);
    let [source_row, range_row] = Layout::horizontal([Constraint::Min(0), Constraint::Length(19)])
        .areas(bar.inner(Margin::new(1, 0)));
    text(frame, source_row, source, MUTED);
    let choices = Range::ALL.into_iter().map(|choice| {
        if choice == app.range() {
            Span::styled(format!("[{}] ", choice.label()), bold(INK).bg(accent))
        } else {
            Span::styled(format!(" {}  ", choice.label()), Style::default().fg(MUTED))
        }
    });
    frame.render_widget(
        Paragraph::new(Line::from_iter(choices)).alignment(Alignment::Right),
        range_row,
    );

    if readout_rows != 0 {
        if let Some(label) = sample_label(sample, scope) {
            text(frame, readout.inner(Margin::new(1, 0)), label, TEXT);
        }
    }
    let cursor = if focused { sample } else { None };
    let plot = charts::draw(
        frame,
        body.inner(Margin::new(1, 0)),
        &series,
        app.range(),
        cursor,
        scope == HistoryScope::Worker,
        cell_style,
    );
    if plot.is_none() {
        let message = if scope == HistoryScope::Worker
            && app.selected_history().is_none()
            && app.data.recorded_names(app.mode).next().is_some()
        {
            "Select a recorded worker"
        } else if scope == HistoryScope::Worker && series.points.is_empty() {
            "No local history yet"
        } else {
            "No samples in this range"
        };
        text(frame, layout::centered(body, body.width, 1), message, MUTED);
    }
    plot
}

fn worker_chart_source(series: &crate::data::Series<'_>, live: bool) -> String {
    use crate::data::utc;

    let mut rates = series.visible().iter().filter(|point| point.rate.is_some());
    let Some(first) = rates.next() else {
        return if live {
            "Local history · UTC"
        } else {
            "Local replay · UTC"
        }
        .into();
    };
    let Some(last) = rates.next_back() else {
        let source = if live {
            "Local history"
        } else {
            "Local replay"
        };
        return format!("{source} · 1 rate · {}", utc(first.ts, "%H:%M:%S UTC"));
    };
    let count = 2 + rates.count();
    let time = if first.ts / 60_000 == last.ts / 60_000 {
        "%H:%M:%S"
    } else {
        "%H:%M"
    };
    format!(
        "Local · {count} rates · {}–{} UTC",
        utc(first.ts, time),
        utc(last.ts, time)
    )
}

fn sample_label(sample: Option<crate::data::Sample>, scope: HistoryScope) -> Option<String> {
    sample.and_then(|point| {
        let status = match (scope, point.offline) {
            (HistoryScope::Wallet, _) => "",
            (HistoryScope::Worker, Some(true)) => "  Offline",
            (HistoryScope::Worker, Some(false)) => "  Online",
            (HistoryScope::Worker, None) => "  Unknown",
        };
        Some(format!(
            "{}  {}{status}",
            crate::data::utc(point.ts, "%d %b %H:%M:%S UTC"),
            charts::rate_label(u128::from(point.rate?))
        ))
    })
}

fn overlay_body(frame: &mut Frame<'_>, area: Rect, app: &App, overlay: Overlay) {
    let region = layout::centered(area, 62, if overlay == Overlay::Wallet { 14 } else { 13 });
    frame.render_widget(Clear, region);
    match overlay {
        Overlay::Help => {
            let inside = panel(frame, region, "Keyboard help", TEXT, true);
            line_items(
                frame,
                inside,
                &[
                    "Global    q Quit · ? Help · m Mode · w Wallet",
                    "          [ ] Range · Esc Back · Ctrl+C Quit",
                    "Overview  Tab Chart · ↑↓ Rows · Enter Inspect",
                    "Workers   Tab Inspector · / Filter · s Sort",
                    "          g/G Edges · h History · Space Pause",
                    "          c Copy wallet · C Copy worker · e/E Export",
                    "History   v Scope · ←→ Sample",
                    if app.data.is_live() {
                        "Live      r Refresh HashVault"
                    } else {
                        "Demo      d Next demo step · r Reset API capture"
                    },
                ],
            );
        }
        Overlay::Wallet => {
            let [wallet, shares] =
                Layout::vertical([Constraint::Length(9), Constraint::Length(5)]).areas(region);
            panels::wallet(frame, wallet, app, true, false);
            panels::shares(frame, shares, app);
        }
    }
}

fn footer_bar(frame: &mut Frame<'_>, area: Rect, app: &App, profile: Profile) {
    let [divider, body] = Layout::vertical([Constraint::Length(1); 2]).areas(area);
    rule(frame, divider);
    let note = app.status_note.as_deref();
    let hint = if note.is_some() && divider.width >= 60 {
        note
    } else if app.data.demo().is_some() && divider.width >= 128 {
        Some("set HASHVAULT_WALLET for live data")
    } else {
        None
    };
    if let Some(hint) = hint {
        let width = hint.len() as u16;
        text(
            frame,
            Rect::new(
                divider.x + divider.width.saturating_sub(width),
                divider.y,
                width,
                1,
            ),
            hint,
            MUTED,
        );
    }
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), body);
    let worker_action = if app.selected_worker().is_some() {
        "Enter Inspect"
    } else {
        "Enter Workers"
    };
    let refresh = if app.data.is_live() {
        "r Refresh"
    } else {
        "d Replay"
    };
    let roster_hints = [
        "Tab Chart",
        "↑↓ Rows",
        worker_action,
        "q Quit",
        refresh,
        "h History",
        "? Help",
        "w Wallet",
        "[ ] Range",
    ];
    let hints: &[&str] = if app.filter_draft().is_some() {
        &["Enter Apply", "Esc Cancel", "Ctrl+U Clear", "Ctrl+C Quit"]
    } else if app.overlay.is_some() {
        &["Esc Close", "q Quit"]
    } else if app.inspector_overlay(profile) {
        &["Esc Close", "h History", "/ Filter", "q Quit"]
    } else if app.archive_picker(profile) {
        &[
            "Tab Chart",
            "↑↓ Rows",
            "Enter Chart",
            "/ Filter",
            "Esc",
            "q Quit",
        ]
    } else {
        match (app.route, app.focus()) {
            (Route::Overview, Pane::Roster | Pane::Inspector | Pane::Catalogue) => &roster_hints,
            (Route::Overview, Pane::Chart) => &[
                "Tab Workers",
                "Enter History",
                "←→ Sample",
                "q Quit",
                "[ ] Range",
                "w Wallet",
                "? Help",
            ],
            (Route::Workers, Pane::Inspector) => &[
                "Tab Workers",
                "Esc Close",
                "h History",
                "/ Filter",
                "q Quit",
                "? Help",
                "w Wallet",
            ],
            (Route::Workers, _) if app.selected_worker().is_none() => &[
                "/ Filter", "m Mode", "Esc Back", "q Quit", refresh, "? Help",
            ],
            (Route::Workers, _) => &[
                "Tab Inspector",
                "↑↓ Rows",
                "Enter Inspect",
                "/ Filter",
                "q Quit",
                "h History",
                refresh,
                "? Help",
                "w Wallet",
                "Esc Back",
            ],
            (Route::History, Pane::Catalogue) => &[
                "Tab Chart",
                "↑↓ Rows",
                "Enter Chart",
                "/ Filter",
                "q Quit",
                "v Scope",
                "? Help",
            ],
            (Route::History, _) if app.history_scope == HistoryScope::Worker => &[
                if profile == Profile::Wide {
                    "Tab Catalogue"
                } else {
                    "Tab Picker"
                },
                "←→ Sample",
                "q Quit",
                "/ Filter",
                "[ ] Range",
                "v Scope",
                "? Help",
                "Esc Back",
            ],
            (Route::History, _) => &[
                "←→ Sample",
                "[ ] Range",
                "v Scope",
                "q Quit",
                "? Help",
                "w Wallet",
                "Esc Back",
            ],
        }
    };
    let mut spans = Vec::new();
    let mut used = 0;
    for hint in hints {
        if profile == Profile::Stacked && app.route == Route::Overview && *hint == "w Wallet" {
            continue;
        }
        let separator = if spans.is_empty() { "" } else { "   " };
        used += separator.len() + Span::raw(*hint).width();
        if used > usize::from(body.width.saturating_sub(2)) {
            break;
        }
        let (key, description) = hint
            .strip_prefix("[ ]")
            .map(|rest| ("[ ]", rest))
            .unwrap_or_else(|| {
                hint.find(' ')
                    .map_or((*hint, ""), |split| hint.split_at(split))
            });
        spans.push(Span::raw(separator));
        spans.push(Span::styled(key, Style::default().fg(ORANGE)));
        spans.push(Span::raw(description));
    }
    text(
        frame,
        body.inner(Margin::new(1, 0)),
        Line::from(spans),
        MUTED,
    );
}

fn below_minimum(frame: &mut Frame<'_>, area: Rect, route: Route) {
    if area.height >= 2 && area.width >= 8 {
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
        if body.height >= 6 && body.width >= 32 {
            let inside = panel(
                frame,
                layout::centered(body, 47, 7),
                "Resize terminal",
                TEXT,
                false,
            );
            line_items(
                frame,
                inside,
                &[
                    "64 columns × 20 rows required",
                    &format!("Current size {} × {}", area.width, area.height),
                    &format!("Resize to return to {}", route.title()),
                ],
            );
        } else {
            text(frame, body, "Resize to 64 × 20", AMBER);
        }
        text(frame, footer, "q Quit", MUTED);
    } else {
        text(frame, area, "q Quit", MUTED);
    }
}

pub(crate) fn terminal_title(app: &App) -> String {
    let stats = app.data.stats(app.mode);
    let roster = app.data.roster(app.mode);
    let online = roster
        .rows()
        .iter()
        .filter(|worker| worker.offline == Some(false))
        .count();
    let source = if app.data.demo().is_some() {
        " · demo"
    } else {
        ""
    };
    format!(
        "HashVault{source} · {} · {online} / {} online",
        panels::rate(stats.rate),
        roster.rows().len()
    )
}

fn panel(frame: &mut Frame<'_>, area: Rect, title: &str, accent: Color, focused: bool) -> Rect {
    let edge = if focused {
        CYAN
    } else if accent == ORANGE {
        WARM_RULE
    } else {
        RULE
    };
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(edge))
        .style(Style::default().bg(PANEL))
        .title(Span::styled(format!(" {title} "), bold(accent)));
    if focused {
        block = block.title(Line::from(Span::styled(" Focus ", bold(CYAN))).right_aligned());
    }
    let inside = block.inner(area);
    frame.render_widget(block, area);
    inside
}

fn text<'a>(frame: &mut Frame<'_>, area: Rect, content: impl Into<Line<'a>>, color: Color) {
    frame.render_widget(
        Paragraph::new(content.into()).style(Style::default().fg(color)),
        area,
    );
}

fn line_items(frame: &mut Frame<'_>, area: Rect, lines: &[&str]) {
    let lines = lines
        .iter()
        .map(|line| Line::from(*line))
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default().fg(MUTED))
            .wrap(Wrap { trim: false }),
        area.inner(Margin::new(1, 0)),
    );
}

fn rule(frame: &mut Frame<'_>, area: Rect) {
    text(frame, area, "─".repeat(usize::from(area.width)), RULE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};

    fn render_text(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                render(
                    frame,
                    app,
                    Profile::from_size(width, height),
                    CellStyle::Braille,
                );
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn focus_changes_the_visible_footer_and_survives_a_small_frame() {
        let mut app = App::default();
        let initial = render_text(&app, 144, 40);
        assert!(initial.contains("Reported workers") && initial.contains("Tab Chart"));
        assert!(initial.contains("[1 Overview]"));
        app.handle_key(KeyEvent::from(KeyCode::Tab), Profile::Wide);

        let too_small = render_text(&app, 60, 17);
        assert!(too_small.contains("Resize terminal") && too_small.contains("q Quit"));
        assert!(!too_small.contains("Focus"));

        let restored = render_text(&app, 64, 20);
        assert!(restored.contains("Focus") && restored.contains("Tab Workers"));
        assert!(restored.contains("Enter History") && restored.contains("q Quit"));
        assert!(restored.contains("5.368 kH/s") && restored.contains("w Wallet"));
        assert!(restored.contains("Wallet · captured 06 Dec 05:55 UTC"));
        assert!(restored.contains("HashVault · ends 06 Dec 06:12 UTC"));
    }

    #[test]
    fn minimum_overview_keeps_both_stale_rows_visible_and_shows_age() {
        let mut app = App::default();
        for _ in 0..2 {
            app.handle_key(KeyEvent::from(KeyCode::Char('d')), Profile::Stacked);
        }
        let screen = render_text(&app, 64, 20);
        assert!(screen.contains("STALE") && screen.contains("30s ago"));
        assert!(screen.contains("worker-01") && screen.contains("worker-02"));
        assert!(screen.contains("Focus") && screen.contains("Tab Chart"));
    }

    #[test]
    fn minimum_overview_shows_two_dense_rows_and_the_visible_range() {
        let mut app = App::default();
        for _ in 0..7 {
            app.handle_key(KeyEvent::from(KeyCode::Char('d')), Profile::Stacked);
        }
        app.handle_key(KeyEvent::from(KeyCode::Down), Profile::Stacked);
        let screen = render_text(&app, 64, 20);
        assert!(screen.contains("26–27 of 27"));
        assert!(screen.contains("worker-01") && screen.contains("worker-02"));
    }

    #[test]
    fn short_wide_dense_overview_preserves_the_wallet_ledger() {
        let mut app = App::default();
        for _ in 0..7 {
            app.handle_key(KeyEvent::from(KeyCode::Char('d')), Profile::Wide);
        }
        let screen = render_text(&app, 128, 34);
        assert!(screen.contains("Confirmed") && screen.contains("Daily paid"));
    }

    #[test]
    fn worker_readout_marks_unknown_provider_state() {
        let sample = Some(crate::data::Sample {
            ts: 0,
            rate: Some(0),
            offline: None,
        });
        assert!(
            sample_label(sample, HistoryScope::Worker)
                .unwrap()
                .ends_with("  Unknown")
        );
        assert!(
            sample_label(sample, HistoryScope::Wallet)
                .unwrap()
                .ends_with("  0 kH/s")
        );
    }

    #[test]
    fn the_three_routes_and_overlays_fit_at_profile_boundaries() {
        let mut app = App::default();
        for (route, label) in [
            (Route::Overview, "Reported workers"),
            (Route::Workers, "Current fleet"),
            (Route::History, "Wallet hashrate history"),
        ] {
            app.route = route;
            for (w, h) in [(128, 32), (104, 27), (80, 24), (64, 20)] {
                let screen = render_text(&app, w, h);
                assert!(screen.contains(label), "{route:?} {w}×{h}");
                assert!(screen.contains("DEMO") && screen.contains("q Quit"));
                app.overlay = Some(Overlay::Help);
                assert!(render_text(&app, w, h).contains("Keyboard help"));
                app.overlay = Some(Overlay::Wallet);
                assert!(render_text(&app, w, h).contains("Wallet share counters"));
                app.overlay = None;
            }
        }
        assert!(render_text(&app, 8, 2).contains("q Quit"));
    }

    #[test]
    fn wide_overview_folds_share_counters_into_the_wallet_rail() {
        let app = App::default();
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("Wallet and payout"));
        assert!(screen.contains("242,993"), "share counters stay visible");
        assert!(
            !screen.contains("Wallet share counters"),
            "counters belong to the wallet rail, not a separate strip"
        );
    }

    #[test]
    fn clock_labels_separate_capture_time_from_window_end() {
        let app = App::default();
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("DEMO · captured 06 Dec 05:55 UTC"));
        assert!(screen.contains("HashVault · ends 06 Dec 06:12 UTC"));
    }

    #[test]
    fn worker_state_renders_as_a_bounded_chip_in_both_tables() {
        let mut app = App::default();
        let screen = render_text(&app, 144, 40);
        assert!(
            screen.contains("[● Online ]"),
            "roster chip with state mark"
        );

        app.route = Route::Workers;
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("[● Online ]"), "workers roster chip");
        assert!(screen.contains("[ Online ]"), "inspector chip");
    }

    #[test]
    fn workers_panels_group_rows_and_summarize_the_fleet() {
        let mut app = App::default();
        app.route = Route::Workers;
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("Averages") && screen.contains("Shares and timing"));
        assert!(
            screen.contains("24h rate"),
            "sparkline section fills the panel"
        );
        assert!(screen.contains("Fleet shares"));
        assert!(
            screen.contains("77,345"),
            "valid shares total across the fleet"
        );
        assert!(screen.contains("99.66%"), "fleet share quality");
        assert!(
            screen.contains("Share quality"),
            "per-worker quality in inspector"
        );
    }

    #[test]
    fn live_draft_filter_shows_a_match_count_and_demo_hints_the_wallet_env() {
        let mut app = App::default();
        app.route = Route::Workers;
        app.handle_key(
            crossterm::event::KeyEvent::new(
                KeyCode::Char('/'),
                crossterm::event::KeyModifiers::NONE,
            ),
            Profile::Wide,
        );
        app.handle_key(
            crossterm::event::KeyEvent::new(
                KeyCode::Char('w'),
                crossterm::event::KeyModifiers::NONE,
            ),
            Profile::Wide,
        );
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("2 matches"), "draft match count is live");
        assert!(
            screen.contains("set HASHVAULT_WALLET for live data"),
            "demo footer hint at wide sizes"
        );
        let narrow = render_text(&app, 64, 20);
        assert!(
            !narrow.contains("set HASHVAULT_WALLET for live data"),
            "narrow footers stay clear"
        );
    }

    #[test]
    fn wallet_panel_estimates_the_payout_and_fresh_fleet_shows_age() {
        let mut app = App::default();
        let screen = render_text(&app, 144, 40);
        assert!(
            screen.contains("Payout ETA") && screen.contains("~5d 10h"),
            "ETA from the credited rate against the threshold"
        );
        app.route = Route::Workers;
        let screen = render_text(&app, 144, 40);
        assert!(
            screen.contains(" ago"),
            "fresh fleet breakdown carries the report age"
        );
    }

    #[test]
    fn terminal_title_carries_rate_fleet_and_demo_state() {
        let app = App::default();
        assert_eq!(
            terminal_title(&app),
            "HashVault · demo · 10.08 kH/s · 2 / 2 online"
        );
    }

    #[test]
    fn status_note_replaces_the_demo_hint_until_the_next_key() {
        let mut app = App::default();
        app.set_status_note("exported history-24h.csv".into());
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("exported history-24h.csv"));
        assert!(
            !screen.contains("set HASHVAULT_WALLET for live data"),
            "the note outranks the demo hint"
        );
        app.handle_key(
            crossterm::event::KeyEvent::new(KeyCode::Tab, crossterm::event::KeyModifiers::NONE),
            Profile::Wide,
        );
        let screen = render_text(&app, 144, 40);
        assert!(
            screen.contains("set HASHVAULT_WALLET for live data"),
            "the next key clears the note"
        );
    }

    #[test]
    fn help_overlay_groups_shortcuts_by_tab() {
        let mut app = App::default();
        app.overlay = Some(Overlay::Help);
        let screen = render_text(&app, 144, 40);
        assert!(screen.contains("Global"));
        assert!(screen.contains("Overview"));
        assert!(screen.contains("Workers"));
        assert!(screen.contains("History"));
        assert!(screen.contains("e/E Export"));
    }

    #[test]
    fn render_publishes_tab_and_roster_hits() {
        let app = App::default();
        let mut terminal = Terminal::new(TestBackend::new(144, 40)).unwrap();
        let mut presentation = Presentation::default();
        terminal
            .draw(|frame| {
                presentation = render(frame, &app, Profile::Wide, CellStyle::Braille);
            })
            .unwrap();
        let routes: Vec<Route> = presentation
            .hits
            .iter()
            .filter_map(|hit| match hit.action {
                HitAction::Route(route) => Some(route),
                _ => None,
            })
            .collect();
        assert_eq!(routes, [Route::Overview, Route::Workers, Route::History]);
        assert!(
            presentation
                .hits
                .iter()
                .any(|hit| matches!(hit.action, HitAction::Select { .. }))
        );
    }
}
