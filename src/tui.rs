use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{Local, NaiveDate};
use crossterm::event::{self, Event as CEvent, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
};
use ratatui::{Frame, Terminal};
use tui_textarea::{CursorMove, TextArea};

use crate::{
    format_birthday_task, next_birthday_info, save_person, slugify_person_filename,
    validate_person, validate_person_filename, Channel, Company, Event, LocationsConfig,
    PeopleConfig, Person, Relationship, Status, Todo, TuiConfig,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetupRow {
    pub date: String,
    pub group: String,
    pub company_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoRow {
    pub person_idx: usize,
    pub todo_idx: Option<usize>,
    pub date: String,
    pub person_name: String,
    pub company: String,
    pub country: String,
    pub how: String,
    pub text: String,
    pub is_overdue: bool,
    pub is_future: bool,
    pub is_birthday: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailItem {
    Filename,
    Name,
    Birthday,
    Title,
    Company,
    Status,
    City,
    State,
    Country,
    Home,
    Linkedin,
    Github,
    Gitlab,
    Crates,
    Technologies,
    Relationships,
    Languages,
    Comment,
    Todo(usize),
    Event(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTarget {
    Filename,
    Name,
    Birthday,
    Title,
    Company,
    Home,
    Linkedin,
    Github,
    Gitlab,
    Crates,
    Comment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleEnumTarget {
    Status,
    City,
    State,
    Country,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiEnumTarget {
    Technologies,
    Relationships,
    Languages,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Todo,
    Event,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemField {
    Status,
    Date,
    How,
    Text,
}

#[derive(Debug, Clone)]
pub enum EditModal {
    Text {
        label: &'static str,
        target: TextTarget,
        value: String,
        cursor: usize,
        snapshot: Person,
        filename_snapshot: String,
        had_validation_error: bool,
    },
    MultiLineText {
        target: TextTarget,
        textarea: Box<TextArea<'static>>,
        initial_text: String,
        snapshot: Person,
        filename_snapshot: String,
    },
    SingleEnum {
        label: &'static str,
        target: SingleEnumTarget,
        filter: String,
        selected: usize,
        allow_none: bool,
        snapshot: Person,
        had_validation_error: bool,
    },
    MultiEnum {
        label: &'static str,
        target: MultiEnumTarget,
        selected: usize,
        chosen: Vec<usize>,
        snapshot: Person,
        had_validation_error: bool,
    },
    ItemEditor {
        kind: ItemKind,
        index: usize,
        field: ItemField,
        item_status: ItemKind,
        date: String,
        date_cursor: usize,
        how: Option<Channel>,
        text_area: Box<TextArea<'static>>,
        initial_item_status: ItemKind,
        initial_date: String,
        initial_how: Option<Channel>,
        initial_text: String,
        snapshot: Person,
        had_validation_error: bool,
        is_new: bool,
    },
    ConfirmDelete {
        kind: ItemKind,
        index: usize,
    },
    ConfirmClose {
        selected: usize,
        title: &'static str,
        prompt: &'static str,
        resume_modal: Option<Box<EditModal>>,
    },
}

impl EditModal {
    fn text(
        label: &'static str,
        target: TextTarget,
        value: String,
        snapshot: Person,
        filename_snapshot: String,
    ) -> Self {
        let cursor = value.chars().count();
        Self::Text {
            label,
            target,
            value,
            cursor,
            snapshot,
            filename_snapshot,
            had_validation_error: false,
        }
    }

    fn multiline_text(
        label: &'static str,
        target: TextTarget,
        value: String,
        snapshot: Person,
        filename_snapshot: String,
    ) -> Self {
        let lines: Vec<String> = if value.is_empty() {
            vec![String::new()]
        } else {
            value.split('\n').map(String::from).collect()
        };
        let mut textarea = TextArea::new(lines);
        textarea.move_cursor(CursorMove::Bottom);
        textarea.move_cursor(CursorMove::End);
        textarea.set_block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Edit {label} "))
                .border_style(Style::default().fg(Color::Yellow)),
        );
        Self::MultiLineText {
            target,
            textarea: Box::new(textarea),
            initial_text: value,
            snapshot,
            filename_snapshot,
        }
    }

    fn single_enum(
        label: &'static str,
        target: SingleEnumTarget,
        selected: usize,
        allow_none: bool,
        snapshot: Person,
    ) -> Self {
        Self::SingleEnum {
            label,
            target,
            filter: String::new(),
            selected,
            allow_none,
            snapshot,
            had_validation_error: false,
        }
    }

    fn multi_enum(
        label: &'static str,
        target: MultiEnumTarget,
        chosen: Vec<usize>,
        snapshot: Person,
    ) -> Self {
        Self::MultiEnum {
            label,
            target,
            selected: 0,
            chosen,
            snapshot,
            had_validation_error: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn item_editor(
        kind: ItemKind,
        index: usize,
        item_status: ItemKind,
        date: String,
        how: Option<Channel>,
        text: String,
        snapshot: Person,
        is_new: bool,
    ) -> Self {
        let date_cursor = date.chars().count();
        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(String::from).collect()
        };
        let mut text_area = TextArea::new(lines);
        text_area.move_cursor(CursorMove::Bottom);
        text_area.move_cursor(CursorMove::End);
        Self::ItemEditor {
            kind,
            index,
            field: ItemField::Text,
            item_status,
            date: date.clone(),
            date_cursor,
            how,
            text_area: Box::new(text_area),
            initial_item_status: item_status,
            initial_date: date,
            initial_how: how,
            initial_text: text,
            snapshot,
            had_validation_error: false,
            is_new,
        }
    }

    fn confirm_close(
        title: &'static str,
        prompt: &'static str,
        resume_modal: Option<Box<EditModal>>,
    ) -> Self {
        Self::ConfirmClose {
            selected: 0,
            title,
            prompt,
            resume_modal,
        }
    }
}

fn optional_list_index(current: Option<&str>, options: &[String], allow_none: bool) -> usize {
    let offset = usize::from(allow_none);
    current
        .and_then(|val| options.iter().position(|x| x == val))
        .map(|i| i + offset)
        .unwrap_or(0)
}

fn selected_indices<T>(items: &[T], mut pred: impl FnMut(&T) -> bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| pred(item))
        .map(|(i, _)| i)
        .collect()
}

pub(crate) fn table_normalize(state: &mut TableState, len: usize) {
    if len == 0 {
        state.select(None);
    } else {
        let idx = state.selected().unwrap_or(0).min(len - 1);
        state.select(Some(idx));
    }
}

pub(crate) fn table_select_next(state: &mut TableState, len: usize) {
    if len > 0 {
        let next = match state.selected() {
            Some(i) if i + 1 < len => i + 1,
            Some(_) => len - 1,
            None => 0,
        };
        state.select(Some(next));
    }
}

pub(crate) fn table_select_prev(state: &mut TableState, len: usize) {
    if len > 0 {
        let prev = match state.selected() {
            Some(i) if i > 0 => i - 1,
            _ => 0,
        };
        state.select(Some(prev));
    }
}

pub(crate) fn table_page_down(state: &mut TableState, len: usize, step: usize) {
    if len > 0 {
        let current = state.selected().unwrap_or(0);
        let next = current.saturating_add(step).min(len - 1);
        state.select(Some(next));
    }
}

pub(crate) fn table_page_up(state: &mut TableState, len: usize, step: usize) {
    if len > 0 {
        let current = state.selected().unwrap_or(0);
        let prev = current.saturating_sub(step);
        state.select(Some(prev));
    }
}

pub(crate) fn table_select_first(state: &mut TableState, len: usize) {
    if len > 0 {
        state.select(Some(0));
    }
}

pub(crate) fn table_select_last(state: &mut TableState, len: usize) {
    if len > 0 {
        state.select(Some(len - 1));
    }
}

#[derive(Debug, Clone)]
pub struct DetailState {
    pub person_idx: Option<usize>,
    pub draft: Person,
    pub draft_filename: String,
    pub filename_manually_edited: bool,
    pub focus_idx: usize,
    pub list_state: ListState,
    pub edit_modal: Option<EditModal>,
}

impl DetailState {
    pub fn for_existing(person_idx: usize, person: Person, focused_todo: Option<usize>) -> Self {
        let filename = Path::new(&person.filename)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let mut state = Self {
            person_idx: Some(person_idx),
            draft: person,
            draft_filename: filename,
            filename_manually_edited: true,
            focus_idx: 0,
            list_state: ListState::default(),
            edit_modal: None,
        };
        let items = state.items();
        if let Some(todo_idx) = focused_todo {
            if let Some(pos) = items
                .iter()
                .position(|it| *it == DetailItem::Todo(todo_idx))
            {
                state.focus_idx = pos;
            }
        }
        state.list_state.select(Some(state.focus_idx));
        state
    }

    pub fn for_new(cm_path: &Path) -> Self {
        let person = Person {
            filename: cm_path.join("people").to_string_lossy().to_string(),
            name: String::new(),
            birthday: None,
            title: None,
            city: None,
            state: None,
            country: None,
            company: None,
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            technologies: vec![],
            relationships: None,
            status: Status::Active,
            languages: vec![],
            todo: vec![],
            events: vec![],
            comment: None,
        };
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            person_idx: None,
            draft: person,
            draft_filename: String::new(),
            filename_manually_edited: false,
            focus_idx: 0,
            list_state,
            edit_modal: None,
        }
    }

    pub fn is_new(&self) -> bool {
        self.person_idx.is_none()
    }

    pub fn items(&self) -> Vec<DetailItem> {
        let mut items = Vec::new();
        if self.is_new() {
            items.push(DetailItem::Name);
            items.push(DetailItem::Filename);
        } else {
            items.push(DetailItem::Name);
        }
        items.extend_from_slice(&[
            DetailItem::Birthday,
            DetailItem::Title,
            DetailItem::Company,
            DetailItem::Status,
            DetailItem::City,
            DetailItem::State,
            DetailItem::Country,
            DetailItem::Home,
            DetailItem::Linkedin,
            DetailItem::Github,
            DetailItem::Gitlab,
            DetailItem::Crates,
            DetailItem::Technologies,
            DetailItem::Relationships,
            DetailItem::Languages,
            DetailItem::Comment,
        ]);
        let mut timeline: Vec<(&str, u8, usize, DetailItem)> = Vec::new();
        for (idx, e) in self.draft.events.iter().enumerate() {
            timeline.push((&e.date, 0, idx, DetailItem::Event(idx)));
        }
        for (idx, t) in self.draft.todo.iter().enumerate() {
            timeline.push((&t.date, 1, idx, DetailItem::Todo(idx)));
        }
        timeline.sort_by(|a, b| {
            a.0.cmp(b.0)
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        for (_, _, _, item) in timeline {
            items.push(item);
        }
        items
    }

    pub fn focused_item(&self) -> Option<DetailItem> {
        let items = self.items();
        items.get(self.focus_idx).copied()
    }

    pub fn clamp_focus(&mut self) {
        let len = self.items().len();
        if len == 0 {
            self.focus_idx = 0;
            self.list_state.select(None);
        } else {
            if self.focus_idx >= len {
                self.focus_idx = len - 1;
            }
            self.list_state.select(Some(self.focus_idx));
        }
    }

    pub fn focus_item(&mut self, target: DetailItem) {
        if let Some(pos) = self.items().iter().position(|it| *it == target) {
            self.focus_idx = pos;
            self.list_state.select(Some(pos));
        }
    }

    fn section_start_indices(&self) -> [usize; 2] {
        let items = self.items();
        let items_start = items
            .iter()
            .position(|it| matches!(it, DetailItem::Todo(_) | DetailItem::Event(_)))
            .unwrap_or(0);
        [0, items_start]
    }
}

#[derive(Debug, Clone)]
pub struct PostponeState {
    pub person_idx: Option<usize>,
    pub todo_idx: usize,
    pub selected: usize,
    pub custom_days: String,
}

#[derive(Debug, Clone)]
pub struct DeletePersonState {
    pub person_idx: usize,
    pub person_name: String,
}

#[derive(Debug, Clone)]
pub enum Screen {
    TodoList,
    MeetupsList,
    PeopleList,
    PersonDetail(Box<DetailState>),
    NewPerson(Box<DetailState>),
    EventsList,
    EventDetail(Box<crate::tui_events::EventDetailState>),
    NewEvent(Box<crate::tui_events::EventDetailState>),
}

pub struct App {
    pub cm_path: PathBuf,
    pub people: Vec<Person>,
    pub companies: Vec<Company>,
    pub todo_days: Option<u8>,
    pub today: NaiveDate,
    pub tui_config: TuiConfig,
    pub locations: LocationsConfig,
    pub people_config: PeopleConfig,
    pub search_query: String,
    pub search_active: bool,
    pub table_state: TableState,
    pub meetups_table_state: TableState,
    pub people_table_state: TableState,
    pub people_country_filter: String,
    pub people_filter_active: bool,
    pub events: Vec<crate::events::OrganizedEvent>,
    pub event_tasks_config: crate::events::EventTasksConfig,
    pub events_table_state: TableState,
    pub screen: Screen,
    pub error_message: Option<String>,
    pub status_message: Option<String>,
    pub show_help: bool,
    pub postpone_modal: Option<PostponeState>,
    pub delete_person_modal: Option<DeletePersonState>,
    pub should_quit: bool,
}

impl App {
    pub fn new(
        cm_path: impl Into<PathBuf>,
        people: Vec<Person>,
        companies: Vec<Company>,
        todo_days: Option<u8>,
        tui_config: TuiConfig,
        locations: LocationsConfig,
        people_config: PeopleConfig,
    ) -> Self {
        Self::with_config(
            cm_path,
            people,
            todo_days,
            Local::now().date_naive(),
            tui_config,
        )
        .with_companies(companies)
        .with_locations(locations)
        .with_people_config(people_config)
    }

    pub fn with_today(
        cm_path: impl Into<PathBuf>,
        people: Vec<Person>,
        todo_days: Option<u8>,
        today: NaiveDate,
    ) -> Self {
        Self::with_config(cm_path, people, todo_days, today, TuiConfig::default())
    }

    pub fn with_config(
        cm_path: impl Into<PathBuf>,
        people: Vec<Person>,
        todo_days: Option<u8>,
        today: NaiveDate,
        tui_config: TuiConfig,
    ) -> Self {
        let mut app = Self {
            cm_path: cm_path.into(),
            people,
            companies: Vec::new(),
            todo_days,
            today,
            tui_config,
            locations: LocationsConfig::default(),
            people_config: PeopleConfig::default(),
            search_query: String::new(),
            search_active: false,
            table_state: TableState::default(),
            meetups_table_state: TableState::default(),
            people_table_state: TableState::default(),
            people_country_filter: String::new(),
            people_filter_active: false,
            events: Vec::new(),
            event_tasks_config: crate::events::EventTasksConfig::default(),
            events_table_state: TableState::default(),
            screen: Screen::TodoList,
            error_message: None,
            status_message: None,
            show_help: false,
            postpone_modal: None,
            delete_person_modal: None,
            should_quit: false,
        };
        app.normalize_table_selection();
        app
    }

    pub fn with_companies(mut self, companies: Vec<Company>) -> Self {
        self.companies = companies;
        self.normalize_meetups_selection();
        self
    }

    pub fn with_locations(mut self, locations: LocationsConfig) -> Self {
        self.locations = locations;
        self
    }

    pub fn with_people_config(mut self, people_config: PeopleConfig) -> Self {
        self.people_config = people_config;
        self
    }

    pub fn with_events(
        mut self,
        events: Vec<crate::events::OrganizedEvent>,
        tasks_config: crate::events::EventTasksConfig,
    ) -> Self {
        self.events = events;
        self.event_tasks_config = tasks_config;
        crate::tui_events::normalize_events_selection(&mut self);
        self
    }

    pub fn meetup_rows(&self) -> Vec<MeetupRow> {
        let mut rows: Vec<MeetupRow> = self
            .companies
            .iter()
            .flat_map(|company| {
                company.meetups.iter().map(move |meetup| MeetupRow {
                    date: meetup.date.clone(),
                    group: meetup.group.clone(),
                    company_name: company.name.clone(),
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            a.date
                .cmp(&b.date)
                .then_with(|| a.group.cmp(&b.group))
                .then_with(|| a.company_name.cmp(&b.company_name))
        });
        rows
    }

    pub(crate) fn normalize_meetups_selection(&mut self) {
        let len = self.meetup_rows().len();
        table_normalize(&mut self.meetups_table_state, len);
    }

    pub fn due_todos(&self) -> Vec<TodoRow> {
        let end_date_str = self.todo_days.map(|days| {
            (self.today + chrono::Duration::days(i64::from(days)))
                .format("%Y.%m.%d")
                .to_string()
        });
        let query = self.search_query.as_str();

        let mut todo_rows = Vec::new();
        let mut people_rows = Vec::new();
        for (person_idx, person) in self.people.iter().enumerate() {
            let matches_name = query.is_empty() || search_matches(&person.name, query);
            let matches_company = !query.is_empty()
                && person
                    .company
                    .as_deref()
                    .is_some_and(|c| search_matches(c, query));

            let company_str = person.company.as_deref().unwrap_or("-");
            let country_str = person.country.as_deref().unwrap_or("-");
            let birthday_info = person
                .birthday
                .as_deref()
                .and_then(|b| next_birthday_info(b, self.today));

            if let Some((ref bday_date, turning_age)) = birthday_info {
                let bday_text = format_birthday_task(turning_age);
                let within_days = end_date_str
                    .as_ref()
                    .is_none_or(|end_str| bday_date <= end_str);
                let matches_bday = query.is_empty()
                    || matches_name
                    || matches_company
                    || search_matches(&bday_text, query);
                if within_days && matches_bday {
                    let (is_overdue, is_future) = todo_date_status(bday_date, self.today);
                    todo_rows.push(TodoRow {
                        person_idx,
                        todo_idx: None,
                        date: bday_date.clone(),
                        person_name: person.name.clone(),
                        company: company_str.to_string(),
                        country: country_str.to_string(),
                        how: "-".to_string(),
                        text: bday_text,
                        is_overdue,
                        is_future,
                        is_birthday: true,
                    });
                }
            }

            if person.todo.is_empty() && birthday_info.is_none() {
                if query.is_empty() || matches_name || matches_company {
                    people_rows.push(TodoRow {
                        person_idx,
                        todo_idx: None,
                        date: String::new(),
                        person_name: person.name.clone(),
                        company: person.company.clone().unwrap_or_default(),
                        country: person.country.clone().unwrap_or_default(),
                        how: String::new(),
                        text: String::new(),
                        is_overdue: false,
                        is_future: false,
                        is_birthday: false,
                    });
                }
                continue;
            }

            for (todo_idx, todo) in person.todo.iter().enumerate() {
                if let Some(ref end_str) = end_date_str {
                    if todo.date > *end_str {
                        continue;
                    }
                }
                if !query.is_empty() {
                    let matches_text = search_matches(&todo.text, query);
                    if !matches_name && !matches_company && !matches_text {
                        continue;
                    }
                }
                let (is_overdue, is_future) = todo_date_status(&todo.date, self.today);
                todo_rows.push(TodoRow {
                    person_idx,
                    todo_idx: Some(todo_idx),
                    date: todo.date.clone(),
                    person_name: person.name.clone(),
                    company: company_str.to_string(),
                    country: country_str.to_string(),
                    how: todo.how.as_str().to_string(),
                    text: todo.text.clone(),
                    is_overdue,
                    is_future,
                    is_birthday: false,
                });
            }
        }
        todo_rows.sort_by(|a, b| {
            a.date
                .cmp(&b.date)
                .then_with(|| a.person_name.cmp(&b.person_name))
                .then_with(|| a.text.cmp(&b.text))
        });
        people_rows.sort_by(|a, b| {
            a.person_name
                .cmp(&b.person_name)
                .then_with(|| a.company.cmp(&b.company))
        });
        todo_rows.extend(people_rows);
        todo_rows
    }

    pub fn normalize_table_selection(&mut self) {
        let len = self.due_todos().len();
        table_normalize(&mut self.table_state, len);
    }

    fn is_input_active(&self) -> bool {
        if self.postpone_modal.is_some() || self.delete_person_modal.is_some() {
            return true;
        }
        match &self.screen {
            Screen::TodoList => self.search_active,
            Screen::PeopleList => self.people_filter_active,
            Screen::MeetupsList | Screen::EventsList => false,
            Screen::PersonDetail(st) | Screen::NewPerson(st) => st.edit_modal.is_some(),
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::is_input_active(&self.screen)
            }
        }
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }
        self.status_message = None;
        if self.show_help {
            if matches!(
                key.code,
                KeyCode::Esc
                    | KeyCode::Char('h')
                    | KeyCode::Char('q')
                    | KeyCode::Char('?')
                    | KeyCode::Enter
            ) {
                self.show_help = false;
            }
            return;
        }
        if self.error_message.is_some() {
            if key.code == KeyCode::Esc {
                self.error_message = None;
            }
            return;
        }
        if self.postpone_modal.is_some() {
            self.handle_postpone_key(key);
            return;
        }
        if self.delete_person_modal.is_some() {
            self.handle_delete_person_key(key);
            return;
        }
        if !self.is_input_active() && key.code == KeyCode::Char('h') {
            self.show_help = true;
            return;
        }
        match &self.screen {
            Screen::TodoList => self.handle_todo_list_key(key),
            Screen::MeetupsList => self.handle_meetups_list_key(key),
            Screen::PeopleList => crate::tui_people::handle_people_list_key(self, key),
            Screen::PersonDetail(_) | Screen::NewPerson(_) => self.handle_detail_key(key),
            Screen::EventsList => crate::tui_events::handle_events_list_key(self, key),
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::handle_event_detail_key(self, key)
            }
        }
    }

    fn select_next_row(&mut self) {
        let len = self.due_todos().len();
        table_select_next(&mut self.table_state, len);
    }

    fn select_prev_row(&mut self) {
        let len = self.due_todos().len();
        table_select_prev(&mut self.table_state, len);
    }

    fn page_down_rows(&mut self) {
        let len = self.due_todos().len();
        table_page_down(
            &mut self.table_state,
            len,
            self.tui_config.effective_page_size(),
        );
    }

    fn page_up_rows(&mut self) {
        let len = self.due_todos().len();
        table_page_up(
            &mut self.table_state,
            len,
            self.tui_config.effective_page_size(),
        );
    }

    fn select_first_row(&mut self) {
        let len = self.due_todos().len();
        table_select_first(&mut self.table_state, len);
    }

    fn select_last_row(&mut self) {
        let len = self.due_todos().len();
        table_select_last(&mut self.table_state, len);
    }

    fn handle_todo_list_key(&mut self, key: KeyEvent) {
        self.error_message = None;
        if self.search_active {
            match key.code {
                KeyCode::Enter => {
                    self.search_active = false;
                }
                KeyCode::Esc => {
                    self.search_query.clear();
                    self.search_active = false;
                    self.normalize_table_selection();
                }
                KeyCode::Down => {
                    self.select_next_row();
                }
                KeyCode::Up => {
                    self.select_prev_row();
                }
                KeyCode::PageDown => {
                    self.page_down_rows();
                }
                KeyCode::PageUp => {
                    self.page_up_rows();
                }
                KeyCode::Home => {
                    self.select_first_row();
                }
                KeyCode::End => {
                    self.select_last_row();
                }
                KeyCode::Backspace => {
                    self.search_query.pop();
                    self.normalize_table_selection();
                }
                KeyCode::Char(c) => {
                    self.search_query.push(c);
                    self.normalize_table_selection();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            KeyCode::Esc => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.normalize_table_selection();
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.select_next_row();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.select_prev_row();
            }
            KeyCode::PageDown => {
                self.page_down_rows();
            }
            KeyCode::PageUp => {
                self.page_up_rows();
            }
            KeyCode::Home => {
                self.select_first_row();
            }
            KeyCode::End => {
                self.select_last_row();
            }
            KeyCode::Char('/') => {
                self.search_active = true;
            }
            KeyCode::Char('a') => {
                self.status_message = None;
                let state = DetailState::for_new(&self.cm_path);
                self.screen = Screen::NewPerson(Box::new(state));
            }
            KeyCode::Char('d') => {
                let rows = self.due_todos();
                if let Some(selected) = self.table_state.selected() {
                    if let Some(row) = rows.get(selected) {
                        if let Some(person) = self.people.get(row.person_idx) {
                            self.delete_person_modal = Some(DeletePersonState {
                                person_idx: row.person_idx,
                                person_name: person.name.clone(),
                            });
                        }
                    }
                }
            }
            KeyCode::Char('p') => {
                let rows = self.due_todos();
                if let Some(selected) = self.table_state.selected() {
                    if let Some(row) = rows.get(selected) {
                        if let Some(todo_idx) = row.todo_idx {
                            self.postpone_modal = Some(PostponeState {
                                person_idx: Some(row.person_idx),
                                todo_idx,
                                selected: 0,
                                custom_days: String::new(),
                            });
                        }
                    }
                }
            }
            KeyCode::Char('m') | KeyCode::Tab => {
                self.status_message = None;
                self.error_message = None;
                self.screen = Screen::MeetupsList;
                self.normalize_meetups_selection();
            }
            KeyCode::BackTab => {
                self.status_message = None;
                self.error_message = None;
                self.screen = Screen::PeopleList;
                crate::tui_people::normalize_people_selection(self);
            }
            KeyCode::Enter => {
                let rows = self.due_todos();
                if let Some(selected) = self.table_state.selected() {
                    if let Some(row) = rows.get(selected) {
                        let person = self.people[row.person_idx].clone();
                        let state = DetailState::for_existing(row.person_idx, person, row.todo_idx);
                        self.status_message = None;
                        self.screen = Screen::PersonDetail(Box::new(state));
                    }
                }
            }
            _ => {
                self.show_unknown_key_error(key);
            }
        }
    }

    fn handle_meetups_list_key(&mut self, key: KeyEvent) {
        self.error_message = None;
        match key.code {
            KeyCode::Char('q') => {
                self.should_quit = true;
            }
            KeyCode::Tab => {
                self.status_message = None;
                self.screen = Screen::EventsList;
                crate::tui_events::normalize_events_selection(self);
            }
            KeyCode::Char('t') | KeyCode::Char('m') | KeyCode::BackTab | KeyCode::Esc => {
                self.status_message = None;
                self.screen = Screen::TodoList;
                self.normalize_table_selection();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let len = self.meetup_rows().len();
                table_select_next(&mut self.meetups_table_state, len);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let len = self.meetup_rows().len();
                table_select_prev(&mut self.meetups_table_state, len);
            }
            KeyCode::PageDown => {
                let len = self.meetup_rows().len();
                table_page_down(
                    &mut self.meetups_table_state,
                    len,
                    self.tui_config.effective_page_size(),
                );
            }
            KeyCode::PageUp => {
                let len = self.meetup_rows().len();
                table_page_up(
                    &mut self.meetups_table_state,
                    len,
                    self.tui_config.effective_page_size(),
                );
            }
            KeyCode::Home => {
                let len = self.meetup_rows().len();
                table_select_first(&mut self.meetups_table_state, len);
            }
            KeyCode::End => {
                let len = self.meetup_rows().len();
                table_select_last(&mut self.meetups_table_state, len);
            }
            _ => {
                self.show_unknown_key_error(key);
            }
        }
    }

    fn handle_detail_key(&mut self, key: KeyEvent) {
        let is_modal_open = match &self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => st.edit_modal.is_some(),
            Screen::TodoList | Screen::MeetupsList | Screen::PeopleList | Screen::EventsList => {
                false
            }
            Screen::EventDetail(_) | Screen::NewEvent(_) => return,
        };
        if is_modal_open {
            self.handle_modal_key(key);
            return;
        }

        // Ctrl+S explicitly saves NewPerson (or existing Person)
        if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.save_current_screen();
            return;
        }

        let focused = match &self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => st.focused_item(),
            Screen::TodoList
            | Screen::MeetupsList
            | Screen::PeopleList
            | Screen::EventsList
            | Screen::EventDetail(_)
            | Screen::NewEvent(_) => None,
        };

        let step = self.tui_config.effective_page_size();
        match key.code {
            KeyCode::Esc | KeyCode::Char('<') => match &mut self.screen {
                Screen::NewPerson(st) => {
                    st.edit_modal = Some(EditModal::confirm_close(
                        " Unsaved New Person ",
                        "New person has not been saved yet. What would you like to do?",
                        None,
                    ));
                }
                Screen::PersonDetail(st) => {
                    let has_changes = st
                        .person_idx
                        .and_then(|idx| self.people.get(idx))
                        .is_some_and(|orig| *orig != st.draft);
                    if has_changes {
                        st.edit_modal = Some(EditModal::confirm_close(
                            " Unsaved Person ",
                            "Person changes have not been saved yet. What would you like to do?",
                            None,
                        ));
                    } else {
                        self.error_message = None;
                        self.status_message = None;
                        self.screen = Screen::TodoList;
                        self.normalize_table_selection();
                    }
                }
                _ => {}
            },
            KeyCode::Down | KeyCode::Char('j') => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    let len = st.items().len();
                    if st.focus_idx + 1 < len {
                        st.focus_idx += 1;
                    }
                    st.clamp_focus();
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.focus_idx = st.focus_idx.saturating_sub(1);
                    st.clamp_focus();
                }
            }
            KeyCode::PageDown => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.focus_idx = st.focus_idx.saturating_add(step);
                    st.clamp_focus();
                }
            }
            KeyCode::PageUp => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.focus_idx = st.focus_idx.saturating_sub(step);
                    st.clamp_focus();
                }
            }
            KeyCode::Home => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.focus_idx = 0;
                    st.clamp_focus();
                }
            }
            KeyCode::End => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.focus_idx = st.items().len().saturating_sub(1);
                    st.clamp_focus();
                }
            }
            KeyCode::Tab | KeyCode::BackTab => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    let [meta_start, items_start] = st.section_start_indices();
                    st.focus_idx = if st.focus_idx < items_start {
                        items_start
                    } else {
                        meta_start
                    };
                    st.clamp_focus();
                }
            }
            KeyCode::Char('a') => {
                let kind = match focused {
                    Some(DetailItem::Event(_)) => ItemKind::Event,
                    _ => ItemKind::Todo,
                };
                self.add_and_edit_item(kind);
            }
            KeyCode::Char('d') => {
                let target = match focused {
                    Some(DetailItem::Todo(idx)) => Some((ItemKind::Todo, idx)),
                    Some(DetailItem::Event(idx)) => Some((ItemKind::Event, idx)),
                    _ => None,
                };
                if let Some((kind, index)) = target {
                    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                        st.edit_modal = Some(EditModal::ConfirmDelete { kind, index });
                    }
                }
            }
            KeyCode::Char('x') => {
                if let Some(DetailItem::Todo(idx)) = focused {
                    self.complete_todo_item(idx);
                }
            }
            KeyCode::Char('p') => {
                if let Some(DetailItem::Todo(todo_idx)) = focused {
                    let person_idx = match &self.screen {
                        Screen::PersonDetail(st) => st.person_idx,
                        _ => None,
                    };
                    self.postpone_modal = Some(PostponeState {
                        person_idx,
                        todo_idx,
                        selected: 0,
                        custom_days: String::new(),
                    });
                }
            }
            KeyCode::Enter | KeyCode::Char('e') => {
                if let Some(item) = focused {
                    self.open_edit_modal(item);
                }
            }
            _ => {
                self.show_unknown_key_error(key);
            }
        }
    }

    pub(crate) fn show_unknown_key_error(&mut self, key: KeyEvent) {
        if let Some(name) = format_key_code(key.code) {
            self.error_message = Some(format!("Unknown key {name} (press 'h' for help)."));
        }
    }

    fn add_and_edit_item(&mut self, kind: ItemKind) {
        let today_str = self.today.format("%Y.%m.%d").to_string();
        if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
            let snapshot = st.draft.clone();
            match kind {
                ItemKind::Todo => {
                    let index = st.draft.todo.len();
                    st.draft.todo.push(Todo {
                        date: today_str.clone(),
                        how: Channel::Other,
                        text: String::new(),
                    });
                    st.focus_item(DetailItem::Todo(index));
                    st.edit_modal = Some(EditModal::item_editor(
                        ItemKind::Todo,
                        index,
                        ItemKind::Todo,
                        today_str,
                        None,
                        String::new(),
                        snapshot,
                        true,
                    ));
                }
                ItemKind::Event => {
                    let index = st.draft.events.len();
                    st.draft.events.push(Event {
                        date: today_str.clone(),
                        how: Channel::Other,
                        text: String::new(),
                    });
                    st.focus_item(DetailItem::Event(index));
                    st.edit_modal = Some(EditModal::item_editor(
                        ItemKind::Event,
                        index,
                        ItemKind::Event,
                        today_str,
                        None,
                        String::new(),
                        snapshot,
                        true,
                    ));
                }
            }
        }
    }

    fn complete_todo_item(&mut self, todo_idx: usize) {
        if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
            if todo_idx >= st.draft.todo.len() {
                return;
            }
            let snapshot = st.draft.clone();
            let todo = st.draft.todo.remove(todo_idx);
            let event = Event {
                date: todo.date.clone(),
                how: todo.how,
                text: todo.text.clone(),
            };
            let index = st.draft.events.len();
            st.draft.events.push(event);
            st.focus_item(DetailItem::Event(index));
            st.edit_modal = Some(EditModal::item_editor(
                ItemKind::Event,
                index,
                ItemKind::Event,
                todo.date,
                Some(todo.how),
                todo.text,
                snapshot,
                false,
            ));
            self.status_message = Some("Moved TODO to Events.".to_string());
        }
    }

    fn open_edit_modal(&mut self, item: DetailItem) {
        self.error_message = None;
        if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
            let snapshot = st.draft.clone();
            let filename_snapshot = st.draft_filename.clone();
            let modal = match item {
                DetailItem::Filename => EditModal::text(
                    "Filename (^[a-z-]+\\.yaml$)",
                    TextTarget::Filename,
                    st.draft_filename.clone(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Name => EditModal::text(
                    "Name (required)",
                    TextTarget::Name,
                    st.draft.name.clone(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Birthday => EditModal::text(
                    "Birthday (YYYY-MM-DD or MM-DD)",
                    TextTarget::Birthday,
                    st.draft.birthday.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Title => EditModal::text(
                    "Title",
                    TextTarget::Title,
                    st.draft.title.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Company => EditModal::text(
                    "Company",
                    TextTarget::Company,
                    st.draft.company.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Home => EditModal::text(
                    "Home URL",
                    TextTarget::Home,
                    st.draft.home.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Linkedin => EditModal::text(
                    "LinkedIn",
                    TextTarget::Linkedin,
                    st.draft.linkedin.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Github => EditModal::text(
                    "GitHub",
                    TextTarget::Github,
                    st.draft.github.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Gitlab => EditModal::text(
                    "GitLab",
                    TextTarget::Gitlab,
                    st.draft.gitlab.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Crates => EditModal::text(
                    "Crates.io",
                    TextTarget::Crates,
                    st.draft.crates.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Comment => EditModal::multiline_text(
                    "Comment",
                    TextTarget::Comment,
                    st.draft.comment.clone().unwrap_or_default(),
                    snapshot,
                    filename_snapshot,
                ),
                DetailItem::Status => {
                    let selected = Status::ALL
                        .iter()
                        .position(|s| *s == st.draft.status)
                        .unwrap_or(0);
                    EditModal::single_enum(
                        "Status (required)",
                        SingleEnumTarget::Status,
                        selected,
                        false,
                        snapshot,
                    )
                }
                DetailItem::City => {
                    let selected =
                        optional_list_index(st.draft.city.as_deref(), &self.locations.cities, true);
                    EditModal::single_enum("City", SingleEnumTarget::City, selected, true, snapshot)
                }
                DetailItem::State => {
                    let selected = optional_list_index(
                        st.draft.state.as_deref(),
                        &self.locations.states,
                        true,
                    );
                    EditModal::single_enum(
                        "State",
                        SingleEnumTarget::State,
                        selected,
                        true,
                        snapshot,
                    )
                }
                DetailItem::Country => {
                    let selected = optional_list_index(
                        st.draft.country.as_deref(),
                        &self.locations.countries,
                        false,
                    );
                    EditModal::single_enum(
                        "Country (required)",
                        SingleEnumTarget::Country,
                        selected,
                        false,
                        snapshot,
                    )
                }
                DetailItem::Technologies => {
                    let chosen = selected_indices(&self.people_config.technologies, |t| {
                        st.draft.technologies.contains(t)
                    });
                    EditModal::multi_enum(
                        "Technologies (Space to toggle)",
                        MultiEnumTarget::Technologies,
                        chosen,
                        snapshot,
                    )
                }
                DetailItem::Relationships => {
                    let chosen = selected_indices(Relationship::ALL, |r| {
                        st.draft
                            .relationships
                            .as_ref()
                            .is_some_and(|list| list.contains(r))
                    });
                    EditModal::multi_enum(
                        "Relationships (Space to toggle)",
                        MultiEnumTarget::Relationships,
                        chosen,
                        snapshot,
                    )
                }
                DetailItem::Languages => {
                    let chosen = selected_indices(&self.people_config.languages, |l| {
                        st.draft.languages.contains(l)
                    });
                    EditModal::multi_enum(
                        "Languages (Space to toggle)",
                        MultiEnumTarget::Languages,
                        chosen,
                        snapshot,
                    )
                }
                DetailItem::Todo(idx) => {
                    if let Some(todo) = st.draft.todo.get(idx) {
                        EditModal::item_editor(
                            ItemKind::Todo,
                            idx,
                            ItemKind::Todo,
                            todo.date.clone(),
                            Some(todo.how),
                            todo.text.clone(),
                            snapshot,
                            false,
                        )
                    } else {
                        return;
                    }
                }
                DetailItem::Event(idx) => {
                    if let Some(ev) = st.draft.events.get(idx) {
                        EditModal::item_editor(
                            ItemKind::Event,
                            idx,
                            ItemKind::Event,
                            ev.date.clone(),
                            Some(ev.how),
                            ev.text.clone(),
                            snapshot,
                            false,
                        )
                    } else {
                        return;
                    }
                }
            };
            st.edit_modal = Some(modal);
        }
    }

    fn handle_modal_key(&mut self, key: KeyEvent) {
        enum ModalAction {
            None,
            Commit,
            CancelAndRevert(Box<Person>, Option<String>),
            ConfirmDelete(ItemKind, usize),
            CancelDelete,
            PromptCloseItem,
            SaveConfirmedClose,
            KeepEditing,
            DiscardConfirmedClose,
            ValidationError(String),
        }

        let mut action = ModalAction::None;

        if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
            if let Some(modal) = &mut st.edit_modal {
                match modal {
                    EditModal::Text {
                        target,
                        value,
                        cursor,
                        snapshot,
                        filename_snapshot,
                        had_validation_error,
                        ..
                    } => match key.code {
                        KeyCode::Enter => {
                            apply_text_target(
                                &mut st.draft,
                                &mut st.draft_filename,
                                &mut st.filename_manually_edited,
                                *target,
                                value,
                            );
                            action = ModalAction::Commit;
                        }
                        KeyCode::Esc => {
                            if *had_validation_error {
                                action = ModalAction::CancelAndRevert(
                                    Box::new(snapshot.clone()),
                                    Some(filename_snapshot.clone()),
                                );
                            } else {
                                apply_text_target(
                                    &mut st.draft,
                                    &mut st.draft_filename,
                                    &mut st.filename_manually_edited,
                                    *target,
                                    value,
                                );
                                action = ModalAction::Commit;
                            }
                        }
                        KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::Home
                        | KeyCode::End
                        | KeyCode::Backspace
                        | KeyCode::Delete
                        | KeyCode::Char(_) => {
                            apply_text_edit_key(value, cursor, key.code);
                        }
                        _ => {}
                    },
                    EditModal::MultiLineText {
                        target,
                        textarea,
                        initial_text,
                        snapshot,
                        filename_snapshot,
                    } => match key.code {
                        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            let val = textarea.lines().join("\n");
                            apply_text_target(
                                &mut st.draft,
                                &mut st.draft_filename,
                                &mut st.filename_manually_edited,
                                *target,
                                &val,
                            );
                            action = ModalAction::Commit;
                        }
                        KeyCode::Esc => {
                            if textarea.lines().join("\n") == *initial_text {
                                action = ModalAction::CancelAndRevert(
                                    Box::new(snapshot.clone()),
                                    Some(filename_snapshot.clone()),
                                );
                            } else {
                                action = ModalAction::PromptCloseItem;
                            }
                        }
                        _ => {
                            textarea.input(key);
                        }
                    },
                    EditModal::SingleEnum {
                        target,
                        filter,
                        selected,
                        allow_none,
                        snapshot,
                        ..
                    } => {
                        let options = filtered_single_enum_options(
                            *target,
                            *allow_none,
                            filter,
                            &self.locations,
                        );
                        match key.code {
                            KeyCode::Up => {
                                *selected = selected.saturating_sub(1);
                            }
                            KeyCode::Down => {
                                if !options.is_empty() && *selected + 1 < options.len() {
                                    *selected += 1;
                                }
                            }
                            KeyCode::Backspace => {
                                filter.pop();
                                *selected = 0;
                            }
                            KeyCode::Char(c) => {
                                filter.push(c);
                                *selected = 0;
                            }
                            KeyCode::Enter => {
                                if let Some((opt_idx, _)) = options.get(*selected) {
                                    apply_single_enum_target(
                                        &mut st.draft,
                                        *target,
                                        *opt_idx,
                                        &self.locations,
                                    );
                                    action = ModalAction::Commit;
                                }
                            }
                            KeyCode::Esc => {
                                action =
                                    ModalAction::CancelAndRevert(Box::new(snapshot.clone()), None);
                            }
                            _ => {}
                        }
                    }
                    EditModal::MultiEnum {
                        target,
                        selected,
                        chosen,
                        ..
                    } => {
                        let total = multi_enum_len(*target, &self.people_config);
                        match key.code {
                            KeyCode::Up | KeyCode::Char('k') => {
                                *selected = selected.saturating_sub(1);
                            }
                            KeyCode::Down | KeyCode::Char('j') => {
                                if *selected + 1 < total {
                                    *selected += 1;
                                }
                            }
                            KeyCode::Char(' ') => {
                                if total > 0 {
                                    if let Some(pos) = chosen.iter().position(|x| x == selected) {
                                        chosen.remove(pos);
                                    } else {
                                        chosen.push(*selected);
                                        chosen.sort_unstable();
                                    }
                                }
                            }
                            KeyCode::Enter | KeyCode::Esc => {
                                apply_multi_enum_target(
                                    &mut st.draft,
                                    *target,
                                    chosen,
                                    &self.people_config,
                                );
                                action = ModalAction::Commit;
                            }
                            _ => {}
                        }
                    }
                    EditModal::ItemEditor {
                        kind,
                        index,
                        field,
                        item_status,
                        date,
                        date_cursor,
                        how,
                        text_area,
                        initial_item_status,
                        initial_date,
                        initial_how,
                        initial_text,
                        snapshot,
                        had_validation_error,
                        is_new,
                    } => match key.code {
                        KeyCode::Tab => {
                            *field = match field {
                                ItemField::Status => ItemField::Date,
                                ItemField::Date => ItemField::How,
                                ItemField::How => ItemField::Text,
                                ItemField::Text => ItemField::Status,
                            };
                        }
                        KeyCode::BackTab => {
                            *field = match field {
                                ItemField::Status => ItemField::Text,
                                ItemField::Date => ItemField::Status,
                                ItemField::How => ItemField::Date,
                                ItemField::Text => ItemField::How,
                            };
                        }
                        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            let text_val = text_area.lines().join("\n");
                            match validate_and_apply_item_editor(
                                &mut st.draft,
                                *kind,
                                *index,
                                *item_status,
                                date,
                                *how,
                                &text_val,
                                *is_new,
                            ) {
                                Ok(()) => action = ModalAction::Commit,
                                Err(msg) => {
                                    *had_validation_error = true;
                                    action = ModalAction::ValidationError(msg);
                                }
                            }
                        }
                        KeyCode::Esc => {
                            let unchanged = *item_status == *initial_item_status
                                && date == initial_date
                                && *how == *initial_how
                                && text_area.lines().join("\n") == *initial_text;
                            if unchanged {
                                action =
                                    ModalAction::CancelAndRevert(Box::new(snapshot.clone()), None);
                            } else {
                                action = ModalAction::PromptCloseItem;
                            }
                        }
                        KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::Char(' ')
                            if *field == ItemField::Status =>
                        {
                            *item_status = match item_status {
                                ItemKind::Todo => ItemKind::Event,
                                ItemKind::Event => ItemKind::Todo,
                            };
                        }
                        KeyCode::Up | KeyCode::Left if *field == ItemField::How => {
                            *how = cycle_channel(*how, -1);
                        }
                        KeyCode::Down | KeyCode::Right | KeyCode::Char(' ')
                            if *field == ItemField::How =>
                        {
                            *how = cycle_channel(*how, 1);
                        }
                        KeyCode::Backspace if *field == ItemField::How => {
                            *how = None;
                        }
                        KeyCode::Char(c) if *field == ItemField::Status => {
                            match c.to_ascii_lowercase() {
                                't' => *item_status = ItemKind::Todo,
                                'd' => *item_status = ItemKind::Event,
                                _ => {}
                            }
                        }
                        KeyCode::Char(c) if *field == ItemField::How => {
                            // Jump to first channel starting with typed character
                            let lower = c.to_ascii_lowercase();
                            if let Some(ch) = Channel::ALL.iter().find(|ch| {
                                ch.as_str()
                                    .chars()
                                    .next()
                                    .is_some_and(|fc| fc.to_ascii_lowercase() == lower)
                            }) {
                                *how = Some(*ch);
                            }
                        }
                        _ if *field == ItemField::Text => {
                            text_area.input(key);
                        }
                        KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::Home
                        | KeyCode::End
                        | KeyCode::Backspace
                        | KeyCode::Delete
                        | KeyCode::Char(_)
                            if *field == ItemField::Date =>
                        {
                            apply_text_edit_key(date, date_cursor, key.code);
                        }
                        _ => {}
                    },
                    EditModal::ConfirmDelete { kind, index } => match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            action = ModalAction::ConfirmDelete(*kind, *index);
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            action = ModalAction::CancelDelete;
                        }
                        _ => {}
                    },
                    EditModal::ConfirmClose { selected, .. } => match key.code {
                        KeyCode::Up | KeyCode::Char('k') | KeyCode::Left => {
                            *selected = selected.saturating_sub(1);
                        }
                        KeyCode::Down | KeyCode::Char('j') | KeyCode::Right => {
                            if *selected < 2 {
                                *selected += 1;
                            }
                        }
                        KeyCode::Char('s') | KeyCode::Char('S') => {
                            action = ModalAction::SaveConfirmedClose;
                        }
                        KeyCode::Char('f') | KeyCode::Char('F') => {
                            action = ModalAction::DiscardConfirmedClose;
                        }
                        KeyCode::Esc => {
                            action = ModalAction::KeepEditing;
                        }
                        KeyCode::Enter => {
                            action = match *selected {
                                0 => ModalAction::SaveConfirmedClose,
                                1 => ModalAction::KeepEditing,
                                _ => ModalAction::DiscardConfirmedClose,
                            };
                        }
                        _ => {}
                    },
                }
            }
        }

        match action {
            ModalAction::None => {}
            ModalAction::Commit => {
                self.finish_edit_modal();
            }
            ModalAction::CancelAndRevert(snapshot, maybe_fname) => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.draft = *snapshot;
                    if let Some(fname) = maybe_fname {
                        st.draft_filename = fname;
                    }
                    st.edit_modal = None;
                    st.clamp_focus();
                }
                self.error_message = None;
            }
            ModalAction::ConfirmDelete(kind, idx) => {
                self.delete_item(kind, idx);
            }
            ModalAction::CancelDelete => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    st.edit_modal = None;
                }
            }
            ModalAction::PromptCloseItem => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    let prev = st.edit_modal.take().map(Box::new);
                    st.edit_modal = Some(EditModal::confirm_close(
                        " Unsaved Item ",
                        "Item changes have not been saved yet. What would you like to do?",
                        prev,
                    ));
                }
            }
            ModalAction::SaveConfirmedClose => {
                let resume =
                    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                        match st.edit_modal.take() {
                            Some(EditModal::ConfirmClose { resume_modal, .. }) => resume_modal,
                            other => {
                                st.edit_modal = other;
                                None
                            }
                        }
                    } else {
                        None
                    };

                if let Some(mut item_modal) = resume {
                    let commit_res = if let Screen::PersonDetail(st) | Screen::NewPerson(st) =
                        &mut self.screen
                    {
                        if let EditModal::ItemEditor {
                            kind,
                            index,
                            item_status,
                            date,
                            how,
                            text_area,
                            had_validation_error,
                            is_new,
                            ..
                        } = &mut *item_modal
                        {
                            let text_val = text_area.lines().join("\n");
                            let res = validate_and_apply_item_editor(
                                &mut st.draft,
                                *kind,
                                *index,
                                *item_status,
                                date,
                                *how,
                                &text_val,
                                *is_new,
                            );
                            if res.is_err() {
                                *had_validation_error = true;
                            }
                            res
                        } else if let EditModal::MultiLineText {
                            target, textarea, ..
                        } = &*item_modal
                        {
                            let val = textarea.lines().join("\n");
                            apply_text_target(
                                &mut st.draft,
                                &mut st.draft_filename,
                                &mut st.filename_manually_edited,
                                *target,
                                &val,
                            );
                            Ok(())
                        } else {
                            Ok(())
                        }
                    } else {
                        Ok(())
                    };

                    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                        st.edit_modal = Some(*item_modal);
                    }
                    match commit_res {
                        Ok(()) => self.finish_edit_modal(),
                        Err(msg) => self.error_message = Some(msg),
                    }
                } else {
                    self.save_current_screen();
                }
            }
            ModalAction::KeepEditing => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    if let Some(EditModal::ConfirmClose { resume_modal, .. }) = st.edit_modal.take()
                    {
                        st.edit_modal = resume_modal.map(|b| *b);
                    }
                }
            }
            ModalAction::DiscardConfirmedClose => {
                let resume =
                    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                        match st.edit_modal.take() {
                            Some(EditModal::ConfirmClose { resume_modal, .. }) => resume_modal,
                            other => {
                                st.edit_modal = other;
                                None
                            }
                        }
                    } else {
                        None
                    };

                if let Some(item_modal) = resume {
                    match *item_modal {
                        EditModal::ItemEditor { snapshot, .. } => {
                            if let Screen::PersonDetail(st) | Screen::NewPerson(st) =
                                &mut self.screen
                            {
                                st.draft = snapshot;
                                st.clamp_focus();
                            }
                        }
                        EditModal::MultiLineText {
                            snapshot,
                            filename_snapshot,
                            ..
                        } => {
                            if let Screen::PersonDetail(st) | Screen::NewPerson(st) =
                                &mut self.screen
                            {
                                st.draft = snapshot;
                                st.draft_filename = filename_snapshot;
                                st.clamp_focus();
                            }
                        }
                        _ => {}
                    }
                    self.error_message = None;
                } else {
                    self.error_message = None;
                    self.status_message = None;
                    self.screen = Screen::TodoList;
                    self.normalize_table_selection();
                }
            }
            ModalAction::ValidationError(msg) => {
                self.error_message = Some(msg);
            }
        }
    }

    fn finish_edit_modal(&mut self) {
        let is_existing = matches!(self.screen, Screen::PersonDetail(_));
        if !is_existing {
            // In NewPerson mode, simply close the field modal so the user can keep filling out fields
            if let Screen::NewPerson(st) = &mut self.screen {
                st.edit_modal = None;
                st.clamp_focus();
            }
            self.error_message = None;
            return;
        }

        // Existing person: keep events/todo sorted ascending by valid date, then validate (save happens when leaving the person page)
        let validate_result = if let Screen::PersonDetail(st) = &mut self.screen {
            sort_person_items_if_valid(&mut st.draft);
            validate_person(&st.draft, self.today, &self.locations, &self.people_config)
        } else {
            Ok(())
        };

        match validate_result {
            Ok(()) => {
                if let Screen::PersonDetail(st) = &mut self.screen {
                    st.edit_modal = None;
                    st.clamp_focus();
                }
                self.error_message = None;
            }
            Err(err) => {
                self.error_message = Some(format!(
                    "Validation error: {err} (fix or press Esc to revert)"
                ));
                if let Screen::PersonDetail(st) = &mut self.screen {
                    if let Some(modal) = &mut st.edit_modal {
                        set_modal_validation_error(modal);
                    }
                }
            }
        }
    }

    fn delete_item(&mut self, kind: ItemKind, idx: usize) {
        if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
            match kind {
                ItemKind::Todo => {
                    if idx < st.draft.todo.len() {
                        st.draft.todo.remove(idx);
                    }
                }
                ItemKind::Event => {
                    if idx < st.draft.events.len() {
                        st.draft.events.remove(idx);
                    }
                }
            }
            st.edit_modal = None;
            st.clamp_focus();
            self.error_message = None;
            self.status_message = Some("Item deleted.".to_string());
        }
    }

    fn save_current_screen(&mut self) {
        match &mut self.screen {
            Screen::PersonDetail(st) => {
                sort_person_items_if_valid(&mut st.draft);
                match save_person(&st.draft, self.today, &self.locations, &self.people_config) {
                    Ok(()) => {
                        if let Some(idx) = st.person_idx {
                            self.people[idx] = st.draft.clone();
                        }
                        self.error_message = None;
                        self.status_message = None;
                        self.screen = Screen::TodoList;
                        self.normalize_table_selection();
                    }
                    Err(err) => {
                        self.error_message = Some(format!("Cannot save: {err}"));
                    }
                }
            }
            Screen::NewPerson(st) => {
                if let Err(err) = validate_person_filename(&st.draft_filename) {
                    self.error_message = Some(format!("{err}"));
                    return;
                }
                let full_path = self.cm_path.join("people").join(&st.draft_filename);
                if full_path.exists() {
                    self.error_message = Some(format!(
                        "File '{}' already exists in people/",
                        st.draft_filename
                    ));
                    return;
                }
                st.draft.filename = full_path.to_string_lossy().to_string();
                sort_person_items_if_valid(&mut st.draft);
                if let Err(err) =
                    validate_person(&st.draft, self.today, &self.locations, &self.people_config)
                {
                    self.error_message = Some(format!("{err}"));
                    return;
                }
                if let Err(err) =
                    save_person(&st.draft, self.today, &self.locations, &self.people_config)
                {
                    self.error_message = Some(format!("Failed to write file: {err}"));
                    return;
                }
                let created_name = st.draft.name.clone();
                let created_file = st.draft_filename.clone();
                self.people.push(st.draft.clone());
                self.error_message = None;
                self.status_message = Some(format!("Created {created_file} ({created_name})."));
                self.screen = Screen::TodoList;
                self.normalize_table_selection();
            }
            Screen::TodoList
            | Screen::MeetupsList
            | Screen::PeopleList
            | Screen::EventsList
            | Screen::EventDetail(_)
            | Screen::NewEvent(_) => {}
        }
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        match self.screen.clone() {
            Screen::TodoList => self.draw_todo_list(frame),
            Screen::MeetupsList => self.draw_meetups_list(frame),
            Screen::PeopleList => crate::tui_people::draw_people_list(self, frame),
            Screen::PersonDetail(st) => self.draw_detail_view(frame, &st, false),
            Screen::NewPerson(st) => self.draw_detail_view(frame, &st, true),
            Screen::EventsList => crate::tui_events::draw_events_list(self, frame),
            Screen::EventDetail(st) => {
                crate::tui_events::draw_event_detail(self, frame, &st, false)
            }
            Screen::NewEvent(st) => crate::tui_events::draw_event_detail(self, frame, &st, true),
        }
        if let Some(postpone) = &self.postpone_modal {
            self.draw_postpone_popup(frame, postpone);
        }
        if let Some(del) = &self.delete_person_modal {
            self.draw_delete_person_popup(frame, del);
        }
        if self.show_help {
            self.draw_help_popup(frame);
        }
        if let Some(err) = &self.error_message {
            self.draw_error_popup(frame, err);
        }
    }

    fn handle_postpone_key(&mut self, key: KeyEvent) {
        const PRESETS: &[(char, i64)] = &[('a', 1), ('b', 3), ('c', 7), ('d', 14), ('e', 30)];

        let Some(mut state) = self.postpone_modal.take() else {
            return;
        };

        match key.code {
            KeyCode::Esc => {
                return;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                state.selected = state.selected.saturating_sub(1);
                state.custom_days.clear();
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if state.selected + 1 < PRESETS.len() {
                    state.selected += 1;
                }
                state.custom_days.clear();
            }
            KeyCode::Backspace => {
                state.custom_days.pop();
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                state.custom_days.push(c);
            }
            KeyCode::Char(c) => {
                let lower = c.to_ascii_lowercase();
                if let Some((_, days)) = PRESETS.iter().find(|(k, _)| *k == lower) {
                    self.apply_postpone(state.person_idx, state.todo_idx, *days);
                    return;
                }
            }
            KeyCode::Enter => {
                let days = if state.custom_days.is_empty() {
                    PRESETS[state.selected].1
                } else if let Ok(n) = state.custom_days.parse::<i64>() {
                    if n < 1 {
                        self.error_message = Some("Postpone days must be at least 1.".to_string());
                        return;
                    }
                    n
                } else {
                    self.error_message = Some("Invalid number of days.".to_string());
                    return;
                };
                self.apply_postpone(state.person_idx, state.todo_idx, days);
                return;
            }
            _ => {}
        }

        self.postpone_modal = Some(state);
    }

    fn apply_postpone(&mut self, person_idx: Option<usize>, todo_idx: usize, days: i64) {
        let new_date_for = |old_date: &str, today: NaiveDate| -> String {
            let base = NaiveDate::parse_from_str(old_date, "%Y.%m.%d")
                .map(|d| d.max(today))
                .unwrap_or(today);
            (base + chrono::Duration::days(days))
                .format("%Y.%m.%d")
                .to_string()
        };

        if let Some(pidx) = person_idx {
            let Some(original) = self.people.get(pidx).cloned() else {
                return;
            };
            let mut updated = original;
            if todo_idx >= updated.todo.len() {
                return;
            }
            let new_date = new_date_for(&updated.todo[todo_idx].date, self.today);
            updated.todo[todo_idx].date = new_date.clone();
            sort_person_items_if_valid(&mut updated);

            match save_person(&updated, self.today, &self.locations, &self.people_config) {
                Ok(()) => {
                    self.people[pidx] = updated.clone();
                    if let Screen::PersonDetail(st) = &mut self.screen {
                        if st.person_idx == Some(pidx) {
                            st.draft = updated;
                            st.clamp_focus();
                        }
                    }
                    self.normalize_table_selection();
                    self.error_message = None;
                    self.status_message = Some(format!("Postponed TODO to {new_date}."));
                }
                Err(err) => {
                    self.error_message = Some(format!("Failed to postpone TODO: {err}"));
                }
            }
        } else if let Screen::NewPerson(st) = &mut self.screen {
            if todo_idx < st.draft.todo.len() {
                let new_date = new_date_for(&st.draft.todo[todo_idx].date, self.today);
                st.draft.todo[todo_idx].date = new_date.clone();
                sort_person_items_if_valid(&mut st.draft);
                st.clamp_focus();
                self.status_message = Some(format!("Postponed TODO to {new_date}."));
            }
        }
    }

    fn draw_postpone_popup(&self, frame: &mut Frame, state: &PostponeState) {
        const LABELS: &[(&str, &str)] = &[
            ("a", "Tomorrow (+1 day)"),
            ("b", "In 3 days (+3 days)"),
            ("c", "Next week (+7 days)"),
            ("d", "In 2 weeks (+14 days)"),
            ("e", "Next month (+30 days)"),
        ];
        let area = frame.area();
        let popup = centered_rect(54, 42, area);
        frame.render_widget(Clear, popup);

        let mut lines = Vec::new();
        for (idx, (key, label)) in LABELS.iter().enumerate() {
            let marker = if state.custom_days.is_empty() && state.selected == idx {
                "> "
            } else {
                "  "
            };
            let style = if state.custom_days.is_empty() && state.selected == idx {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            lines.push(Line::from(Span::styled(
                format!("{marker}[{key}] {label}"),
                style,
            )));
        }
        lines.push(Line::from(""));
        let custom_display = if state.custom_days.is_empty() {
            "<type digits>".to_string()
        } else {
            format!("{}|", state.custom_days)
        };
        lines.push(Line::from(format!("Custom days: {custom_display}")));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "↑/↓ + Enter or [a-e] or digits + Enter | Esc: Cancel",
            Style::default().fg(Color::DarkGray),
        )));

        let p = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Postpone TODO ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: true });
        frame.render_widget(p, popup);
    }

    fn handle_delete_person_key(&mut self, key: KeyEvent) {
        let Some(state) = self.delete_person_modal.take() else {
            return;
        };

        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                let Some(person) = self.people.get(state.person_idx) else {
                    return;
                };
                let filename = person.filename.clone();
                match std::fs::remove_file(&filename) {
                    Ok(()) => {
                        self.people.remove(state.person_idx);
                        self.normalize_table_selection();
                        self.error_message = None;
                        self.status_message = Some(format!("Deleted {}.", state.person_name));
                    }
                    Err(err) => {
                        self.error_message = Some(format!("Failed to delete person: {err}"));
                    }
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                // Cancelled
            }
            _ => {
                // No default action: keep modal open until explicit y/n/Esc
                self.delete_person_modal = Some(state);
            }
        }
    }

    fn draw_delete_person_popup(&self, frame: &mut Frame, state: &DeletePersonState) {
        let area = frame.area();
        let popup = centered_rect(54, 30, area);
        frame.render_widget(Clear, popup);

        let p = Paragraph::new(format!(
            "Delete {}?\n\nThis will permanently remove the person file.\n\nPress 'y' to confirm or 'n' / Esc to cancel.",
            state.person_name
        ))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Confirm Delete Person ")
                .border_style(Style::default().fg(Color::Red)),
        )
        .wrap(Wrap { trim: true });
        frame.render_widget(p, popup);
    }

    fn draw_error_popup(&self, frame: &mut Frame, err: &str) {
        let area = frame.area();
        let popup = centered_rect(64, 30, area);
        frame.render_widget(Clear, popup);

        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Error ")
            .border_style(Style::default().fg(Color::Red));
        let text = format!("{err}\n\nPress Esc to dismiss.");
        let p = Paragraph::new(text)
            .style(Style::default().fg(Color::Red))
            .block(block)
            .wrap(Wrap { trim: true });
        frame.render_widget(p, popup);
    }

    fn draw_help_popup(&self, frame: &mut Frame) {
        let area = frame.area();
        let popup = centered_rect(76, 76, area);
        frame.render_widget(Clear, popup);

        let step = self.tui_config.effective_page_size();
        let page_desc = format!("Move selection up/down {step} rows");

        let (section_title, entries): (&str, Vec<(&str, String)>) = match &self.screen {
            Screen::TodoList => (
                "TODOs & People Listing",
                vec![
                    ("Up / k", "Move selection up one row".to_string()),
                    ("Down / j", "Move selection down one row".to_string()),
                    ("PageUp / PageDown", page_desc),
                    ("Home / End", "Jump to first / last row".to_string()),
                    (
                        "Enter",
                        "Open Person Detail & Edit view for selected row".to_string(),
                    ),
                    (
                        "/",
                        "Start live search (Up/Down/PgUp/PgDn navigate while typing)".to_string(),
                    ),
                    ("Esc", "Clear active search filter".to_string()),
                    ("m / Tab", "Switch to Meetups listing".to_string()),
                    ("p", "Postpone selected TODO".to_string()),
                    ("a", "Create a new person file in people/".to_string()),
                    (
                        "d",
                        "Delete selected person (with confirmation)".to_string(),
                    ),
                    ("h", "Show / close this help window".to_string()),
                    ("q / Ctrl+C", "Quit the application".to_string()),
                ],
            ),
            Screen::MeetupsList => (
                "Meetups Listing",
                vec![
                    ("Up / k", "Move selection up one row".to_string()),
                    ("Down / j", "Move selection down one row".to_string()),
                    ("PageUp / PageDown", page_desc),
                    ("Home / End", "Jump to first / last row".to_string()),
                    (
                        "t / m / Tab / Esc",
                        "Switch back to TODOs & People listing".to_string(),
                    ),
                    ("h", "Show / close this help window".to_string()),
                    ("q / Ctrl+C", "Quit the application".to_string()),
                ],
            ),
            Screen::PersonDetail(_) => (
                "Person Detail & Edit View",
                vec![
                    (
                        "Up / k, Down / j",
                        "Move focus between fields and items".to_string(),
                    ),
                    ("PageUp / PageDown", page_desc.clone()),
                    ("Home / End", "Jump to first / last item".to_string()),
                    (
                        "Tab / Shift+Tab",
                        "Jump between Metadata, TODOs, and Events sections".to_string(),
                    ),
                    (
                        "Enter / e",
                        "Edit focused field, TODO, or Event (auto-saves on exit)".to_string(),
                    ),
                    ("a", "Add a new TODO or Event item".to_string()),
                    (
                        "d",
                        "Delete focused TODO or Event (with confirmation)".to_string(),
                    ),
                    (
                        "x",
                        "Complete focused TODO (moves it to Events)".to_string(),
                    ),
                    ("p", "Postpone focused TODO".to_string()),
                    (
                        "Ctrl+S",
                        "Explicitly validate and save YAML file".to_string(),
                    ),
                    ("Esc / <", "Return to TODOs & People listing".to_string()),
                    ("h", "Show / close this help window".to_string()),
                ],
            ),
            Screen::PeopleList => {
                crate::tui_people::help_entries(self.tui_config.effective_page_size())
            }
            Screen::EventsList | Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::help_entries(&self.screen, self.tui_config.effective_page_size())
                    .unwrap()
            }
            Screen::NewPerson(_) => (
                "New Person Form",
                vec![
                    ("Up / k, Down / j", "Move focus between fields".to_string()),
                    ("PageUp / PageDown", page_desc),
                    ("Home / End", "Jump to first / last item".to_string()),
                    ("Tab / Shift+Tab", "Jump between sections".to_string()),
                    ("Enter / e", "Edit focused field".to_string()),
                    ("a", "Add a TODO or Event item".to_string()),
                    ("d", "Delete focused TODO or Event".to_string()),
                    (
                        "Ctrl+S",
                        "Validate and save the new person YAML file".to_string(),
                    ),
                    ("Esc", "Cancel and return to listing".to_string()),
                    ("h", "Show / close this help window".to_string()),
                ],
            ),
        };

        let mut lines = vec![
            Line::from(Span::styled(
                section_title,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
        ];

        for (keys, desc) in entries {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{keys:<20}"),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(desc),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Press Esc, h, or Enter to close this help window.",
            Style::default().fg(Color::DarkGray),
        )));

        let help = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Help — Keybindings ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: false });
        frame.render_widget(help, popup);
    }

    fn draw_todo_list(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(5),
                Constraint::Length(2),
            ])
            .split(area);

        let rows_data = self.due_todos();

        // Header
        let mut overdue_count = 0usize;
        let mut today_count = 0usize;
        let mut later_count = 0usize;
        for r in &rows_data {
            if r.date.is_empty() {
                continue;
            }
            if r.is_overdue {
                overdue_count += 1;
            } else if r.is_future {
                later_count += 1;
            } else {
                today_count += 1;
            }
        }
        let search_display = if self.search_active {
            format!(" | Search: {}_", self.search_query)
        } else if !self.search_query.is_empty() {
            format!(" | Filter: '{}'", self.search_query)
        } else {
            String::new()
        };
        let header_line = Line::from(vec![
            Span::raw(format!("CRM TODOs | Showing: {} | ", rows_data.len())),
            Span::styled(
                format!("Overdue: {overdue_count}"),
                todo_date_style_from_flags(true, false),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("Today: {today_count}"),
                todo_date_style_from_flags(false, false).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("Later: {later_count}"),
                todo_date_style_from_flags(false, true).add_modifier(Modifier::BOLD),
            ),
            Span::raw(search_display),
        ]);
        let header = Paragraph::new(header_line)
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL).title(" CRM TUI "));
        frame.render_widget(header, chunks[0]);

        // Table
        let selected_idx = self.table_state.selected();

        let table_rows: Vec<Row> = rows_data
            .iter()
            .enumerate()
            .map(|(idx, r)| {
                let is_selected = selected_idx == Some(idx);
                let date_style = if r.date.is_empty() {
                    Style::default()
                } else {
                    todo_date_style_from_flags(r.is_overdue, r.is_future)
                };
                let company_cell = if r.company == "-" || r.company.is_empty() {
                    Cell::from(r.company.clone())
                } else {
                    Cell::from(highlight_matches(&r.company, &self.search_query))
                };
                let mut name_line = highlight_matches(&r.person_name, &self.search_query);
                let name_cell = if r.is_birthday {
                    name_line.spans.insert(0, Span::raw("🎂 "));
                    Cell::from(name_line)
                        .style(Style::default().bg(Color::Magenta).fg(Color::White))
                } else {
                    Cell::from(name_line)
                };
                let row = Row::new(vec![
                    Cell::from(r.date.clone()).style(date_style),
                    name_cell,
                    company_cell,
                    Cell::from(r.country.clone()),
                    Cell::from(r.how.clone()),
                    Cell::from(highlight_matches(&r.text, &self.search_query)),
                ]);
                if is_selected {
                    row.style(
                        Style::default()
                            .bg(Color::DarkGray)
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    row
                }
            })
            .collect();

        let table = Table::new(
            table_rows,
            [
                Constraint::Length(11),
                Constraint::Length(20),
                Constraint::Length(16),
                Constraint::Length(14),
                Constraint::Length(10),
                Constraint::Min(20),
            ],
        )
        .header(
            Row::new(vec!["Date", "Person", "Company", "Country", "How", "Task"]).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(Block::default().borders(Borders::ALL).title(" Due TODOs "));

        frame.render_stateful_widget(table, chunks[1], &mut self.table_state);

        // Footer
        let footer_line = if let Some(msg) = &self.status_message {
            Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
        } else if self.search_active {
            Line::from(
                "Search mode: type to filter | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear",
            )
        } else {
            let step = self.tui_config.effective_page_size();
            let esc_hint = if self.search_query.is_empty() {
                ""
            } else {
                " | Esc: Clear Filter"
            };
            Line::from(format!(
                "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: Details | /: Search{esc_hint} | m/Tab: Meetups | a: New | d: Delete | h: Help | q: Quit"
            ))
        };
        let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
        frame.render_widget(footer, chunks[2]);
    }

    fn draw_meetups_list(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(5),
                Constraint::Length(2),
            ])
            .split(area);

        let rows_data = self.meetup_rows();

        let header = Paragraph::new(format!("CRM Meetups | Total: {}", rows_data.len()))
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL).title(" CRM TUI "));
        frame.render_widget(header, chunks[0]);

        let selected_idx = self.meetups_table_state.selected();
        let selected_style = Style::default()
            .bg(Color::DarkGray)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD);

        let table_rows: Vec<Row> = rows_data
            .iter()
            .enumerate()
            .map(|(idx, r)| {
                let row = Row::new(vec![
                    Cell::from(r.date.clone()),
                    Cell::from(r.group.clone()),
                    Cell::from(r.company_name.clone()),
                ]);
                if selected_idx == Some(idx) {
                    row.style(selected_style)
                } else {
                    row
                }
            })
            .collect();

        let table = Table::new(
            table_rows,
            [
                Constraint::Length(12),
                Constraint::Length(24),
                Constraint::Min(20),
            ],
        )
        .header(
            Row::new(vec!["Date", "Group", "Company"]).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .block(Block::default().borders(Borders::ALL).title(" Meetups "));

        frame.render_stateful_widget(table, chunks[1], &mut self.meetups_table_state);

        let step = self.tui_config.effective_page_size();
        let footer_line = Line::from(format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | t/m/Tab/Esc: TODOs | h: Help | q: Quit"
        ));
        frame.render_widget(
            Paragraph::new(footer_line).wrap(Wrap { trim: true }),
            chunks[2],
        );
    }

    fn draw_detail_view(&self, frame: &mut Frame, st: &DetailState, is_new: bool) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(6),
                Constraint::Length(2),
            ])
            .split(area);

        let title = if is_new {
            format!(" New Person — people/{} ", st.draft_filename)
        } else {
            format!(
                " {} [{}] — {} ",
                st.draft.name,
                st.draft.status.as_str(),
                st.draft.filename
            )
        };
        let mode_label = if st.edit_modal.is_some() {
            "EDIT"
        } else {
            "VIEW"
        };
        let header = Paragraph::new(format!("Mode: {mode_label}"))
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL).title(title));
        frame.render_widget(header, chunks[0]);

        let items = st.items();
        let inner_width = chunks[1].width.saturating_sub(2) as usize;
        let list_items: Vec<ListItem> = items
            .iter()
            .map(|item| build_detail_list_item(st, *item, inner_width, self.today))
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Person Details, TODOs & Events "),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            );

        let mut list_state = st.list_state.clone();
        frame.render_stateful_widget(list, chunks[1], &mut list_state);

        let footer_line = if let Some(msg) = &self.status_message {
            Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
        } else if is_new {
            Line::from(
                "↑/↓: Navigate | Tab: Section | Enter/e: Edit | a: Add Todo/Event | Ctrl+S: Save New | h: Help | Esc: Cancel",
            )
        } else {
            Line::from(
                "↑/↓: Navigate | Tab: Section | Enter/e: Edit | a: Add | d: Delete | x: Complete TODO | h: Help | Esc: Back",
            )
        };
        frame.render_widget(
            Paragraph::new(footer_line).wrap(Wrap { trim: true }),
            chunks[2],
        );

        if let Some(modal) = &st.edit_modal {
            draw_edit_modal(frame, modal, area, &self.locations, &self.people_config);
        }
    }
}

