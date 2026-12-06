pub(crate) mod layout;
mod theme;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

use crate::app::{App, HistoryScope, Overlay, Pane, Range, Route};
use layout::Profile;
use theme::*;

pub(crate) fn render(frame: &mut Frame<'_>, app: &App, profile: Profile) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(INK).fg(TEXT)),
        area,
    );
    if profile == Profile::BelowMinimum {
        below_minimum(frame, area, app.route);
        return;
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(area);
    header_bar(frame, header, app);
    let body = body.inner(Margin::new(
        if profile == Profile::Stacked { 1 } else { 2 },
        0,
    ));
    let modal = app.overlay.is_some() || app.inspector_overlay(profile);
    match app.route {
        Route::Overview => overview(frame, body, app, profile),
        Route::Workers => workers(frame, body, app, profile, modal),
        Route::History => history(frame, body, app, profile),
    }
    footer_bar(frame, footer, app, profile);
    if let Some(overlay) = app.overlay {
        overlay_body(frame, area, overlay);
    } else if app.inspector_overlay(profile) {
        let region = layout::centered(area, 66, 12);
        frame.render_widget(Clear, region);
        inspector(frame, region, true);
    }
}

fn header_bar(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let [nav, divider, context] = Layout::vertical([Constraint::Length(1); 3]).areas(area);
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), area);
    let nav = nav.inner(Margin::new(1, 0));
    let [links, source] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(6)]).areas(nav);
    let mut items = vec![
        Span::styled(" HV ", bold(INK).bg(ORANGE)),
        Span::styled("  HashVault ", bold(TEXT)),
    ];
    if nav.width >= 104 {
        items.push(Span::styled(" / MONERO     ", Style::default().fg(MUTED)));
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
        items.push(Span::styled(label, style));
        items.push(Span::raw(" "));
    }
    frame.render_widget(Paragraph::new(Line::from(items)), links);
    frame.render_widget(
        Paragraph::new("SHELL")
            .style(bold(AMBER))
            .alignment(Alignment::Right),
        source,
    );
    rule(frame, divider);
    let [wallet, mode] = Layout::horizontal([Constraint::Min(0), Constraint::Length(21)])
        .areas(context.inner(Margin::new(2, 0)));
    text(frame, wallet, "Wallet —", MUTED);
    frame.render_widget(
        Paragraph::new(format!("[m] {}", app.mode.title()))
            .style(Style::default().fg(MUTED))
            .alignment(Alignment::Right),
        mode,
    );
}

