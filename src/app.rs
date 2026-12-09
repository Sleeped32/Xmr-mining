use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use unicode_segmentation::UnicodeSegmentation;

pub(crate) use crate::data::Range;

use crate::{
    data::{DashboardData, Mode, Sample, Series, Worker},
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

struct FilterEdit {
    draft: String,
    previous_focus: Pane,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Response {
    Quit,
    Redraw,
    Unchanged,
    Copy(String),
    Export(crate::data::export::ExportFormat),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Sort {
    #[default]
    Reported,
    Name,
    Rate,
    LastShare,
    Stale,
}

impl Sort {
    fn step(self) -> Self {
        match self {
            Self::Reported => Self::Name,
            Self::Name => Self::Rate,
            Self::Rate => Self::LastShare,
            Self::LastShare => Self::Stale,
            Self::Stale => Self::Reported,
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Reported => "Reported workers",
            Self::Name => "Workers by name",
            Self::Rate => "Workers by rate",
            Self::LastShare => "Workers by last share",
            Self::Stale => "Workers by stale",
        }
    }
}

pub(crate) struct App {
    pub(crate) route: Route,
    pub(crate) mode: Mode,
    pub(crate) history_scope: HistoryScope,
    pub(crate) overlay: Option<Overlay>,
    pub(crate) data: DashboardData,
    selected_worker: [Option<String>; 2],
    selected_filtered_worker: [Option<String>; 2],
    selected_history: [Option<String>; 2],
    worker_filter: [String; 2],
    archive_filter: [String; 2],
    filter_edit: Option<FilterEdit>,
    overview_focus: Pane,
    workers_focus: Pane,
    worker_history_focus: Pane,
    wallet_ranges: [Range; 2],
    worker_ranges: HashMap<(Mode, String), Range>,
    empty_worker_ranges: [Range; 2],
    chart_selection: HashMap<ChartKey, u64>,
    pub(crate) roster_sort: Sort,
    pub(crate) paused: bool,
    pub(crate) status_note: Option<String>,
}

impl App {
    pub(crate) fn new(data: impl Into<DashboardData>) -> Self {
        let mut app = Self {
            route: Route::Overview,
            mode: Mode::Collective,
            history_scope: HistoryScope::Wallet,
            overlay: None,
            data: data.into(),
            selected_worker: [None, None],
            selected_filtered_worker: [None, None],
            selected_history: [None, None],
            worker_filter: Default::default(),
            archive_filter: Default::default(),
            filter_edit: None,
            overview_focus: Pane::Roster,
            workers_focus: Pane::Roster,
            worker_history_focus: Pane::Catalogue,
            wallet_ranges: [Range::default(); 2],
            worker_ranges: HashMap::new(),
            empty_worker_ranges: [Range::Day; 2],
            chart_selection: HashMap::new(),
            roster_sort: Sort::default(),
            paused: false,
            status_note: None,
        };
        app.sync_selections();
        app
    }

    pub(crate) fn selected_worker(&self) -> Option<&Worker> {
        let name = self.current_worker_selection().as_deref()?;
        self.data
            .roster(self.mode)
            .rows()
            .iter()
            .find(|worker| worker.name == name)
    }

    pub(crate) fn selected_history(&self) -> Option<&str> {
        self.selected_history[self.mode.index()].as_deref()
    }

    pub(crate) fn roster_query(&self) -> &str {
        if self.route == Route::Workers {
            &self.worker_filter[self.mode.index()]
        } else {
            ""
        }
    }

    fn current_worker_selection(&self) -> &Option<String> {
        let index = self.mode.index();
        if self.roster_query().is_empty() {
            &self.selected_worker[index]
        } else {
            &self.selected_filtered_worker[index]
        }
    }

    pub(crate) fn roster_rows(&self) -> impl Iterator<Item = &Worker> {
        let query = self.roster_query().to_lowercase();
        let mut rows: Vec<&Worker> = self
            .data
            .roster(self.mode)
            .rows()
            .iter()
            .filter(|row| matches_query(&row.name, &query))
            .collect();
        match self.roster_sort {
            Sort::Reported => {}
            Sort::Name => rows.sort_by(|a, b| a.name.cmp(&b.name)),
            Sort::Rate => {
                rows.sort_by(|a, b| b.stats.rate.unwrap_or(0).cmp(&a.stats.rate.unwrap_or(0)))
            }
            Sort::LastShare => rows.sort_by(|a, b| {
                a.stats
                    .last_share
                    .unwrap_or(0)
                    .cmp(&b.stats.last_share.unwrap_or(0))
            }),
            Sort::Stale => rows.sort_by(|a, b| {
                b.stats
                    .stale_shares
                    .unwrap_or(0)
                    .cmp(&a.stats.stale_shares.unwrap_or(0))
            }),
        }
        rows.into_iter()
    }

    pub(crate) fn archive_query(&self) -> &str {
        &self.archive_filter[self.mode.index()]
    }

    pub(crate) fn set_status_note(&mut self, note: String) {
        self.status_note = Some(note);
    }

    pub(crate) fn handle_mouse(
        &mut self,
        event: MouseEvent,
        hits: &[crate::ui::Hit],
        profile: Profile,
    ) -> Response {
        let stepped = match event.kind {
            MouseEventKind::ScrollUp => Some(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
            MouseEventKind::ScrollDown => Some(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
            _ => None,
        };
        if let Some(key) = stepped {
            return self.handle_key(key, profile);
        }
        if !matches!(
            event.kind,
            MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left)
        ) {
            return Response::Unchanged;
        }
        for hit in hits {
            if event.column >= hit.area.x
                && event.column < hit.area.x + hit.area.width
                && event.row >= hit.area.y
                && event.row < hit.area.y + hit.area.height
            {
                return match &hit.action {
                    crate::ui::HitAction::Route(route) => {
                        let route = *route;
                        self.switch(route)
                    }
                    crate::ui::HitAction::Select { first, archive } => {
                        let offset = usize::from(event.row.saturating_sub(hit.area.y));
                        self.select_visible_row(first + offset, *archive)
                    }
                };
            }
        }
        Response::Unchanged
    }

    fn select_visible_row(&mut self, index: usize, archive: bool) -> Response {
        let slot = self.mode.index();
        if archive {
            let names = self.archive_names().collect::<Vec<_>>();
            let Some(name) = names.get(index) else {
                return Response::Unchanged;
            };
            if self.selected_history[slot].as_deref() == Some(*name) {
                return Response::Unchanged;
            }
            self.selected_history[slot] = Some((*name).to_owned());
            return Response::Redraw;
        }
        let rows = self.roster_rows().collect::<Vec<_>>();
        let Some(row) = rows.get(index) else {
            return Response::Unchanged;
        };
        let name = row.name.clone();
        let filtered = !self.roster_query().is_empty();
        let current = if filtered {
            &self.selected_filtered_worker[slot]
        } else {
            &self.selected_worker[slot]
        };
        if current.as_deref() == Some(name.as_str()) {
            return Response::Unchanged;
        }
        let choice = Some(name);
        if filtered {
            self.selected_filtered_worker[slot] = choice;
        } else {
            self.selected_worker[slot] = choice;
        }
        Response::Redraw
    }

    pub(crate) fn filter_match_hint(&self) -> Option<usize> {
        self.filter_edit.as_ref().map(|_| self.filter_match_count())
    }

    fn filter_match_count(&self) -> usize {
        let Some(edit) = self.filter_edit.as_ref() else {
            return 0;
        };
        let query = edit.draft.to_lowercase();
        if self.route == Route::Workers {
            self.data
                .roster(self.mode)
                .rows()
                .iter()
                .filter(|row| matches_query(&row.name, &query))
                .count()
        } else {
            self.data
                .recorded_names(self.mode)
                .filter(|name| matches_query(name, &query))
                .count()
        }
    }

    pub(crate) fn archive_names(&self) -> impl Iterator<Item = &str> {
        let query = self.archive_query().to_lowercase();
        self.data
            .recorded_names(self.mode)
            .filter(move |name| matches_query(name, &query))
    }

    fn sync_selections(&mut self) {
        for mode in Mode::ALL {
            let index = mode.index();
            if !self.data.awaiting_first_response() {
                let names = self
                    .data
                    .roster(mode)
                    .rows()
                    .iter()
                    .map(|row| row.name.as_str());
                let query = self.worker_filter[index].to_lowercase();
                let changed = reconcile_selection(&mut self.selected_worker[index], names.clone());
                let changed_filtered = reconcile_selection(
                    &mut self.selected_filtered_worker[index],
                    names.filter(|name| matches_query(name, &query)),
                );
                let inspector_changed = if query.is_empty() {
                    changed
                } else {
                    changed_filtered
                };
                if mode == self.mode && inspector_changed {
                    self.workers_focus = Pane::Roster;
                }
            }
            let query = self.archive_filter[index].to_lowercase();
            reconcile_selection(
                &mut self.selected_history[index],
                self.data
                    .recorded_names(mode)
                    .filter(|name| matches_query(name, &query)),
            );
        }
    }

    pub(crate) fn tick(&mut self) -> bool {
        if self.paused {
            return false;
        }
        let chart =
            (self.route != Route::Workers && !self.uses_worker_history()).then(|| self.range());
        let updated = self.data.tick(chart);
        if updated {
            self.sync_selections();
        }
        updated
    }

    pub(crate) fn prepare_worker_chart(&mut self) {
        if self.uses_worker_history() {
            let range = self.worker_range();
            if let Some(name) = self.selected_history[self.mode.index()].as_deref() {
                self.data.prepare_worker_chart(self.mode, range, name);
            }
        }
    }

    fn move_selection(&mut self, down: bool) -> Response {
        let index = self.mode.index();
        let (names, selected) = match self.focus() {
            Pane::Roster => (
                self.roster_rows()
                    .map(|row| row.name.as_str())
                    .collect::<Vec<_>>(),
                self.current_worker_selection(),
            ),
            Pane::Catalogue => (
                self.archive_names().collect::<Vec<_>>(),
                &self.selected_history[index],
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
        let choice = Some(names[next].to_owned());
        match self.focus() {
            Pane::Catalogue => self.selected_history[index] = choice,
            Pane::Roster if !self.roster_query().is_empty() => {
                self.selected_filtered_worker[index] = choice
            }
            _ => self.selected_worker[index] = choice,
        }
        Response::Redraw
    }

    fn jump_selection(&mut self, last: bool) -> Response {
        let index = self.mode.index();
        let names = match self.focus() {
            Pane::Roster => self
                .roster_rows()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            Pane::Catalogue => self.archive_names().collect::<Vec<_>>(),
            _ => return Response::Unchanged,
        };
        let selected = match self.focus() {
            Pane::Catalogue => &self.selected_history[index],
            _ => self.current_worker_selection(),
        };
        let target = match names.first() {
            Some(first) if !last => first,
            _ => match names.last() {
                Some(last_name) => last_name,
                None => return Response::Unchanged,
            },
        };
        if Some(*target) == selected.as_deref() {
            return Response::Unchanged;
        }
        let choice = Some(target.to_string());
        match self.focus() {
            Pane::Catalogue => self.selected_history[index] = choice,
            Pane::Roster if !self.roster_query().is_empty() => {
                self.selected_filtered_worker[index] = choice
            }
            _ => self.selected_worker[index] = choice,
        }
        Response::Redraw
    }

    fn filter_active(&self) -> bool {
        let index = self.mode.index();
        (self.route == Route::Workers && !self.worker_filter[index].is_empty())
            || (self.uses_worker_history() && !self.archive_filter[index].is_empty())
    }

    fn clear_active_filter(&mut self) -> Response {
        let index = self.mode.index();
        if self.route == Route::Workers {
            self.worker_filter[index].clear();
        }
        if self.uses_worker_history() {
            self.archive_filter[index].clear();
        }
        self.sync_selections();
        Response::Redraw
    }

    fn open_worker_history(&mut self) -> Response {
        let Some(name) = self.selected_worker().map(|worker| worker.name.clone()) else {
            return Response::Unchanged;
        };
        if !matches_query(&name, &self.archive_query().to_lowercase()) {
            self.archive_filter[self.mode.index()].clear();
        }
        self.selected_history[self.mode.index()] = Some(name);
        self.history_scope = HistoryScope::Worker;
        self.worker_history_focus = Pane::Chart;
        self.switch(Route::History)
    }

    pub(crate) fn filter_draft(&self) -> Option<&str> {
        self.filter_edit.as_ref().map(|edit| edit.draft.as_str())
    }

    fn start_filter(&mut self) -> Response {
        let (query, focus) = if self.route == Route::Workers {
            (self.roster_query(), Pane::Roster)
        } else {
            (self.archive_query(), Pane::Catalogue)
        };
        self.filter_edit = Some(FilterEdit {
            previous_focus: self.focus(),
            draft: query.to_owned(),
        });
        self.set_filter_focus(focus);
        Response::Redraw
    }

    fn set_filter_focus(&mut self, pane: Pane) {
        if self.route == Route::Workers {
            self.workers_focus = pane;
        } else {
            self.worker_history_focus = pane;
        }
    }

    fn filter_key(&mut self, key: KeyEvent) -> Response {
        let edit = self.filter_edit.as_mut().expect("filter edit is active");
        match (key.code, key.modifiers) {
            (KeyCode::Char('u'), KeyModifiers::CONTROL) => edit.draft.clear(),
            (KeyCode::Backspace, KeyModifiers::NONE) => {
                if let Some((pos, _)) = edit.draft.grapheme_indices(true).next_back() {
                    edit.draft.truncate(pos);
                }
            }
            (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) if !c.is_control() => {
                edit.draft.push(c)
            }
            (KeyCode::Enter, KeyModifiers::NONE) => {
                let query = self.filter_edit.take().unwrap().draft.trim().to_owned();
                let index = self.mode.index();
                if self.route == Route::Workers {
                    if !query.is_empty() {
                        self.selected_filtered_worker[index] =
                            self.current_worker_selection().clone();
                    }
                    self.worker_filter[index] = query;
                } else {
                    self.archive_filter[index] = query;
                }
                self.sync_selections();
            }
            (KeyCode::Esc, KeyModifiers::NONE) => {
                let edit = self.filter_edit.take().unwrap();
                self.set_filter_focus(edit.previous_focus);
            }
            _ => return Response::Unchanged,
        }
        Response::Redraw
    }

    pub(crate) fn focus(&self) -> Pane {
        match (self.route, self.history_scope) {
            (Route::Overview, _) => self.overview_focus,
            (Route::Workers, _) if self.selected_worker().is_some() => self.workers_focus,
            (Route::Workers, _) => Pane::Roster,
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
                .data
                .wallet_chart(self.mode, self.wallet_ranges[self.mode.index()]),
            HistoryScope::Worker => {
                self.data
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
        self.prepare_worker_chart();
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
        self.route == Route::Workers && self.focus() == Pane::Inspector && profile != Profile::Wide
    }

    pub(crate) fn archive_picker(&self, profile: Profile) -> bool {
        self.uses_worker_history() && self.focus() == Pane::Catalogue && profile != Profile::Wide
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent, profile: Profile) -> Response {
        let code = key.code;
        if (code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL)
            || (code == KeyCode::Char('q')
                && key.modifiers.is_empty()
                && (self.filter_edit.is_none() || profile == Profile::BelowMinimum))
        {
            return Response::Quit;
        }
        if profile == Profile::BelowMinimum {
            return Response::Unchanged;
        }
        if self.filter_edit.is_some() {
            return self.filter_key(key);
        }
        if !(key.modifiers.is_empty()
            || (key.modifiers == KeyModifiers::SHIFT
                && matches!(
                    code,
                    KeyCode::BackTab | KeyCode::Tab | KeyCode::Char('?' | '/' | 'C' | 'E')
                )))
        {
            return Response::Unchanged;
        }
        self.status_note = None;

        if self.overlay.is_some() || self.inspector_overlay(profile) {
            if self.overlay.is_none() && code == KeyCode::Char('h') {
                return self.open_worker_history();
            }
            if self.overlay.is_none() && code == KeyCode::Char('/') {
                return self.start_filter();
            }
            if code == KeyCode::Esc {
                if self.overlay.take().is_none() {
                    self.workers_focus = Pane::Roster;
                }
                return Response::Redraw;
            }
            return Response::Unchanged;
        }
        if self.archive_picker(profile) {
            return match code {
                KeyCode::Esc | KeyCode::Enter | KeyCode::Tab | KeyCode::BackTab => self.enter(),
                KeyCode::Up | KeyCode::Down => self.move_selection(code == KeyCode::Down),
                KeyCode::Char('/') => self.start_filter(),
                _ => Response::Unchanged,
            };
        }

        match code {
            KeyCode::Char('1') => self.switch(Route::Overview),
            KeyCode::Char('2') => self.switch(Route::Workers),
            KeyCode::Char('3') => self.switch(Route::History),
            KeyCode::Tab | KeyCode::BackTab => self.toggle_focus(),
            KeyCode::Enter => self.enter(),
            KeyCode::Left | KeyCode::Right | KeyCode::Char('h' | 'l')
                if self.focus() == Pane::Chart =>
            {
                self.move_chart_selection(matches!(code, KeyCode::Right | KeyCode::Char('l')))
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Char('j' | 'k') => {
                self.move_selection(matches!(code, KeyCode::Down | KeyCode::Char('j')))
            }
            KeyCode::Char('/') if self.route == Route::Workers || self.uses_worker_history() => {
                self.start_filter()
            }
            KeyCode::Char('h') if matches!(self.focus(), Pane::Roster | Pane::Inspector) => {
                self.open_worker_history()
            }
            KeyCode::Char('g' | 'G') if matches!(self.focus(), Pane::Roster | Pane::Catalogue) => {
                self.jump_selection(code == KeyCode::Char('G'))
            }
            KeyCode::Char('s') => {
                self.roster_sort = self.roster_sort.step();
                Response::Redraw
            }
            KeyCode::Char(' ') => {
                self.paused = !self.paused;
                Response::Redraw
            }
            KeyCode::Char('c') if self.data.wallet().is_some() => {
                let wallet = self.data.wallet().map(str::to_owned);
                match wallet {
                    Some(address) => Response::Copy(address),
                    None => Response::Unchanged,
                }
            }
            KeyCode::Char('C') => match self.selected_worker().map(|worker| worker.name.clone()) {
                Some(name) => Response::Copy(name),
                None => Response::Unchanged,
            },
            KeyCode::Char('e') => Response::Export(crate::data::export::ExportFormat::Csv),
            KeyCode::Char('E') => Response::Export(crate::data::export::ExportFormat::Json),
            KeyCode::Char('d' | 'r') => {
                if !self.data.refresh_or_replay(code == KeyCode::Char('d')) {
                    return Response::Unchanged;
                }
                if self.data.demo().is_some_and(|demo| !demo.replaying()) {
                    self.chart_selection
                        .retain(|key, _| matches!(key, ChartKey::Wallet(..)));
                }
                self.sync_selections();
                Response::Redraw
            }
            KeyCode::Esc if self.route == Route::Workers && self.focus() == Pane::Inspector => {
                self.workers_focus = Pane::Roster;
                Response::Redraw
            }
            KeyCode::Esc if self.filter_active() => self.clear_active_filter(),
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
            (Route::Workers, _) if self.selected_worker().is_some() => {
                self.workers_focus = Pane::Inspector
            }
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
                self.workers_focus =
                    if let Some(name) = self.selected_worker().map(|row| row.name.clone()) {
                        let index = self.mode.index();
                        if matches_query(&name, &self.worker_filter[index].to_lowercase()) {
                            self.selected_filtered_worker[index] = Some(name);
                        } else {
                            self.worker_filter[index].clear();
                        }
                        Pane::Inspector
                    } else {
                        Pane::Roster
                    };
                self.switch(Route::Workers)
            }
            (Route::Workers, Pane::Roster) if self.selected_worker().is_some() => {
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

fn matches_query(name: &str, query: &str) -> bool {
    query.is_empty() || name.to_lowercase().contains(query)
}

fn reconcile_selection<'a>(
    selected: &mut Option<String>,
    mut names: impl Iterator<Item = &'a str>,
) -> bool {
    let first = names.next();
    if first == selected.as_deref() || names.any(|name| Some(name) == selected.as_deref()) {
        return false;
    }
    *selected = first.map(str::to_owned);
    true
}

#[cfg(test)]
impl Default for App {
    fn default() -> Self {
        Self::new(crate::data::Demo::load().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(app: &mut App, code: KeyCode) -> Response {
        app.handle_key(KeyEvent::new(code, KeyModifiers::NONE), Profile::Wide)
    }

    fn type_keys(app: &mut App, keys: &str) {
        for character in keys.chars() {
            let modifiers = if character.is_uppercase() {
                KeyModifiers::SHIFT
            } else {
                KeyModifiers::NONE
            };
            assert_ne!(
                app.handle_key(
                    KeyEvent::new(KeyCode::Char(character), modifiers),
                    Profile::Wide
                ),
                Response::Quit
            );
        }
    }

    #[test]
    fn workers_filter_is_transactional_and_leaves_overview_selection_independent() {
        let mut app = App::default();
        type_keys(&mut app, "2/WORKER-02");
        assert_eq!(app.selected_worker().unwrap().name, "worker-01");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
        type_keys(&mut app, "/q3?m");
        key(&mut app, KeyCode::Esc);
        assert_eq!(
            (app.route, app.mode, app.overlay),
            (Route::Workers, Mode::Collective, None)
        );
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
        type_keys(&mut app, "1");
        assert_eq!(app.selected_worker().unwrap().name, "worker-01");
        type_keys(&mut app, "2m");
        assert!(app.selected_worker().is_none());
        type_keys(&mut app, "m");
        assert_eq!(app.selected_worker().unwrap().name, "worker-02");
        type_keys(&mut app, "/");
        app.handle_key(
            KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL),
            Profile::Wide,
        );
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.selected_worker().unwrap().name, "worker-01");
        type_keys(&mut app, "1");
        assert_eq!(app.selected_worker().unwrap().name, "worker-01");
    }

    #[test]
    fn escape_leaves_workers_when_an_empty_mode_has_no_inspector() {
        let mut app = App::default();
        type_keys(&mut app, "2");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.focus(), Pane::Inspector);
        type_keys(&mut app, "m");
        assert_eq!(app.focus(), Pane::Roster);
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.route, Route::Overview);
    }

    #[test]
    fn archive_filter_opens_omitted_worker_and_history_survives_unavailable_roster() {
        let mut app = App::default();
        type_keys(&mut app, "ddd3v/02");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.selected_history(), Some("worker-02"));
        type_keys(&mut app, "/");
        key(&mut app, KeyCode::Backspace);
        type_keys(&mut app, "1");
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.focus(), Pane::Chart);
        assert_eq!(app.selected_history(), Some("worker-01"));
        let sample = app.chart(HistoryScope::Worker).1.unwrap();
        assert_eq!((sample.rate, sample.offline), (Some(5_950), Some(true)));
        key(&mut app, KeyCode::Left);
        assert_eq!(
            app.chart(HistoryScope::Worker).1.unwrap().offline,
            Some(false)
        );
        type_keys(&mut app, "ddd");
        assert!(app.selected_worker().is_none());
        assert_eq!(
            app.chart(HistoryScope::Worker).1.unwrap().offline,
            Some(false)
        );
    }

    #[test]
    fn history_shortcut_reveals_the_current_worker_hidden_by_the_archive_filter() {
        let mut app = App::default();
        type_keys(&mut app, "3v/02");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.selected_history(), Some("worker-02"));
        type_keys(&mut app, "1h");
        assert_eq!((app.route, app.focus()), (Route::History, Pane::Chart));
        assert_eq!(app.selected_history(), Some("worker-01"));
        assert_eq!(
            app.archive_names().collect::<Vec<_>>(),
            ["worker-01", "worker-02"]
        );
        assert_eq!(app.chart(HistoryScope::Worker).1.unwrap().rate, Some(5_950));
    }

    #[test]
    fn compact_picker_keeps_focus_on_resize_and_escape_returns_to_plot() {
        let mut app = App::default();
        type_keys(&mut app, "3v");
        let press = |app: &mut App, code, profile| app.handle_key(KeyEvent::from(code), profile);
        assert_eq!(app.focus(), Pane::Catalogue);
        press(&mut app, KeyCode::Down, Profile::Stacked);
        assert_eq!(app.selected_history(), Some("worker-02"));
        press(&mut app, KeyCode::Char('1'), Profile::Stacked);
        press(&mut app, KeyCode::Enter, Profile::BelowMinimum);
        assert_eq!((app.route, app.focus()), (Route::History, Pane::Catalogue));
        press(&mut app, KeyCode::Esc, Profile::Compact);
        assert_eq!((app.route, app.focus()), (Route::History, Pane::Chart));
        assert_eq!(app.selected_history(), Some("worker-02"));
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

    #[test]
    fn vim_keys_move_rows_and_the_chart_sample() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));
        key(&mut app, KeyCode::Char('j'));
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-02")
        );
        key(&mut app, KeyCode::Char('k'));
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-01")
        );
        // `h` keeps its roster binding: open the selected worker's history.
        assert_eq!(key(&mut app, KeyCode::Char('h')), Response::Redraw);
        assert!(app.uses_worker_history());

        let mut app = App::default();
        key(&mut app, KeyCode::Char('3'));
        let before = app.chart(HistoryScope::Wallet).1.map(|sample| sample.ts);
        key(&mut app, KeyCode::Char('h'));
        assert_ne!(
            app.chart(HistoryScope::Wallet).1.map(|sample| sample.ts),
            before,
            "h steps the chart cursor when the chart is focused"
        );
        key(&mut app, KeyCode::Char('l'));
        assert_eq!(
            app.chart(HistoryScope::Wallet).1.map(|sample| sample.ts),
            before
        );
    }

    #[test]
    fn g_and_g_jump_to_the_fleet_edges() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));
        key(&mut app, KeyCode::Char('g'));
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-01")
        );
        key(&mut app, KeyCode::Char('G'));
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-02")
        );
        // jump keys respond on the catalogue too
        key(&mut app, KeyCode::Char('3'));
        key(&mut app, KeyCode::Char('v'));
        let expected_first = app.archive_names().next().map(str::to_owned);
        key(&mut app, KeyCode::Char('g'));
        assert_eq!(app.selected_history[app.mode.index()], expected_first);
        let expected_last = app.archive_names().last().map(str::to_owned);
        key(&mut app, KeyCode::Char('G'));
        assert_eq!(app.selected_history[app.mode.index()], expected_last);
    }

    #[test]
    fn s_cycles_the_roster_sort() {
        let mut app = App::default();
        assert_eq!(app.roster_sort, Sort::default());
        key(&mut app, KeyCode::Char('s'));
        assert_eq!(app.roster_sort, Sort::Name);
        key(&mut app, KeyCode::Char('s'));
        assert_eq!(app.roster_sort, Sort::Rate);
        key(&mut app, KeyCode::Char('s'));
        assert_eq!(app.roster_sort, Sort::LastShare);
        key(&mut app, KeyCode::Char('s'));
        assert_eq!(app.roster_sort, Sort::Stale);
        let names: Vec<String> = app.roster_rows().map(|row| row.name.clone()).collect();
        assert_eq!(
            names,
            ["worker-02", "worker-01"],
            "stale-heavy worker leads when sorting by stale"
        );
        key(&mut app, KeyCode::Char('s'));
        assert_eq!(app.roster_sort, Sort::Reported);
    }

    #[test]
    fn esc_clears_the_active_filter_before_switching_routes() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));
        // Set the filter through the app's own editing flow.
        key(&mut app, KeyCode::Char('/'));
        type_keys(&mut app, "worker-02");
        key(&mut app, KeyCode::Enter);
        assert!(!app.roster_query().is_empty());
        assert_eq!(key(&mut app, KeyCode::Esc), Response::Redraw);
        assert!(app.roster_query().is_empty(), "first Esc clears the filter");
        assert_eq!(app.route, Route::Workers, "route stays until the next Esc");
        assert_eq!(key(&mut app, KeyCode::Esc), Response::Redraw);
        assert_eq!(app.route, Route::Overview);
    }

    #[test]
    fn space_pauses_the_auto_refresh() {
        let mut app = App::default();
        assert!(!app.paused);
        assert_eq!(key(&mut app, KeyCode::Char(' ')), Response::Redraw);
        assert!(app.paused);
        assert!(!app.tick(), "a paused app freezes auto-advance");
        assert_eq!(key(&mut app, KeyCode::Char(' ')), Response::Redraw);
        assert!(!app.paused);
    }

    #[test]
    fn shift_c_copies_the_selected_worker_name() {
        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));
        assert_eq!(
            key(&mut app, KeyCode::Char('C')),
            Response::Copy("worker-01".into())
        );
    }

    #[test]
    fn e_and_shift_e_request_history_exports() {
        let mut app = App::default();
        assert_eq!(
            key(&mut app, KeyCode::Char('e')),
            Response::Export(crate::data::export::ExportFormat::Csv)
        );
        assert_eq!(
            key(&mut app, KeyCode::Char('E')),
            Response::Export(crate::data::export::ExportFormat::Json)
        );
    }

    #[test]
    fn mouse_clicks_switch_tabs_and_select_rows_while_scroll_steps() {
        use ratatui::layout::Rect;

        use crate::ui::{Hit, HitAction};

        let mut app = App::default();
        key(&mut app, KeyCode::Char('2'));

        let scroll_down = crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::ScrollDown,
            column: 40,
            row: 20,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(
            app.handle_mouse(scroll_down, &[], Profile::Wide),
            Response::Redraw
        );
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-02")
        );

        let hits = vec![
            Hit {
                area: Rect::new(40, 0, 9, 1),
                action: HitAction::Route(Route::History),
            },
            Hit {
                area: Rect::new(2, 4, 80, 8),
                action: HitAction::Select {
                    first: 0,
                    archive: false,
                },
            },
        ];
        let tab_click = crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 44,
            row: 0,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(
            app.handle_mouse(tab_click, &hits, Profile::Wide),
            Response::Redraw
        );
        assert_eq!(app.route, Route::History);

        key(&mut app, KeyCode::Char('2'));
        let row_click = crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 10,
            row: 4,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(
            app.handle_mouse(row_click, &hits, Profile::Wide),
            Response::Redraw
        );
        assert_eq!(
            app.selected_worker().map(|worker| worker.name.as_str()),
            Some("worker-01")
        );

        let miss = crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 10,
            row: 7,
            modifiers: KeyModifiers::NONE,
        };
        assert_eq!(
            app.handle_mouse(miss, &hits, Profile::Wide),
            Response::Unchanged
        );

        let archive_hits = vec![Hit {
            area: Rect::new(2, 4, 40, 6),
            action: HitAction::Select {
                first: 0,
                archive: true,
            },
        }];
        key(&mut app, KeyCode::Char('3'));
        key(&mut app, KeyCode::Char('v'));
        let expected = app.archive_names().next().map(str::to_owned);
        let archive_click = crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 5,
            row: 4,
            modifiers: KeyModifiers::NONE,
        };
        let response = app.handle_mouse(archive_click, &archive_hits, Profile::Wide);
        assert_eq!(
            app.selected_history[app.mode.index()],
            expected,
            "archive clicks pick the recorded worker under the cursor"
        );
        assert!(matches!(response, Response::Redraw | Response::Unchanged));
    }
}