fn todo_date_status(date: &str, today: NaiveDate) -> (bool, bool) {
    let today_str = today.format("%Y.%m.%d").to_string();
    (date < today_str.as_str(), date > today_str.as_str())
}

fn todo_date_style_from_flags(is_overdue: bool, is_future: bool) -> Style {
    if is_future {
        Style::default().fg(Color::Blue)
    } else if is_overdue {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    }
}

fn todo_date_style(date: &str, today: NaiveDate) -> Style {
    let (is_overdue, is_future) = todo_date_status(date, today);
    todo_date_style_from_flags(is_overdue, is_future)
}

fn wrap_text_lines(text: &str, avail: usize) -> Vec<String> {
    let mut out_lines: Vec<String> = Vec::new();
    for raw_line in text.split('\n') {
        let mut current = String::new();
        for word in raw_line.split_whitespace() {
            let word_len = word.chars().count();
            if !current.is_empty() {
                if current.chars().count() + 1 + word_len <= avail {
                    current.push(' ');
                    current.push_str(word);
                    continue;
                }
                out_lines.push(std::mem::take(&mut current));
            }
            if word_len <= avail {
                current.push_str(word);
            } else {
                for ch in word.chars() {
                    if current.chars().count() >= avail {
                        out_lines.push(std::mem::take(&mut current));
                    }
                    current.push(ch);
                }
            }
        }
        out_lines.push(current);
    }
    out_lines
}