fn overview(frame: &mut Frame<'_>, area: Rect, app: &App, profile: Profile) {
    let chart_focused = app.focus() == Pane::Chart && app.overlay.is_none();
    let roster_focused = app.focus() == Pane::Roster && app.overlay.is_none();
    if profile == Profile::Stacked {
        let [hero, plot, strip, roster] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(1),
            Constraint::Length(5),
        ])
        .areas(area);
        let inside = panel(frame, hero, "Hashrate", ORANGE, false);
        let current = format!("{}  — kH/s", app.mode.title());
        let [now, average, fleet] = Layout::horizontal([
            Constraint::Percentage(39),
            Constraint::Percentage(31),
            Constraint::Percentage(30),
        ])
        .areas(inside.inner(Margin::new(1, 0)));
        frame.render_widget(Paragraph::new(current).style(bold(ORANGE)), now);
        text(frame, average, "3h — kH/s", MUTED);
        text(frame, fleet, "— reported", MUTED);
        render_chart(
            frame,
            plot,
            app.range(),
            HistoryScope::Wallet,
            chart_focused,
        );
        text(
            frame,
            strip.inner(Margin::new(1, 0)),
            if chart_focused {
                "No chart samples   w Wallet"
            } else {
                "Confirmed — XMR   w Wallet"
            },
            MUTED,
        );
        render_roster(frame, roster, roster_focused, profile);
        return;
    }

    let is_wide = profile == Profile::Wide;
    let spacious = is_wide && area.height >= 30;
    let [_, metrics, _, mid, _, roster] = Layout::vertical([
        Constraint::Length(if spacious { 2 } else { 1 }),
        Constraint::Length(if is_wide { 6 } else { 5 }),
        Constraint::Length(1),
        Constraint::Min(9),
        Constraint::Length(1),
        Constraint::Length(if spacious {
            9
        } else if is_wide {
            7
        } else {
            5
        }),
    ])
    .areas(area);
    let cards: [Rect; 4] = Layout::horizontal([
        Constraint::Percentage(34),
        Constraint::Percentage(19),
        Constraint::Percentage(19),
        Constraint::Percentage(28),
    ])
    .spacing(1)
    .areas(metrics);
    let title = format!("{} hashrate", app.mode.title());
    for (i, (title, value)) in [
        (title.as_str(), "— kH/s"),
        ("3h average", "— kH/s"),
        ("24h average", "— kH/s"),
        ("Reported fleet", "— reported"),
    ]
    .into_iter()
    .enumerate()
    {
        let accent = if i == 0 { ORANGE } else { TEXT };
        let inside = panel(frame, cards[i], title, accent, false).inner(Margin::new(1, 0));
        // Keep the value slot two rows tall for the planned Kitty headline treatment.
        let [slot, _] = Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(inside);
        frame.render_widget(Paragraph::new(value).style(bold(accent)), slot);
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
    render_chart(
        frame,
        plot,
        app.range(),
        HistoryScope::Wallet,
        chart_focused,
    );
    if is_wide {
        let counters_height = if rail.height >= 14 { 7 } else { 5 };
        let [wallet, counters] =
            Layout::vertical([Constraint::Min(5), Constraint::Length(counters_height)])
                .spacing(1)
                .areas(rail);
        wallet_panel(frame, wallet, false);
        wallet_shares(frame, counters);
    } else {
        wallet_panel(frame, rail, false);
    }
    render_roster(frame, roster, roster_focused, profile);
}

fn workers(frame: &mut Frame<'_>, area: Rect, app: &App, profile: Profile, modal: bool) {
    let [_, summary, _, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(area);
    let summary = panel(frame, summary, "Current fleet", TEXT, false);
    text(
        frame,
        summary.inner(Margin::new(1, 0)),
        "— reported   — online   — offline",
        MUTED,
    );
    if profile == Profile::Wide {
        let [roster, details] =
            Layout::horizontal([Constraint::Percentage(61), Constraint::Percentage(39)])
                .spacing(1)
                .areas(body);
        render_roster(
            frame,
            roster,
            !modal && app.focus() == Pane::Roster,
            profile,
        );
        inspector(frame, details, !modal && app.focus() == Pane::Inspector);
    } else {
        render_roster(frame, body, !modal, profile);
    }
}

fn history(frame: &mut Frame<'_>, area: Rect, app: &App, profile: Profile) {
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
        render_chart(frame, body, app.range(), HistoryScope::Wallet, plot_focus);
        return;
    }

    let [catalogue, plot] = if profile == Profile::Wide {
        Layout::horizontal([Constraint::Length(37), Constraint::Min(0)])
            .spacing(1)
            .areas(body)
    } else {
        Layout::vertical([Constraint::Length(4), Constraint::Min(0)])
            .spacing(1)
            .areas(body)
    };
    let records = panel(
        frame,
        catalogue,
        "Recorded workers",
        TEXT,
        app.focus() == Pane::Catalogue && app.overlay.is_none(),
    );
    text(
        frame,
        records.inner(Margin::new(1, 0)),
        "No worker records loaded",
        MUTED,
    );
    render_chart(frame, plot, app.range(), HistoryScope::Worker, plot_focus);
}

