use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::ui::layout::Profile;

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
pub(crate) enum Mode {
    #[default]
    Collective,
    Solo,
}

impl Mode {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Collective => "Collective",
            Self::Solo => "Solo",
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    fn step(self, forward: bool) -> Self {
        match (self, forward) {
            (Self::Day, true) | (Self::Month, false) => Self::Week,
            (Self::Week, true) => Self::Month,
            (Self::Week, false) => Self::Day,
            _ => self,
        }
    }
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
    overview_focus: Pane,
    workers_focus: Pane,
    worker_history_focus: Pane,
    wallet_ranges: [Range; 2],
    worker_ranges: [Range; 2],
}

impl Default for App {
    fn default() -> Self {
        Self {
            route: Route::Overview,
            mode: Mode::Collective,
            history_scope: HistoryScope::Wallet,
            overlay: None,
            overview_focus: Pane::Roster,
            workers_focus: Pane::Roster,
            worker_history_focus: Pane::Catalogue,
            wallet_ranges: [Range::default(); 2],
            worker_ranges: [Range::default(); 2],
        }
    }
}

impl App {
    pub(crate) fn focus(&self) -> Pane {
        match (self.route, self.history_scope) {
            (Route::Overview, _) => self.overview_focus,
            (Route::Workers, _) => self.workers_focus,
            (Route::History, HistoryScope::Wallet) => Pane::Chart,
            (Route::History, HistoryScope::Worker) => self.worker_history_focus,
        }
    }

    pub(crate) fn range(&self) -> Range {
        self.ranges()[usize::from(self.mode == Mode::Solo)]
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
                let index = usize::from(self.mode == Mode::Solo);
                if self.uses_worker_history() {
                    self.worker_ranges[index] = next;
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
                self.workers_focus = Pane::Roster;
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

    fn ranges(&self) -> &[Range; 2] {
        if self.uses_worker_history() {
            &self.worker_ranges
        } else {
            &self.wallet_ranges
        }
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
        assert_eq!((app.route, app.focus()), (Route::Workers, Pane::Roster));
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