fn build_detail_list_item(
    st: &DetailState,
    item: DetailItem,
    inner_width: usize,
    today: NaiveDate,
) -> ListItem<'static> {
    let p = &st.draft;
    match item {
        DetailItem::Todo(idx) => {
            let t = &p.todo[idx];
            let how = t.how.as_str();
            let prefix_len = format!("  [TODO]  {} ({}) ", t.date, how).chars().count();
            let avail = inner_width.saturating_sub(prefix_len).max(1);
            let wrapped = wrap_text_lines(&t.text, avail);
            let indent = " ".repeat(prefix_len);
            let date_style = todo_date_style(&t.date, today);
            let mut lines = Vec::with_capacity(wrapped.len());
            for (i, line) in wrapped.into_iter().enumerate() {
                if i == 0 {
                    lines.push(Line::from(vec![
                        Span::raw("  [TODO]  "),
                        Span::styled(t.date.clone(), date_style),
                        Span::raw(format!(" ({how}) {line}")),
                    ]));
                } else {
                    lines.push(Line::from(format!("{indent}{line}")));
                }
            }
            ListItem::new(lines)
        }
        DetailItem::Event(idx) => {
            let e = &p.events[idx];
            let how = e.how.as_str();
            let prefix = format!("  [EVENT] {} ({}) ", e.date, how);
            let prefix_len = prefix.chars().count();
            let avail = inner_width.saturating_sub(prefix_len).max(1);
            let wrapped = wrap_text_lines(&e.text, avail);
            let indent = " ".repeat(prefix_len);
            let lines: Vec<Line<'static>> = wrapped
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    let pfx = if i == 0 {
                        prefix.as_str()
                    } else {
                        indent.as_str()
                    };
                    Line::from(format!("{pfx}{line}"))
                })
                .collect();
            ListItem::new(lines)
        }
        _ => ListItem::new(format_detail_item(st, item)),
    }
}