fn render_chart(
    frame: &mut Frame<'_>,
    area: Rect,
    range: Range,
    scope: HistoryScope,
    focused: bool,
) {
    let (title, source, accent) = match scope {
        HistoryScope::Wallet => ("Wallet hashrate history", "Wallet · UTC", ORANGE),
        HistoryScope::Worker => ("Recorded worker hashrate", "Local samples · UTC", CYAN),
    };
    let inside = panel(frame, area, title, accent, focused);
    let [bar, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inside);
    let [source_row, range_row] = Layout::horizontal([Constraint::Min(0), Constraint::Length(19)])
        .areas(bar.inner(Margin::new(1, 0)));
    text(frame, source_row, source, MUTED);
    let choices = Range::ALL.into_iter().map(|choice| {
        if choice == range {
            Span::styled(format!("[{}] ", choice.label()), bold(accent))
        } else {
            Span::styled(format!(" {}  ", choice.label()), Style::default().fg(MUTED))
        }
    });
    frame.render_widget(
        Paragraph::new(Line::from_iter(choices)).alignment(Alignment::Right),
        range_row,
    );

    let label = if scope == HistoryScope::Wallet {
        "No chart data loaded"
    } else {
        "No worker selected"
    };
    let message = layout::centered(body, body.width, 1);
    frame.render_widget(
        Paragraph::new(label)
            .style(Style::default().fg(MUTED))
            .alignment(Alignment::Center),
        message,
    );
}

fn render_roster(frame: &mut Frame<'_>, area: Rect, focused: bool, profile: Profile) {
    let inside = panel(frame, area, "Reported workers", TEXT, focused);
    let [head, content] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inside);
    let columns: &[(u16, &str)] = if profile == Profile::Wide && area.width >= 120 {
        &[
            (23, "Worker"),
            (17, "State"),
            (12, "Now kH/s"),
            (11, "1h kH/s"),
            (9, "Valid"),
            (8, "Invalid"),
            (8, "Stale"),
            (12, "Last share"),
        ]
    } else if profile == Profile::Wide {
        &[
            (32, "Worker"),
            (17, "State"),
            (17, "Now kH/s"),
            (16, "1h kH/s"),
            (18, "Last share"),
        ]
    } else if area.width >= 78 {
        &[
            (34, "Worker"),
            (22, "State"),
            (22, "Now kH/s"),
            (22, "Last share"),
        ]
    } else {
        &[(40, "Worker"), (28, "State"), (32, "Now kH/s")]
    };
    let slots = Layout::horizontal(
        columns
            .iter()
            .map(|(width, _)| Constraint::Percentage(*width)),
    )
    .split(head.inner(Margin::new(1, 0)));
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), head);
    for (slot, (_, label)) in slots.iter().zip(columns) {
        text(frame, *slot, *label, MUTED);
    }
    text(
        frame,
        content.inner(Margin::new(1, 0)),
        "Worker data not loaded",
        MUTED,
    );
}

fn inspector(frame: &mut Frame<'_>, area: Rect, focused: bool) {
    let inside = panel(frame, area, "Worker inspector", TEXT, focused);
    text(
        frame,
        inside.inner(Margin::new(1, 0)),
        "No worker selected",
        MUTED,
    );
}

fn wallet_panel(frame: &mut Frame<'_>, area: Rect, focused: bool) {
    let inside = panel(frame, area, "Wallet and payout   XMR", TEXT, focused);
    empty_value_rows(
        frame,
        inside,
        &["Confirmed", "Unconfirmed", "Threshold", "Payout"],
    );
}

fn wallet_shares(frame: &mut Frame<'_>, area: Rect) {
    let inside = panel(frame, area, "Wallet share counters", TEXT, false);
    empty_value_rows(frame, inside, &["Valid", "Invalid", "Stale"]);
}

