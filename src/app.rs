use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(crate) use crate::data::Range;

use crate::{
    data::{Demo, Mode, Sample, Series, Worker},
    ui::layout::Profile,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    #[default]
    Overview,
    Workers,
    History,
}

impl Route {
    pub(crate) const ALL: [Self; 3] = [Self::Overview, Self::Workers, Self::History];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Workers => "Workers",
            Self::History => "History",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum HistoryScope {
    #[default]
    Wallet,
    Worker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pane {
    Chart,
    Roster,
    Inspector,
    Catalogue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Overlay {
    Help,
    Wallet,
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum ChartKey {
    Wallet(Mode, Range),
    Worker(Mode, Range, String),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Response {
    Quit,
    Redraw,
    Unchanged,
}

pub(crate) struct App {
    pub(crate) route: Route,
    pub(crate) mode: Mode,
    pub(crate) history_scope: HistoryScope,
    pub(crate) overlay: Option<Overlay>,
    pub(crate) demo: Demo,
    selected_worker: [Option<String>; 2],
    selected_history: [Option<String>; 2],
    overview_focus: Pane,
    workers_focus: Pane,
    worker_history_focus: Pane,
    wallet_ranges: [Range; 2],
    worker_ranges: HashMap<(Mode, String), Range>,
    empty_worker_ranges: [Range; 2],
    chart_selection: HashMap<ChartKey, u64>,
}

impl App {
    pub(crate) fn new(demo: Demo) -> Self {
        let mut app = Self {
            route: Route::Overview,
            mode: Mode::Collective,
            history_scope: HistoryScope::Wallet,
            overlay: None,
            demo,
            selected_worker: [None, None],
            selected_history: [None, None],
            overview_focus: Pane::Roster,
            workers_focus: Pane::Roster,
            worker_history_focus: Pane::Catalogue,
            wallet_ranges: [Range::default(); 2],
            worker_ranges: HashMap::new(),
            empty_worker_ranges: [Range::Day; 2],
            chart_selection: HashMap::new(),
        };
        app.sync_selections();
        app
    }

    pub(crate) fn selected_worker(&self) -> Option<&Worker> {
        let name = self.selected_worker[self.mode.index()].as_deref()?;
        self.demo
            .roster(self.mode)
            .rows()
            .iter()
            .find(|worker| worker.name == name)
    }

    pub(crate) fn selected_history(&self) -> Option<&str> {
        self.selected_history[self.mode.index()].as_deref()
    }

    fn sync_selections(&mut self) {
        if self.demo.awaiting_first_response() {
            return;
        }
        for mode in Mode::ALL {
            let roster = self.demo.roster(mode);
            let selected = &mut self.selected_worker[mode.index()];
            if !roster
                .rows()
                .iter()
                .any(|worker| Some(worker.name.as_str()) == selected.as_deref())
            {
                if mode == self.mode && selected.is_some() {
                    self.workers_focus = Pane::Roster;
                }
                *selected = roster.rows().first().map(|worker| worker.name.clone());
            }
            let selected = &mut self.selected_history[mode.index()];
            if !roster
                .records
                .iter()
                .any(|worker| Some(worker.name.as_str()) == selected.as_deref())
            {
                *selected = roster.records.first().map(|worker| worker.name.clone());
            }
        }
    }

    fn move_selection(&mut self, down: bool) -> Response {
        let roster = self.demo.roster(self.mode);
        let index = self.mode.index();
        let (names, selected) = match self.focus() {
            Pane::Roster => (
                roster
                    .rows()
                    .iter()
                    .map(|worker| worker.name.as_str())
                    .collect::<Vec<_>>(),
                &mut self.selected_worker[index],
            ),
            Pane::Catalogue => (
                roster
                    .records
                    .iter()
                    .map(|worker| worker.name.as_str())
                    .collect::<Vec<_>>(),
                &mut self.selected_history[index],
            ),
            _ => return Response::Unchanged,
        };
        let Some(current) = names
            .iter()
            .position(|name| Some(*name) == selected.as_deref())
        else {
            return Response::Unchanged;
        };
        let next = if down {
            (current + 1).min(names.len() - 1)
        } else {
            current.saturating_sub(1)
        };
        if next == current {
            return Response::Unchanged;
        }
        *selected = Some(names[next].to_owned());
        Response::Redraw
    }

    fn open_worker_history(&mut self) -> Response {
        let Some(name) = self.selected_worker().map(|worker| worker.name.clone()) else {
            return Response::Unchanged;
        };
        self.selected_history[self.mode.index()] = Some(name);
        self.history_scope = HistoryScope::Worker;
        self.worker_history_focus = Pane::Chart;
        self.switch(Route::History)
    }

    pub(crate) fn focus(&self) -> Pane {
        match (self.route, self.history_scope) {
            (Route::Overview, _) => self.overview_focus,
            (Route::Workers, _) => self.workers_focus,
            (Route::History, HistoryScope::Wallet) => Pane::Chart,
            (Route::History, HistoryScope::Worker) => self.worker_history_focus,
        }
    }

    pub(crate) fn range(&self) -> Range {
        if self.uses_worker_history() {
            self.worker_range()
        } else {
            self.wallet_ranges[self.mode.index()]
        }
    }

    fn worker_range(&self) -> Range {
        self.selected_history()
            .and_then(|name| {
                self.worker_ranges
                    .get(&(self.mode, name.to_owned()))
                    .copied()
            })
            .unwrap_or(self.empty_worker_ranges[self.mode.index()])
    }

    fn chart_key(&self, scope: HistoryScope) -> Option<ChartKey> {
        match scope {
            HistoryScope::Wallet => Some(ChartKey::Wallet(
                self.mode,
                self.wallet_ranges[self.mode.index()],
            )),
            HistoryScope::Worker => Some(ChartKey::Worker(
                self.mode,
                self.worker_range(),
                self.selected_history()?.to_owned(),
            )),
        }
    }

    pub(crate) fn chart(&self, scope: HistoryScope) -> (Series<'_>, Option<Sample>) {
        let series = match scope {
            HistoryScope::Wallet => self
                .demo
                .wallet_chart(self.mode, self.wallet_ranges[self.mode.index()]),
            HistoryScope::Worker => {
                self.demo
                    .worker_chart(self.mode, self.worker_range(), self.selected_history())
            }
        };
        let cursor = self
            .chart_key(scope)
            .and_then(|key| self.chart_selection.get(&key).copied());
        let selected = series.select(cursor);
        (series, selected)
    }

    fn move_chart_selection(&mut self, forward: bool) -> Response {
        let scope = if self.uses_worker_history() {
            HistoryScope::Worker
        } else {
            HistoryScope::Wallet
        };
        let Some(key) = self.chart_key(scope) else {
            return Response::Unchanged;
        };
        let (series, selected) = self.chart(scope);
        let next = selected.and_then(|sample| series.adjacent(sample.ts, forward));
        if let Some(sample) = next {
            self.chart_selection.insert(key, sample.ts);
            Response::Redraw
        } else {
            Response::Unchanged
        }
    }

    pub(crate) fn inspector_overlay(&self, profile: Profile) -> bool {
        self.route == Route::Workers
            && self.workers_focus == Pane::Inspector
            && profile != Profile::Wide
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent, profile: Profile) -> Response {
        let code = key.code;
        if (code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL)
            || (code == KeyCode::Char('q') && key.modifiers.is_empty())
        {
            return Response::Quit;
        }
        if profile == Profile::BelowMinimum
            || !(key.modifiers.is_empty()
                || (key.modifiers == KeyModifiers::SHIFT
                    && matches!(code, KeyCode::BackTab | KeyCode::Tab | KeyCode::Char('?'))))
        {
            return Response::Unchanged;
        }
        if self.overlay.is_some() || self.inspector_overlay(profile) {
            if self.overlay.is_none() && code == KeyCode::Char('h') {
                return self.open_worker_history();
            }
            if code == KeyCode::Esc {
                if self.overlay.take().is_none() {
                    self.workers_focus = Pane::Roster;
                }
                return Response::Redraw;
            }
            return Response::Unchanged;
        }

        match code {
            KeyCode::Char('1') => self.switch(Route::Overview),
            KeyCode::Char('2') => self.switch(Route::Workers),
            KeyCode::Char('3') => self.switch(Route::History),
            KeyCode::Tab | KeyCode::BackTab => self.toggle_focus(),
            KeyCode::Enter => self.enter(),
            KeyCode::Left | KeyCode::Right if self.focus() == Pane::Chart => {
                self.move_chart_selection(code == KeyCode::Right)
            }
            KeyCode::Up | KeyCode::Down => self.move_selection(code == KeyCode::Down),
            KeyCode::Char('h') if matches!(self.focus(), Pane::Roster | Pane::Inspector) => {
                self.open_worker_history()
            }
            KeyCode::Char('d' | 'r') => {
                if code == KeyCode::Char('d') {
                    self.demo.next();
                } else {
                    self.demo.reset();
                }
                if !self.demo.replaying() {
                    self.chart_selection
                        .retain(|key, _| matches!(key, ChartKey::Wallet(..)));
                }
                self.sync_selections();
                Response::Redraw
            }
            KeyCode::Esc
                if self.route == Route::Workers && self.workers_focus == Pane::Inspector =>
            {
                self.workers_focus = Pane::Roster;
                Response::Redraw
            }
            KeyCode::Esc => self.switch(Route::Overview),
            KeyCode::Char('?') => {
                self.overlay = Some(Overlay::Help);
                Response::Redraw
            }
            KeyCode::Char('w') => {
                self.overlay = Some(Overlay::Wallet);
                Response::Redraw
            }
            KeyCode::Char('m') => {
                self.mode = match self.mode {
                    Mode::Collective => Mode::Solo,
                    Mode::Solo => Mode::Collective,
                };
                Response::Redraw
            }
            KeyCode::Char('v') if self.route == Route::History => {
                self.history_scope = match self.history_scope {
                    HistoryScope::Wallet => HistoryScope::Worker,
                    HistoryScope::Worker => HistoryScope::Wallet,
                };
                Response::Redraw
            }
            KeyCode::Char('[' | ']') if self.route != Route::Workers => {
                let current = self.range();
                let next = current.step(code == KeyCode::Char(']'));
                if current == next {
                    return Response::Unchanged;
                }
                let index = self.mode.index();
                if self.uses_worker_history() {
                    if let Some(name) = self.selected_history().map(str::to_owned) {
                        self.worker_ranges.insert((self.mode, name), next);
                    } else {
                        self.empty_worker_ranges[index] = next;
                    }
                } else {
                    self.wallet_ranges[index] = next;
                }
                Response::Redraw
            }
            _ => Response::Unchanged,
        }
    }

    fn switch(&mut self, route: Route) -> Response {
        if self.route == route {
            return Response::Unchanged;
        }
        self.route = route;
        Response::Redraw
    }

    fn toggle_focus(&mut self) -> Response {
        match (self.route, self.focus()) {
            (Route::Overview, Pane::Chart) => self.overview_focus = Pane::Roster,
            (Route::Overview, _) => self.overview_focus = Pane::Chart,
            (Route::Workers, Pane::Inspector) => self.workers_focus = Pane::Roster,
            (Route::Workers, _) => self.workers_focus = Pane::Inspector,
            (Route::History, Pane::Catalogue) => self.worker_history_focus = Pane::Chart,
            (Route::History, _) if self.uses_worker_history() => {
                self.worker_history_focus = Pane::Catalogue;
            }
            _ => return Response::Unchanged,
        }
        Response::Redraw
    }

    fn enter(&mut self) -> Response {
        match (self.route, self.focus()) {
            (Route::Overview, Pane::Chart) => {
                self.history_scope = HistoryScope::Wallet;
                self.switch(Route::History)
            }
            (Route::Overview, _) => {
                self.workers_focus = if self.selected_worker().is_some() {
                    Pane::Inspector
                } else {
                    Pane::Roster
                };
                self.switch(Route::Workers)
            }
            (Route::Workers, Pane::Roster) => {
                self.workers_focus = Pane::Inspector;
                Response::Redraw
            }
            (Route::History, Pane::Catalogue) => {
                self.worker_history_focus = Pane::Chart;
                Response::Redraw
            }
            _ => Response::Unchanged,
        }
    }

    fn uses_worker_history(&self) -> bool {
        self.route == Route::History && self.history_scope == HistoryScope::Worker
    }
}

#[cfg(test)]
impl Default for App {
    fn default() -> Self {
        Self::new(Demo::load().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(app: &mut App, code: KeyCode) -> Response {
        app.handle_key(KeyEvent::new(code, KeyModifiers::NONE), Profile::Wide)
    }

    #[test]
    fn tabs_and_enter_keep_focus_by_route() {
        let mut app = App::default();
        assert_eq!(app.focus(), Pane::Roster);
        key(&mut app, KeyCode::Tab);
        assert_eq!(app.focus(), Pane::Chart);
        key(&mut app, KeyCode::Enter);
        assert_eq!((app.route, app.focus()), (Route::History, Pane::Chart));
        key(&mut app, KeyCode::Char('1'));
        assert_eq!(app.focus(), Pane::Chart);
        app.handle_key(
            KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT),
            Profile::Wide,
        );
        assert_eq!(app.focus(), Pane::Roster);
        key(&mut app, KeyCode::Enter);
        assert_eq!((app.route, app.focus()), (Route::Workers, Pane::Inspector));
    }

    #[test]
    fn overlays_and_stacked_inspector_keep_input_and_restore_focus() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));
        key(&mut app, KeyCode::Enter);
        assert!(!app.inspector_overlay(Profile::Wide));
        assert!(app.inspector_overlay(Profile::Stacked));
        assert_eq!(
            app.handle_key(KeyEvent::from(KeyCode::Tab), Profile::Stacked),
            Response::Unchanged
        );
        assert_eq!(app.focus(), Pane::Inspector);

        key(&mut app, KeyCode::Char('?'));
        key(&mut app, KeyCode::Char('1'));
        assert_eq!(app.route, Route::Workers);
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.focus(), Pane::Inspector);
        app.handle_key(KeyEvent::from(KeyCode::Esc), Profile::Stacked);
        assert_eq!(app.focus(), Pane::Roster);
    }

    #[test]
    fn undersized_input_leaves_scope_mode_range_and_focus_intact() {
        let mut app = App::default();
        for code in ['3', 'm', 'v', ']', ']'] {
            key(&mut app, KeyCode::Char(code));
        }
        key(&mut app, KeyCode::Tab);
        for code in [
            KeyCode::Char('1'),
            KeyCode::Char('m'),
            KeyCode::Tab,
            KeyCode::Esc,
        ] {
            assert_eq!(
                app.handle_key(KeyEvent::from(code), Profile::BelowMinimum),
                Response::Unchanged
            );
        }
        assert_eq!(app.route, Route::History);
        assert_eq!(app.mode, Mode::Solo);
        assert_eq!(app.history_scope, HistoryScope::Worker);
        assert_eq!(app.focus(), Pane::Chart);
        assert_eq!(app.range(), Range::Month);
        assert_eq!(
            app.handle_key(KeyEvent::from(KeyCode::Char('q')), Profile::BelowMinimum),
            Response::Quit
        );
    }

    #[test]
    fn a_removed_current_selection_is_still_selectable_in_history() {
        let mut app = App::default();
        assert_eq!(app.selected_worker().unwrap().name, "worker-01");
        for _ in 0..3 {
            key(&mut app, KeyCode::Char('d'));
        }
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
        key(&mut app, KeyCode::Char('3'));
        key(&mut app, KeyCode::Char('v'));
        assert_eq!(app.selected_history(), Some("worker-01"));
        assert_eq!(key(&mut app, KeyCode::Enter), Response::Redraw);
        assert_eq!(app.focus(), Pane::Chart);
    }

    #[test]
    fn cold_start_preview_does_not_drop_playback_selections() {
        let mut app = App::default();
        for _ in 0..5 {
            key(&mut app, KeyCode::Char('d'));
        }
        key(&mut app, KeyCode::Down);
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
        key(&mut app, KeyCode::Char('h'));
        assert_eq!(app.selected_history(), Some("worker-02"));
        key(&mut app, KeyCode::Char('d'));
        assert!(app.selected_worker().is_none());
        key(&mut app, KeyCode::Char('d'));
        assert_eq!(app.selected_history(), Some("worker-02"));
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
    }

    #[test]
    fn wallet_cursor_moves_over_captured_values_and_is_shared_across_routes() {
        let mut app = App::default();
        let last = app.chart(HistoryScope::Wallet).1.unwrap();
        assert_eq!(last.rate, Some(5_368));
        key(&mut app, KeyCode::Tab);
        assert_eq!(key(&mut app, KeyCode::Left), Response::Redraw);
        let picked = app.chart(HistoryScope::Wallet).1.unwrap();
        assert_eq!(picked.rate, Some(5_698));
        assert_eq!(last.ts - picked.ts, 30_000);
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.route, Route::History);
        assert_eq!(app.chart(HistoryScope::Wallet).1, Some(picked));
        key(&mut app, KeyCode::Char(']'));
        assert_ne!(app.chart(HistoryScope::Wallet).1, Some(picked));
        key(&mut app, KeyCode::Char('['));
        assert_eq!(app.chart(HistoryScope::Wallet).1, Some(picked));
    }

    #[test]
    fn wallet_range_is_shared_with_overview_but_separate_by_mode() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char(']'));
        key(&mut app, KeyCode::Char('3'));
        assert_eq!(app.range(), Range::Week);
        key(&mut app, KeyCode::Char('m'));
        assert_eq!(app.range(), Range::Day);
        key(&mut app, KeyCode::Char('m'));
        key(&mut app, KeyCode::Char('v'));
        assert_eq!(app.range(), Range::Day);
        key(&mut app, KeyCode::Char('v'));
        assert_eq!(app.range(), Range::Week);
    }
}