fn format_detail_item(st: &DetailState, item: DetailItem) -> String {
    let p = &st.draft;
    match item {
        DetailItem::Filename => format!("Filename      : {}", st.draft_filename),
        DetailItem::Name => format!("Name*         : {}", p.name),
        DetailItem::Birthday => format!("Birthday      : {}", p.birthday.as_deref().unwrap_or("")),
        DetailItem::Title => format!("Title         : {}", p.title.as_deref().unwrap_or("")),
        DetailItem::Company => format!("Company       : {}", p.company.as_deref().unwrap_or("")),
        DetailItem::Status => format!("Status*       : {}", p.status.as_str()),
        DetailItem::City => format!("City          : {}", p.city.as_deref().unwrap_or("")),
        DetailItem::State => format!("State         : {}", p.state.as_deref().unwrap_or("")),
        DetailItem::Country => format!(
            "Country*      : {}",
            p.country.as_deref().unwrap_or("<Missing>")
        ),
        DetailItem::Home => format!("Home          : {}", p.home.as_deref().unwrap_or("")),
        DetailItem::Linkedin => format!("LinkedIn      : {}", p.linkedin.as_deref().unwrap_or("")),
        DetailItem::Github => format!("GitHub        : {}", p.github.as_deref().unwrap_or("")),
        DetailItem::Gitlab => format!("GitLab        : {}", p.gitlab.as_deref().unwrap_or("")),
        DetailItem::Crates => format!("Crates        : {}", p.crates.as_deref().unwrap_or("")),
        DetailItem::Technologies => {
            format!("Technologies  : [{}]", p.technologies.join(", "))
        }
        DetailItem::Relationships => {
            let list: Vec<&str> = p
                .relationships
                .as_ref()
                .map(|r| r.iter().map(Relationship::as_str).collect())
                .unwrap_or_default();
            format!("Relationships : [{}]", list.join(", "))
        }
        DetailItem::Languages => {
            format!("Languages     : [{}]", p.languages.join(", "))
        }
        DetailItem::Comment => format!("Comment       : {}", p.comment.as_deref().unwrap_or("")),
        DetailItem::Todo(_) | DetailItem::Event(_) => String::new(),
    }
}