fn overlay_body(frame: &mut Frame<'_>, area: Rect, overlay: Overlay) {
    let region = layout::centered(area, 62, 11);
    frame.render_widget(Clear, region);
    match overlay {
        Overlay::Help => {
            let inside = panel(frame, region, "Keyboard help", TEXT, true);
            line_items(
                frame,
                inside,
                &[
                    "1 / 2 / 3    Overview / Workers / History",
                    "Tab / Shift+Tab    Change pane",
                    "Enter    Open the focused view or inspector",
                    "m    Switch mining mode    v    History scope",
                    "[ / ]    Chart range    w    Wallet",
                    "Esc    Close or go back    q / Ctrl+C    Quit",
                ],
            );
        }
        Overlay::Wallet => {
            let [wallet, shares] =
                Layout::vertical([Constraint::Length(6), Constraint::Length(5)]).areas(region);
            wallet_panel(frame, wallet, true);
            wallet_shares(frame, shares);
        }
    }
}

fn footer_bar(frame: &mut Frame<'_>, area: Rect, app: &App, profile: Profile) {
    let [divider, body] = Layout::vertical([Constraint::Length(1); 2]).areas(area);
    rule(frame, divider);
    frame.render_widget(Block::default().style(Style::default().bg(CHROME)), body);
    let hints: &[&str] = if app.overlay.is_some() || app.inspector_overlay(profile) {
        &["Esc Close", "q Quit"]
    } else {
        match (app.route, app.focus()) {
            (Route::Overview, Pane::Roster | Pane::Inspector | Pane::Catalogue) => &[
                "Tab Chart",
                "Enter Workers",
                "q Quit",
                "? Help",
                "w Wallet",
                "[ ] Range",
            ],
            (Route::Overview, Pane::Chart) => &[
                "Tab Workers",
                "Enter History",
                "q Quit",
                "[ ] Range",
                "w Wallet",
                "? Help",
            ],
            (Route::Workers, Pane::Inspector) => {
                &["Tab Workers", "Esc Close", "q Quit", "? Help", "w Wallet"]
            }
            (Route::Workers, _) => &[
                "Tab Inspector",
                "Enter Inspect",
                "q Quit",
                "? Help",
                "w Wallet",
                "Esc Back",
            ],
            (Route::History, Pane::Catalogue) => {
                &["Tab Chart", "Enter Chart", "q Quit", "v Scope", "? Help"]
            }
            (Route::History, _) if app.history_scope == HistoryScope::Worker => &[
                "Tab Catalogue",
                "q Quit",
                "[ ] Range",
                "v Scope",
                "? Help",
                "Esc Back",
            ],
            (Route::History, _) => &[
                "[ ] Range",
                "v Scope",
                "q Quit",
                "? Help",
                "w Wallet",
                "Esc Back",
            ],
        }
    };
    let mut line = String::new();
    for hint in hints {
        let separator = if line.is_empty() { "" } else { "   " };
        if line.len() + separator.len() + hint.len() > usize::from(body.width.saturating_sub(2)) {
            break;
        }
        line.push_str(separator);
        line.push_str(hint);
    }
    text(frame, body.inner(Margin::new(1, 0)), line, MUTED);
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

fn empty_value_rows(frame: &mut Frame<'_>, area: Rect, labels: &[&str]) {
    let area = area.inner(Margin::new(1, 0));
    let [names, values] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    for (row, label) in (0..names.height).zip(labels) {
        text(
            frame,
            Rect::new(names.x, names.y + row, names.width, 1),
            *label,
            MUTED,
        );
        text(
            frame,
            Rect::new(values.x, values.y + row, values.width, 1),
            "—",
            TEXT,
        );
    }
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
            .draw(|frame| render(frame, app, Profile::from_size(width, height)))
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
                assert!(screen.contains("SHELL") && screen.contains("q Quit"));
                app.overlay = Some(Overlay::Help);
                assert!(render_text(&app, w, h).contains("Keyboard help"));
                app.overlay = Some(Overlay::Wallet);
                assert!(render_text(&app, w, h).contains("Wallet share counters"));
                app.overlay = None;
            }
        }
        assert!(render_text(&app, 8, 2).contains("q Quit"));
    }
}