fn draw_edit_modal(
    frame: &mut Frame,
    modal: &EditModal,
    area: Rect,
    locations: &LocationsConfig,
    people_config: &PeopleConfig,
) {
    let popup = centered_rect(70, 60, area);
    frame.render_widget(Clear, popup);

    match modal {
        EditModal::Text {
            label,
            value,
            cursor,
            ..
        } => {
            let display = insert_cursor_marker(value, *cursor);
            let p = Paragraph::new(vec![
                Line::from(display),
                Line::from(""),
                Line::from(Span::styled(
                    "Enter/Esc: Save & exit edit mode",
                    Style::default().fg(Color::DarkGray),
                )),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" Edit {label} "))
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
        EditModal::MultiLineText { textarea, .. } => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(3), Constraint::Length(1)])
                .split(popup);
            frame.render_widget(&**textarea, chunks[0]);
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    "Enter: newline | Up/Down: move lines | Ctrl+S: save & close | Esc: close",
                    Style::default().fg(Color::DarkGray),
                ))),
                chunks[1],
            );
        }
        EditModal::SingleEnum {
            label,
            target,
            filter,
            selected,
            allow_none,
            ..
        } => {
            let options = filtered_single_enum_options(*target, *allow_none, filter, locations);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(3)])
                .split(popup);

            let filter_widget = Paragraph::new(format!("Filter: {filter}_")).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" Select {label} (Enter: Pick, Esc: Cancel) "))
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(filter_widget, chunks[0]);

            let list_items: Vec<ListItem> = options
                .iter()
                .map(|(_, name)| ListItem::new(name.as_str()))
                .collect();
            let list = List::new(list_items)
                .block(Block::default().borders(Borders::ALL))
                .highlight_style(
                    Style::default()
                        .bg(Color::Blue)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                );
            let mut ls = ListState::default();
            if !options.is_empty() {
                ls.select(Some((*selected).min(options.len() - 1)));
            }
            frame.render_stateful_widget(list, chunks[1], &mut ls);
        }
        EditModal::MultiEnum {
            label,
            target,
            selected,
            chosen,
            ..
        } => {
            let names = multi_enum_names(*target, people_config);
            let list_items: Vec<ListItem> = names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let mark = if chosen.contains(&i) { "[x]" } else { "[ ]" };
                    ListItem::new(format!("{mark} {name}"))
                })
                .collect();
            let list = List::new(list_items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(" {label} (Enter/Esc: Save) "))
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .highlight_style(
                    Style::default()
                        .bg(Color::Blue)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                );
            let mut ls = ListState::default();
            if !names.is_empty() {
                ls.select(Some((*selected).min(names.len() - 1)));
            }
            frame.render_stateful_widget(list, popup, &mut ls);
        }
        EditModal::ItemEditor {
            field,
            item_status,
            date,
            date_cursor,
            how,
            text_area,
            ..
        } => {
            let status_prefix = if *field == ItemField::Status {
                "> "
            } else {
                "  "
            };
            let date_prefix = if *field == ItemField::Date {
                "> "
            } else {
                "  "
            };
            let how_prefix = if *field == ItemField::How { "> " } else { "  " };
            let text_prefix = if *field == ItemField::Text {
                "> "
            } else {
                "  "
            };
            let status_str = match item_status {
                ItemKind::Todo => "TODO",
                ItemKind::Event => "DONE",
            };
            let how_str = how.map(|h| h.as_str()).unwrap_or("<None>");
            let date_display = if *field == ItemField::Date {
                insert_cursor_marker(date, *date_cursor)
            } else {
                date.clone()
            };

            let outer_block = Block::default()
                .borders(Borders::ALL)
                .title(" Edit Item ")
                .border_style(Style::default().fg(Color::Yellow));
            let inner = outer_block.inner(popup);
            frame.render_widget(outer_block, popup);

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(3),
                    Constraint::Length(1),
                ])
                .split(inner);

            let meta_lines = vec![
                Line::from(format!("{status_prefix}Status (↑/↓/Space): {status_str}")),
                Line::from(format!("{date_prefix}Date (YYYY.MM.DD) : {date_display}")),
                Line::from(format!("{how_prefix}How (↑/↓ or char) : {how_str}")),
            ];
            frame.render_widget(Paragraph::new(meta_lines), chunks[0]);

            let mut ta = (**text_area).clone();
            let text_border_style = if *field == ItemField::Text {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            ta.set_block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!("{text_prefix}Text"))
                    .border_style(text_border_style),
            );
            frame.render_widget(&ta, chunks[1]);

            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    "Tab: Next | Enter (Text): Newline | Up/Down (Text): Move lines | Ctrl+S: Save | Esc: Options",
                    Style::default().fg(Color::DarkGray),
                ))),
                chunks[2],
            );
        }
        EditModal::ConfirmDelete { kind, .. } => {
            let kind_name = match kind {
                ItemKind::Todo => "TODO",
                ItemKind::Event => "Event",
            };
            let p = Paragraph::new(format!(
                "Delete this {kind_name} item?\n\nPress 'y' to confirm or 'n' / Esc to cancel."
            ))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Confirm Delete ")
                    .border_style(Style::default().fg(Color::Red)),
            )
            .wrap(Wrap { trim: true });
            frame.render_widget(p, popup);
        }
        EditModal::ConfirmClose {
            selected,
            title,
            prompt,
            ..
        } => {
            const OPTIONS: &[(&str, &str)] = &[
                ("s", "Save before closing"),
                ("Esc", "Keep editing"),
                ("f", "Forget about it"),
            ];
            let mut lines = vec![Line::from(*prompt), Line::from("")];
            for (idx, (shortcut, label)) in OPTIONS.iter().enumerate() {
                let marker = if *selected == idx { "> " } else { "  " };
                let style = if *selected == idx {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                lines.push(Line::from(Span::styled(
                    format!("{marker}{label} ({shortcut})"),
                    style,
                )));
            }
            let p = Paragraph::new(lines)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(*title)
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: true });
            frame.render_widget(p, popup);
        }
    }
}

pub(crate) fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn try_match_from(
    chars: &[(usize, usize, char)],
    start_idx: usize,
    query_chars: &[char],
) -> Option<usize> {
    let mut ti = start_idx;
    let mut qi = 0;
    let mut last_matched_end = chars[start_idx].0;
    while qi < query_chars.len() {
        let &(_, end_byte, ch) = chars.get(ti)?;
        let q = query_chars[qi];
        if q.is_ascii_alphabetic() {
            let deu = deunicode::deunicode_char(ch).unwrap_or("");
            if deu.is_empty() {
                return None;
            }
            let mut matched_any = false;
            for d in deu.chars() {
                if qi >= query_chars.len() {
                    break;
                }
                let q_cur = query_chars[qi];
                if !q_cur.is_ascii_alphabetic() || d.to_ascii_lowercase() != q_cur {
                    return None;
                }
                qi += 1;
                matched_any = true;
            }
            if !matched_any {
                return None;
            }
            last_matched_end = end_byte;
            ti += 1;
        } else {
            for lc in ch.to_lowercase() {
                if qi >= query_chars.len() || lc != query_chars[qi] {
                    return None;
                }
                qi += 1;
            }
            last_matched_end = end_byte;
            ti += 1;
        }
    }
    Some(last_matched_end)
}

fn find_search_match_ranges(text: &str, query: &str) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    let query_chars: Vec<char> = query.to_lowercase().chars().collect();
    let chars: Vec<(usize, usize, char)> = text
        .char_indices()
        .map(|(start, ch)| (start, start + ch.len_utf8(), ch))
        .collect();
    let mut ranges = Vec::new();
    let mut ti = 0;
    while ti < chars.len() {
        if let Some(end_byte) = try_match_from(&chars, ti, &query_chars) {
            ranges.push((chars[ti].0, end_byte));
            while ti < chars.len() && chars[ti].0 < end_byte {
                ti += 1;
            }
        } else {
            ti += 1;
        }
    }
    ranges
}

pub fn search_matches(text: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let query_chars: Vec<char> = query.to_lowercase().chars().collect();
    let chars: Vec<(usize, usize, char)> = text
        .char_indices()
        .map(|(start, ch)| (start, start + ch.len_utf8(), ch))
        .collect();
    (0..chars.len()).any(|ti| try_match_from(&chars, ti, &query_chars).is_some())
}

pub fn highlight_matches(text: &str, query: &str) -> Line<'static> {
    if query.is_empty() {
        return Line::from(text.to_string());
    }
    let ranges = find_search_match_ranges(text, query);
    if ranges.is_empty() {
        return Line::from(text.to_string());
    }
    let highlight_style = Style::default()
        .bg(Color::Yellow)
        .fg(Color::Black)
        .add_modifier(Modifier::BOLD);
    let mut spans = Vec::new();
    let mut last = 0;
    for (start, end) in ranges {
        if start > last {
            spans.push(Span::raw(text[last..start].to_string()));
        }
        spans.push(Span::styled(text[start..end].to_string(), highlight_style));
        last = end;
    }
    if last < text.len() {
        spans.push(Span::raw(text[last..].to_string()));
    }
    Line::from(spans)
}

pub(crate) fn insert_char_at(s: &mut String, char_idx: usize, ch: char) {
    let byte_idx = s
        .char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    s.insert(byte_idx, ch);
}

pub(crate) fn remove_char_at(s: &mut String, char_idx: usize) {
    if let Some((byte_idx, _)) = s.char_indices().nth(char_idx) {
        s.remove(byte_idx);
    }
}

fn apply_text_edit_key(value: &mut String, cursor: &mut usize, code: KeyCode) {
    match code {
        KeyCode::Left => {
            *cursor = cursor.saturating_sub(1);
        }
        KeyCode::Right => {
            let len = value.chars().count();
            if *cursor < len {
                *cursor += 1;
            }
        }
        KeyCode::Home => {
            *cursor = 0;
        }
        KeyCode::End => {
            *cursor = value.chars().count();
        }
        KeyCode::Backspace => {
            if *cursor > 0 {
                remove_char_at(value, *cursor - 1);
                *cursor -= 1;
            }
        }
        KeyCode::Delete => {
            if *cursor < value.chars().count() {
                remove_char_at(value, *cursor);
            }
        }
        KeyCode::Char(c) => {
            insert_char_at(value, *cursor, c);
            *cursor += 1;
        }
        _ => {}
    }
}

fn format_key_code(code: KeyCode) -> Option<String> {
    match code {
        KeyCode::Char(c) => Some(format!("'{c}'")),
        KeyCode::Backspace => Some("Backspace".to_string()),
        KeyCode::Enter => Some("Enter".to_string()),
        KeyCode::Left => Some("Left".to_string()),
        KeyCode::Right => Some("Right".to_string()),
        KeyCode::Up => Some("Up".to_string()),
        KeyCode::Down => Some("Down".to_string()),
        KeyCode::Home => Some("Home".to_string()),
        KeyCode::End => Some("End".to_string()),
        KeyCode::PageUp => Some("PageUp".to_string()),
        KeyCode::PageDown => Some("PageDown".to_string()),
        KeyCode::Tab => Some("Tab".to_string()),
        KeyCode::BackTab => Some("Shift+Tab".to_string()),
        KeyCode::Delete => Some("Delete".to_string()),
        KeyCode::Insert => Some("Insert".to_string()),
        KeyCode::F(n) => Some(format!("F{n}")),
        KeyCode::Esc => Some("Esc".to_string()),
        KeyCode::Modifier(_) | KeyCode::Null => None,
        other => Some(format!("{other:?}")),
    }
}

fn insert_cursor_marker(s: &str, char_idx: usize) -> String {
    let byte_idx = s
        .char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let mut out = String::with_capacity(s.len() + 1);
    out.push_str(&s[..byte_idx]);
    out.push('|');
    out.push_str(&s[byte_idx..]);
    out
}

fn set_modal_validation_error(modal: &mut EditModal) {
    match modal {
        EditModal::Text {
            had_validation_error,
            ..
        }
        | EditModal::SingleEnum {
            had_validation_error,
            ..
        }
        | EditModal::MultiEnum {
            had_validation_error,
            ..
        }
        | EditModal::ItemEditor {
            had_validation_error,
            ..
        } => {
            *had_validation_error = true;
        }
        EditModal::ConfirmDelete { .. }
        | EditModal::ConfirmClose { .. }
        | EditModal::MultiLineText { .. } => {}
    }
}

fn opt_string(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn apply_text_target(
    person: &mut Person,
    draft_filename: &mut String,
    filename_manually_edited: &mut bool,
    target: TextTarget,
    value: &str,
) {
    match target {
        TextTarget::Filename => {
            *draft_filename = value.trim().to_string();
            *filename_manually_edited = true;
        }
        TextTarget::Name => {
            person.name = value.trim().to_string();
            if !*filename_manually_edited {
                *draft_filename = slugify_person_filename(&person.name);
            }
        }
        TextTarget::Title => person.title = opt_string(value),
        TextTarget::Birthday => person.birthday = opt_string(value),
        TextTarget::Company => person.company = opt_string(value),
        TextTarget::Home => person.home = opt_string(value),
        TextTarget::Linkedin => person.linkedin = opt_string(value),
        TextTarget::Github => person.github = opt_string(value),
        TextTarget::Gitlab => person.gitlab = opt_string(value),
        TextTarget::Crates => person.crates = opt_string(value),
        TextTarget::Comment => person.comment = opt_string(value),
    }
}

fn filtered_single_enum_options(
    target: SingleEnumTarget,
    allow_none: bool,
    filter: &str,
    locations: &LocationsConfig,
) -> Vec<(Option<usize>, String)> {
    let mut out = Vec::new();
    if allow_none && (filter.is_empty() || search_matches("<none>", filter)) {
        out.push((None, "<None>".to_string()));
    }
    let items: Vec<&str> = match target {
        SingleEnumTarget::Status => Status::ALL.iter().map(Status::as_str).collect(),
        SingleEnumTarget::City => locations.cities.iter().map(String::as_str).collect(),
        SingleEnumTarget::State => locations.states.iter().map(String::as_str).collect(),
        SingleEnumTarget::Country => locations.countries.iter().map(String::as_str).collect(),
    };
    for (idx, name) in items.into_iter().enumerate() {
        if filter.is_empty() || search_matches(name, filter) {
            out.push((Some(idx), name.to_string()));
        }
    }
    out
}

fn apply_single_enum_target(
    person: &mut Person,
    target: SingleEnumTarget,
    selected_idx: Option<usize>,
    locations: &LocationsConfig,
) {
    match target {
        SingleEnumTarget::Status => {
            if let Some(i) = selected_idx {
                person.status = Status::ALL[i];
            }
        }
        SingleEnumTarget::City => {
            person.city = selected_idx.and_then(|i| locations.cities.get(i).cloned());
        }
        SingleEnumTarget::State => {
            person.state = selected_idx.and_then(|i| locations.states.get(i).cloned());
        }
        SingleEnumTarget::Country => {
            person.country = selected_idx.and_then(|i| locations.countries.get(i).cloned());
        }
    }
}

fn multi_enum_len(target: MultiEnumTarget, people_config: &PeopleConfig) -> usize {
    match target {
        MultiEnumTarget::Technologies => people_config.technologies.len(),
        MultiEnumTarget::Relationships => Relationship::ALL.len(),
        MultiEnumTarget::Languages => people_config.languages.len(),
    }
}

fn multi_enum_names(target: MultiEnumTarget, people_config: &PeopleConfig) -> Vec<&str> {
    match target {
        MultiEnumTarget::Technologies => people_config
            .technologies
            .iter()
            .map(String::as_str)
            .collect(),
        MultiEnumTarget::Relationships => {
            Relationship::ALL.iter().map(Relationship::as_str).collect()
        }
        MultiEnumTarget::Languages => people_config.languages.iter().map(String::as_str).collect(),
    }
}

fn apply_multi_enum_target(
    person: &mut Person,
    target: MultiEnumTarget,
    chosen: &[usize],
    people_config: &PeopleConfig,
) {
    match target {
        MultiEnumTarget::Technologies => {
            person.technologies = chosen
                .iter()
                .filter_map(|&i| people_config.technologies.get(i).cloned())
                .collect();
        }
        MultiEnumTarget::Relationships => {
            let rels: Vec<Relationship> = chosen.iter().map(|&i| Relationship::ALL[i]).collect();
            person.relationships = if rels.is_empty() { None } else { Some(rels) };
        }
        MultiEnumTarget::Languages => {
            person.languages = chosen
                .iter()
                .filter_map(|&i| people_config.languages.get(i).cloned())
                .collect();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_and_apply_item_editor(
    person: &mut Person,
    kind: ItemKind,
    index: usize,
    target_kind: ItemKind,
    date: &str,
    how: Option<Channel>,
    text: &str,
    _is_new: bool,
) -> Result<(), String> {
    const MIN_ITEM_VISIBLE_CHARS: usize = 5;
    let visible = text.chars().filter(|c| !c.is_whitespace()).count();
    if visible < MIN_ITEM_VISIBLE_CHARS {
        return Err(format!(
            "Text must have at least {MIN_ITEM_VISIBLE_CHARS} visible characters (press Esc to cancel)"
        ));
    }
    let Some(channel) = how else {
        return Err("Please select a channel for 'How' (press Esc to cancel)".to_string());
    };
    apply_item_editor(person, kind, index, target_kind, date, channel, text);
    Ok(())
}

fn apply_item_editor(
    person: &mut Person,
    kind: ItemKind,
    index: usize,
    target_kind: ItemKind,
    date: &str,
    how: Channel,
    text: &str,
) {
    let trimmed_date = date.trim().to_string();
    let trimmed_text = text.trim().to_string();

    if kind == target_kind {
        match kind {
            ItemKind::Todo => {
                if let Some(t) = person.todo.get_mut(index) {
                    t.date = trimmed_date;
                    t.how = how;
                    t.text = trimmed_text;
                }
            }
            ItemKind::Event => {
                if let Some(e) = person.events.get_mut(index) {
                    e.date = trimmed_date;
                    e.how = how;
                    e.text = trimmed_text;
                }
            }
        }
        return;
    }

    match (kind, target_kind) {
        (ItemKind::Todo, ItemKind::Event) if index < person.todo.len() => {
            person.todo.remove(index);
            person.events.push(Event {
                date: trimmed_date,
                how,
                text: trimmed_text,
            });
        }
        (ItemKind::Event, ItemKind::Todo) if index < person.events.len() => {
            person.events.remove(index);
            person.todo.push(Todo {
                date: trimmed_date,
                how,
                text: trimmed_text,
            });
        }
        _ => {}
    }
}

fn sort_person_items_if_valid(person: &mut Person) {
    if person
        .events
        .iter()
        .all(|e| NaiveDate::parse_from_str(&e.date, "%Y.%m.%d").is_ok())
    {
        person.events.sort_by(|a, b| a.date.cmp(&b.date));
    }
    if person
        .todo
        .iter()
        .all(|t| NaiveDate::parse_from_str(&t.date, "%Y.%m.%d").is_ok())
    {
        person.todo.sort_by(|a, b| a.date.cmp(&b.date));
    }
}

fn cycle_channel(current: Option<Channel>, delta: isize) -> Option<Channel> {
    let total = (Channel::ALL.len() + 1) as isize;
    let cur_idx: isize = match current {
        None => 0,
        Some(c) => Channel::ALL
            .iter()
            .position(|x| *x == c)
            .map(|i| (i + 1) as isize)
            .unwrap_or(0),
    };
    let next_idx = (cur_idx + delta).rem_euclid(total) as usize;
    if next_idx == 0 {
        None
    } else {
        Some(Channel::ALL[next_idx - 1])
    }
}

pub fn run_tui(
    cm_path: &str,
    people: Vec<Person>,
    companies: Vec<Company>,
    todo_days: Option<u8>,
    tui_config: TuiConfig,
    locations: LocationsConfig,
    people_config: PeopleConfig,
) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let events = crate::events::read_organized_events(cm_path)?;
    let event_tasks = crate::events::read_event_tasks_config(cm_path)?;
    let mut app = App::new(
        cm_path,
        people,
        companies,
        todo_days,
        tui_config,
        locations,
        people_config,
    )
    .with_events(events, event_tasks);
    let result = run_event_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> anyhow::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| app.draw(frame))?;
        if event::poll(Duration::from_millis(200))? {
            if let CEvent::Key(key) = event::read()? {
                app.handle_key_event(key);
            }
        }
    }
    Ok(())
}
