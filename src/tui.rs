use std::io;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, NaiveDate};
use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event as CEvent, KeyCode, KeyEvent,
    KeyEventKind, KeyModifiers,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Paragraph, TableState, Wrap,
};
use ratatui::{Frame, Terminal};
use tui_textarea::{CursorMove, TextArea};

use crate::{
    save_item, save_person, slugify_person_filename, Company, Event, GoogleContact, Item,
    LocationsConfig, PeopleConfig, Person, Todo, TuiConfig,
};

pub use crate::tui_meetups::MeetupRow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoRow {
    pub person_idx: usize,
    pub todo_idx: Option<usize>,
    pub item_idx: Option<usize>,
    pub date: String,
    pub person_name: String,
    pub company: String,
    pub company_mapped: bool,
    pub country: String,
    pub how: String,
    pub text: String,
    pub is_overdue: bool,
    pub is_future: bool,
    pub is_birthday: bool,
}

pub use crate::tui_person::{DetailItem, DetailState, PersonReturnTarget};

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
    Facebook,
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
    CompanyPicker {
        filter: String,
        options: Vec<(String, String)>,
        selected: usize,
        snapshot: Person,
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
        how: Option<String>,
        text_area: Box<TextArea<'static>>,
        initial_item_status: ItemKind,
        initial_date: String,
        initial_how: Option<String>,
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
    ConfirmExistingPerson {
        selected: usize,
        filename: String,
        existing_person_idx: Option<usize>,
        existing_name: Option<String>,
    },
}

impl EditModal {
    pub(crate) fn text(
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

    pub(crate) fn multiline_text(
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

    pub(crate) fn single_enum(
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

    pub(crate) fn company_picker(
        current: Option<&str>,
        companies: &[Company],
        snapshot: Person,
    ) -> Self {
        let mut options: Vec<(String, String)> = companies
            .iter()
            .map(|c| (crate::company_filename(c), c.name.clone()))
            .collect();
        options.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

        let (filter, selected) = match current {
            None => (String::new(), 0),
            Some(val) => {
                if let Some(pos) = options.iter().position(|(fname, _)| {
                    fname == val
                        || val
                            == crate::company_filename(&Company {
                                filename: fname.clone(),
                                name: String::new(),
                                url: String::new(),
                                address: None,
                                comments: None,
                                meetups: Vec::new(),
                            })
                }) {
                    (String::new(), pos + 1)
                } else {
                    (val.to_string(), 0)
                }
            }
        };

        Self::CompanyPicker {
            filter,
            options,
            selected,
            snapshot,
        }
    }

    pub(crate) fn multi_enum(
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
    pub(crate) fn item_editor(
        kind: ItemKind,
        index: usize,
        item_status: ItemKind,
        date: String,
        how: Option<String>,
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
            how: how.clone(),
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

    pub(crate) fn confirm_close(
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

pub(crate) fn optional_list_index(
    current: Option<&str>,
    options: &[String],
    allow_none: bool,
) -> usize {
    let offset = usize::from(allow_none);
    current
        .and_then(|val| options.iter().position(|x| x == val))
        .map(|i| i + offset)
        .unwrap_or(0)
}

pub(crate) fn selected_indices<T>(items: &[T], mut pred: impl FnMut(&T) -> bool) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| pred(item).then_some(i))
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
pub struct PostponeState {
    pub person_idx: Option<usize>,
    pub todo_idx: usize,
    pub item_idx: Option<usize>,
    pub selected: usize,
    pub custom_days: String,
}

#[derive(Debug, Clone)]
pub struct DeletePersonState {
    pub person_idx: usize,
    pub person_name: String,
}

#[derive(Debug, Clone)]
pub struct DeleteTodoState {
    pub person_idx: Option<usize>,
    pub todo_idx: usize,
    pub item_idx: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListScreen {
    Todo,
    Meetups,
    Companies,
    Events,
    People,
    GoogleContacts,
}

impl ListScreen {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Todo => "TODOs",
            Self::Meetups => "Meetups",
            Self::Companies => "Companies",
            Self::Events => "Events",
            Self::People => "People",
            Self::GoogleContacts => "Google Contacts",
        }
    }

    pub(crate) const fn hotkey(self) -> char {
        match self {
            Self::Todo => 't',
            Self::Meetups => 'm',
            Self::Companies => 'c',
            Self::Events => 'e',
            Self::People => 'p',
            Self::GoogleContacts => 'g',
        }
    }
}

const LIST_CYCLE: &[ListScreen] = &[
    ListScreen::Todo,
    ListScreen::Meetups,
    ListScreen::Companies,
    ListScreen::Events,
    ListScreen::People,
    ListScreen::GoogleContacts,
];

#[derive(Debug, Clone)]
pub enum Screen {
    TodoList,
    MeetupsList,
    CompaniesList,
    PeopleList,
    GoogleContactsList,
    GoogleContactDetail(Box<crate::tui_google::GoogleContactDetailState>),
    PersonDetail(Box<DetailState>),
    NewPerson(Box<DetailState>),
    CompanyDetail(Box<crate::tui_company::CompanyDetailState>),
    NewCompany(Box<crate::tui_company::CompanyDetailState>),
    EventsList,
    EventDetail(Box<crate::tui_events::EventDetailState>),
    NewEvent(Box<crate::tui_events::EventDetailState>),
    Config(Box<crate::tui_config::ConfigState>),
}

impl Screen {
    pub(crate) fn as_list(&self) -> Option<ListScreen> {
        match self {
            Self::TodoList => Some(ListScreen::Todo),
            Self::MeetupsList => Some(ListScreen::Meetups),
            Self::CompaniesList => Some(ListScreen::Companies),
            Self::EventsList => Some(ListScreen::Events),
            Self::PeopleList => Some(ListScreen::People),
            Self::GoogleContactsList => Some(ListScreen::GoogleContacts),
            _ => None,
        }
    }

    pub(crate) fn from_list(list: ListScreen) -> Self {
        match list {
            ListScreen::Todo => Self::TodoList,
            ListScreen::Meetups => Self::MeetupsList,
            ListScreen::Companies => Self::CompaniesList,
            ListScreen::Events => Self::EventsList,
            ListScreen::People => Self::PeopleList,
            ListScreen::GoogleContacts => Self::GoogleContactsList,
        }
    }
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
    pub companies_table_state: TableState,
    pub companies_filter: String,
    pub companies_filter_active: bool,
    pub people_table_state: TableState,
    pub people_country_filter: String,
    pub people_filter_active: bool,
    pub google_contacts: Vec<GoogleContact>,
    pub google_contacts_table_state: TableState,
    pub google_contacts_filter: String,
    pub google_contacts_filter_active: bool,
    pub events: Vec<crate::events::OrganizedEvent>,
    pub event_tasks_config: crate::events::EventTasksConfig,
    pub events_table_state: TableState,
    pub items: Vec<Item>,
    pub item_modal: Option<crate::tui_item::StandaloneItemModal>,
    pub screen: Screen,
    pub error_message: Option<String>,
    pub status_message: Option<String>,
    pub show_help: bool,
    pub postpone_modal: Option<PostponeState>,
    pub delete_person_modal: Option<DeletePersonState>,
    pub delete_todo_modal: Option<DeleteTodoState>,
    pub view_jump_modal: Option<usize>,
    pub clipboard: String,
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
            companies_table_state: TableState::default(),
            companies_filter: String::new(),
            companies_filter_active: false,
            people_table_state: TableState::default(),
            people_country_filter: String::new(),
            people_filter_active: false,
            google_contacts: Vec::new(),
            google_contacts_table_state: TableState::default(),
            google_contacts_filter: String::new(),
            google_contacts_filter_active: false,
            events: Vec::new(),
            event_tasks_config: crate::events::EventTasksConfig::default(),
            events_table_state: TableState::default(),
            items: Vec::new(),
            item_modal: None,
            screen: Screen::TodoList,
            error_message: None,
            status_message: None,
            show_help: false,
            postpone_modal: None,
            delete_person_modal: None,
            delete_todo_modal: None,
            view_jump_modal: None,
            clipboard: String::new(),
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

    pub fn with_items(mut self, items: Vec<Item>) -> Self {
        self.items = items;
        self.normalize_table_selection();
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

    pub fn with_google_contacts(mut self, google_contacts: Vec<GoogleContact>) -> Self {
        self.google_contacts = google_contacts;
        crate::tui_google::normalize_google_contacts_selection(&mut self);
        self
    }

    pub fn meetup_rows(&self) -> Vec<MeetupRow> {
        crate::tui_meetups::meetup_rows(self)
    }

    pub(crate) fn normalize_meetups_selection(&mut self) {
        crate::tui_meetups::normalize_meetups_selection(self);
    }

    pub fn due_todos(&self) -> Vec<TodoRow> {
        crate::tui_todo::due_todos(self)
    }

    pub fn normalize_table_selection(&mut self) {
        crate::tui_todo::normalize_table_selection(self);
    }

    pub(crate) fn normalize_list(&mut self, list: ListScreen) {
        match list {
            ListScreen::Todo => self.normalize_table_selection(),
            ListScreen::Meetups => self.normalize_meetups_selection(),
            ListScreen::Companies => crate::tui_companies::normalize_companies_selection(self),
            ListScreen::Events => crate::tui_events::normalize_events_selection(self),
            ListScreen::People => crate::tui_people::normalize_people_selection(self),
            ListScreen::GoogleContacts => {
                crate::tui_google::normalize_google_contacts_selection(self)
            }
        }
    }

    pub(crate) fn cycle_list(&mut self, forward: bool) {
        let Some(cur) = self.screen.as_list() else {
            return;
        };
        let pos = LIST_CYCLE.iter().position(|&s| s == cur).unwrap_or(0);
        let len = LIST_CYCLE.len();
        let next_pos = if forward {
            (pos + 1) % len
        } else {
            (pos + len - 1) % len
        };
        let target = LIST_CYCLE[next_pos];
        self.status_message = None;
        self.screen = Screen::from_list(target);
        self.normalize_list(target);
    }

    pub(crate) fn return_to_todo_list(&mut self) {
        self.status_message = None;
        self.screen = Screen::TodoList;
        self.normalize_table_selection();
    }

    fn is_input_active(&self) -> bool {
        if self.postpone_modal.is_some()
            || self.delete_person_modal.is_some()
            || self.delete_todo_modal.is_some()
            || self.view_jump_modal.is_some()
            || self.item_modal.is_some()
        {
            return true;
        }
        match &self.screen {
            Screen::TodoList => self.search_active,
            Screen::CompaniesList => self.companies_filter_active,
            Screen::PeopleList => self.people_filter_active,
            Screen::GoogleContactsList => self.google_contacts_filter_active,
            Screen::MeetupsList | Screen::EventsList | Screen::GoogleContactDetail(_) => false,
            Screen::PersonDetail(st) | Screen::NewPerson(st) => st.edit_modal.is_some(),
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => {
                crate::tui_company::is_input_active(&self.screen)
            }
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::is_input_active(&self.screen)
            }
            Screen::Config(_) => crate::tui_config::is_input_active(&self.screen),
        }
    }

    pub fn is_textarea_active(&self) -> bool {
        if self.show_help
            || self.error_message.is_some()
            || self.postpone_modal.is_some()
            || self.delete_person_modal.is_some()
            || self.delete_todo_modal.is_some()
            || self.view_jump_modal.is_some()
        {
            return false;
        }
        if let Some(modal) = &self.item_modal {
            return crate::tui_item::is_textarea_active(modal);
        }
        match &self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => matches!(
                st.edit_modal,
                Some(EditModal::MultiLineText { .. })
                    | Some(EditModal::ItemEditor {
                        field: ItemField::Text,
                        ..
                    })
            ),
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => {
                crate::tui_company::is_textarea_active(&self.screen)
            }
            _ => false,
        }
    }

    pub fn is_text_edit_active(&self) -> bool {
        if self.is_textarea_active() {
            return true;
        }
        if self.show_help
            || self.error_message.is_some()
            || self.postpone_modal.is_some()
            || self.delete_person_modal.is_some()
            || self.delete_todo_modal.is_some()
            || self.view_jump_modal.is_some()
        {
            return false;
        }
        if let Some(modal) = &self.item_modal {
            return crate::tui_item::is_text_edit_active(modal);
        }
        match &self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => matches!(
                st.edit_modal,
                Some(EditModal::Text { .. })
                    | Some(EditModal::ItemEditor {
                        field: ItemField::Date,
                        ..
                    })
            ),
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => {
                crate::tui_company::is_text_edit_active(&self.screen)
            }
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::is_text_edit_active(&self.screen)
            }
            Screen::Config(_) => crate::tui_config::is_text_edit_active(&self.screen),
            _ => false,
        }
    }

    pub fn handle_paste_event(&mut self, text: &str) {
        if self.show_help
            || self.error_message.is_some()
            || self.postpone_modal.is_some()
            || self.delete_person_modal.is_some()
            || self.delete_todo_modal.is_some()
            || self.view_jump_modal.is_some()
        {
            return;
        }
        if let Some(modal) = &mut self.item_modal {
            crate::tui_item::handle_paste(modal, text);
            return;
        }
        match &mut self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => match &mut st.edit_modal {
                Some(EditModal::Text { value, cursor, .. }) => {
                    paste_text_at_cursor(value, cursor, text, false);
                }
                Some(EditModal::MultiLineText { textarea, .. }) => {
                    textarea.insert_str(text);
                }
                Some(EditModal::ItemEditor {
                    field: ItemField::Date,
                    date,
                    date_cursor,
                    ..
                }) => {
                    paste_text_at_cursor(date, date_cursor, text, false);
                }
                Some(EditModal::ItemEditor {
                    field: ItemField::Text,
                    text_area,
                    ..
                }) => {
                    text_area.insert_str(text);
                }
                _ => {}
            },
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => {
                crate::tui_company::handle_company_paste(&mut self.screen, text);
            }
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::handle_event_paste(&mut self.screen, text);
            }
            Screen::Config(_) => {
                crate::tui_config::handle_config_paste(&mut self.screen, text);
            }
            _ => {}
        }
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.code == KeyCode::Char('c')
            && key.modifiers.contains(KeyModifiers::CONTROL)
            && !self.is_text_edit_active()
        {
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
        if self.delete_todo_modal.is_some() {
            self.handle_delete_todo_key(key);
            return;
        }
        if self.view_jump_modal.is_some() {
            self.handle_view_jump_key(key);
            return;
        }
        if self.item_modal.is_some() {
            crate::tui_item::handle_standalone_item_modal_key(self, key);
            return;
        }
        if !self.is_input_active() && key.code == KeyCode::Char('h') {
            self.show_help = true;
            return;
        }
        if !self.is_input_active()
            && key.code == KeyCode::Char('g')
            && key.modifiers.contains(KeyModifiers::CONTROL)
            && self.screen.as_list().is_some()
        {
            let cur_idx = self
                .screen
                .as_list()
                .and_then(|cur| LIST_CYCLE.iter().position(|&s| s == cur))
                .unwrap_or(0);
            self.view_jump_modal = Some(cur_idx);
            return;
        }
        if !self.is_input_active()
            && key.code == KeyCode::Char('c')
            && key.modifiers.contains(KeyModifiers::ALT)
            && self.screen.as_list().is_some()
        {
            crate::tui_config::open_config_screen(self);
            return;
        }
        match &self.screen {
            Screen::TodoList => crate::tui_todo::handle_todo_list_key(self, key),
            Screen::MeetupsList => crate::tui_meetups::handle_meetups_list_key(self, key),
            Screen::CompaniesList => crate::tui_companies::handle_companies_list_key(self, key),
            Screen::PeopleList => crate::tui_people::handle_people_list_key(self, key),
            Screen::GoogleContactsList => {
                crate::tui_google::handle_google_contacts_list_key(self, key)
            }
            Screen::GoogleContactDetail(_) => {
                crate::tui_google::handle_google_contact_detail_key(self, key)
            }
            Screen::PersonDetail(_) | Screen::NewPerson(_) => {
                crate::tui_person::handle_detail_key(self, key)
            }
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => {
                crate::tui_company::handle_company_detail_key(self, key)
            }
            Screen::EventsList => crate::tui_events::handle_events_list_key(self, key),
            Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::handle_event_detail_key(self, key)
            }
            Screen::Config(_) => crate::tui_config::handle_config_key(self, key),
        }
    }

    pub(crate) fn show_unknown_key_error(&mut self, key: KeyEvent) {
        if let Some(name) = format_key_code(key.code) {
            self.error_message = Some(format!("Unknown key {name} (press 'h' for help)."));
        }
    }

    pub(crate) fn handle_modal_key(&mut self, key: KeyEvent) {
        let step = self.tui_config.effective_page_size();
        let action = self.dispatch_modal_key(key, step);
        self.apply_modal_action(action);
    }

    fn dispatch_modal_key(&mut self, key: KeyEvent, step: usize) -> ModalAction {
        let (Screen::PersonDetail(st) | Screen::NewPerson(st)) = &mut self.screen else {
            return ModalAction::None;
        };
        let Some(modal) = &mut st.edit_modal else {
            return ModalAction::None;
        };
        match modal {
            EditModal::Text { .. } => handle_text_modal_key(st, key, &mut self.clipboard),
            EditModal::MultiLineText { .. } => {
                handle_multiline_modal_key(st, key, &mut self.clipboard)
            }
            EditModal::SingleEnum { .. } => {
                handle_single_enum_modal_key(st, key, step, &self.locations, &self.people_config)
            }
            EditModal::CompanyPicker { .. } => handle_company_picker_modal_key(st, key, step),
            EditModal::MultiEnum { .. } => {
                handle_multi_enum_modal_key(st, key, step, &self.people_config)
            }
            EditModal::ItemEditor { .. } => handle_item_editor_modal_key(
                st,
                key,
                &self.people_config.channels,
                &mut self.clipboard,
            ),
            EditModal::ConfirmDelete { kind, index } => match parse_yes_no_key(key.code) {
                ConfirmDecision::Confirmed => ModalAction::ConfirmDelete(*kind, *index),
                ConfirmDecision::Cancelled => ModalAction::CancelDelete,
                ConfirmDecision::Pending => ModalAction::None,
            },
            EditModal::ConfirmClose { selected, .. } => {
                handle_confirm_close_modal_key(selected, key)
            }
            EditModal::ConfirmExistingPerson { .. } => {
                handle_confirm_existing_person_modal_key(modal, key)
            }
        }
    }

    fn apply_modal_action(&mut self, action: ModalAction) {
        match action {
            ModalAction::None => {}
            ModalAction::Commit => {
                crate::tui_person::finish_edit_modal(self);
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
                crate::tui_person::delete_item(self, kind, idx);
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
            ModalAction::SaveConfirmedClose => self.save_confirmed_close(),
            ModalAction::KeepEditing => {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut self.screen {
                    if let Some(EditModal::ConfirmClose { resume_modal, .. }) = st.edit_modal.take()
                    {
                        st.edit_modal = resume_modal.map(|b| *b);
                    }
                }
            }
            ModalAction::DiscardConfirmedClose => self.discard_confirmed_close(),
            ModalAction::ViewExistingPerson(existing_idx, filename) => {
                self.view_existing_person(existing_idx, filename);
            }
            ModalAction::DiscardNewPerson => {
                let return_to = match &self.screen {
                    Screen::NewPerson(st) => st.return_to.clone(),
                    _ => PersonReturnTarget::TodoList,
                };
                crate::tui_person::leave_person_detail(self, return_to);
                self.status_message = Some("New person discarded.".to_string());
            }
            ModalAction::OpenNewCompany => {
                let mut company_state =
                    crate::tui_company::CompanyDetailState::for_new(&self.cm_path);
                company_state.return_to = crate::tui_company::CompanyReturnTarget::PersonScreen(
                    Box::new(self.screen.clone()),
                );
                self.error_message = None;
                self.status_message = None;
                self.screen = Screen::NewCompany(Box::new(company_state));
            }
            ModalAction::ValidationError(msg) => {
                self.error_message = Some(msg);
            }
        }
    }

    fn take_confirm_close_resume(st: &mut DetailState) -> Option<Box<EditModal>> {
        match st.edit_modal.take() {
            Some(EditModal::ConfirmClose { resume_modal, .. }) => resume_modal,
            other => {
                st.edit_modal = other;
                None
            }
        }
    }

    fn save_confirmed_close(&mut self) {
        let commit_res = match &mut self.screen {
            Screen::PersonDetail(st) | Screen::NewPerson(st) => {
                let Some(mut item_modal) = Self::take_confirm_close_resume(st) else {
                    crate::tui_person::save_current_screen(self);
                    return;
                };
                let res = commit_resumed_modal(&mut item_modal, st);
                st.edit_modal = Some(*item_modal);
                res
            }
            _ => return,
        };
        match commit_res {
            Ok(()) => crate::tui_person::finish_edit_modal(self),
            Err(msg) => self.error_message = Some(msg),
        }
    }

    fn discard_confirmed_close(&mut self) {
        let (Screen::PersonDetail(st) | Screen::NewPerson(st)) = &mut self.screen else {
            return;
        };
        let Some(item_modal) = Self::take_confirm_close_resume(st) else {
            let return_to = st.return_to.clone();
            crate::tui_person::leave_person_detail(self, return_to);
            return;
        };

        match *item_modal {
            EditModal::ItemEditor { snapshot, .. } => {
                st.draft = snapshot;
                st.clamp_focus();
            }
            EditModal::MultiLineText {
                snapshot,
                filename_snapshot,
                ..
            } => {
                st.draft = snapshot;
                st.draft_filename = filename_snapshot;
                st.clamp_focus();
            }
            _ => {}
        }
        self.error_message = None;
    }

    fn view_existing_person(&mut self, existing_idx: Option<usize>, filename: String) {
        let prev_new_person = match &mut self.screen {
            Screen::NewPerson(st) => {
                let mut cloned = st.clone();
                cloned.edit_modal = None;
                cloned.clamp_focus();
                Some(cloned)
            }
            _ => None,
        };
        let existing_person = if let Some(idx) = existing_idx {
            self.people.get(idx).cloned().map(|p| (idx, p))
        } else {
            self.load_existing_person_by_filename(&filename)
        };
        if let Some((idx, person)) = existing_person {
            let mut state = DetailState::for_existing(idx, person, None);
            if let Some(prev) = prev_new_person {
                state.return_to = PersonReturnTarget::NewPerson(prev);
            }
            self.error_message = None;
            self.status_message = None;
            self.screen = Screen::PersonDetail(Box::new(state));
        }
    }

    fn load_existing_person_by_filename(&mut self, filename: &str) -> Option<(usize, Person)> {
        let path = self.cm_path.join("people").join(filename);
        match std::fs::read_to_string(&path)
            .map_err(anyhow::Error::from)
            .and_then(|s| serde_yml::from_str::<Person>(&s).map_err(anyhow::Error::from))
        {
            Ok(mut person) => {
                person.filename = path.to_string_lossy().to_string();
                let idx = self.people.len();
                self.people.push(person.clone());
                Some((idx, person))
            }
            Err(err) => {
                self.error_message = Some(format!("Failed to load '{filename}': {err}"));
                None
            }
        }
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        match self.screen.clone() {
            Screen::TodoList => crate::tui_todo::draw_todo_list(self, frame),
            Screen::MeetupsList => crate::tui_meetups::draw_meetups_list(self, frame),
            Screen::CompaniesList => crate::tui_companies::draw_companies_list(self, frame),
            Screen::PeopleList => crate::tui_people::draw_people_list(self, frame),
            Screen::GoogleContactsList => crate::tui_google::draw_google_contacts_list(self, frame),
            Screen::GoogleContactDetail(st) => {
                crate::tui_google::draw_google_contact_detail(self, frame, &st)
            }
            Screen::PersonDetail(st) => {
                crate::tui_person::draw_detail_view(self, frame, &st, false)
            }
            Screen::NewPerson(st) => crate::tui_person::draw_detail_view(self, frame, &st, true),
            Screen::CompanyDetail(st) => {
                crate::tui_company::draw_company_detail(self, frame, &st, false)
            }
            Screen::NewCompany(st) => {
                crate::tui_company::draw_company_detail(self, frame, &st, true)
            }
            Screen::EventsList => crate::tui_events::draw_events_list(self, frame),
            Screen::EventDetail(st) => {
                crate::tui_events::draw_event_detail(self, frame, &st, false)
            }
            Screen::NewEvent(st) => crate::tui_events::draw_event_detail(self, frame, &st, true),
            Screen::Config(st) => crate::tui_config::draw_config_view(self, frame, &st),
        }
        if let Some(postpone) = &self.postpone_modal {
            self.draw_postpone_popup(frame, postpone);
        }
        if let Some(del) = &self.delete_person_modal {
            self.draw_delete_person_popup(frame, del);
        }
        if let Some(del) = &self.delete_todo_modal {
            self.draw_delete_todo_popup(frame, del);
        }
        if let Some(selected) = self.view_jump_modal {
            self.draw_view_jump_popup(frame, selected);
        }
        if let Some(modal) = &self.item_modal {
            crate::tui_item::draw_standalone_item_modal(frame, modal);
        }
        if self.show_help {
            self.draw_help_popup(frame);
        }
        if let Some(err) = &self.error_message {
            self.draw_error_popup(frame, err);
        }
    }

    fn handle_view_jump_key(&mut self, key: KeyEvent) {
        let Some(mut selected) = self.view_jump_modal.take() else {
            return;
        };
        match key.code {
            KeyCode::Esc => {
                return;
            }
            KeyCode::Up => {
                selected = selected.saturating_sub(1);
            }
            KeyCode::Down => {
                if selected + 1 < LIST_CYCLE.len() {
                    selected += 1;
                }
            }
            KeyCode::Enter => {
                let target = LIST_CYCLE[selected];
                self.status_message = None;
                self.error_message = None;
                self.screen = Screen::from_list(target);
                self.normalize_list(target);
                return;
            }
            KeyCode::Char(ch) => {
                let lower = ch.to_ascii_lowercase();
                if let Some(&target) = LIST_CYCLE.iter().find(|s| s.hotkey() == lower) {
                    self.status_message = None;
                    self.error_message = None;
                    self.screen = Screen::from_list(target);
                    self.normalize_list(target);
                    return;
                }
            }
            _ => {}
        }
        self.view_jump_modal = Some(selected);
    }

    fn draw_view_jump_popup(&self, frame: &mut Frame, selected: usize) {
        let popup = centered_rect(42, 34, frame.area());
        frame.render_widget(Clear, popup);

        let items: Vec<ListItem> = LIST_CYCLE
            .iter()
            .map(|s| ListItem::new(format!("[{}] {}", s.hotkey(), s.label())))
            .collect();
        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Go to View (Enter: Switch, Esc: Cancel) ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            );
        let mut ls = ListState::default();
        ls.select(Some(selected.min(LIST_CYCLE.len() - 1)));
        frame.render_stateful_widget(list, popup, &mut ls);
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
                    self.apply_postpone(state.person_idx, state.todo_idx, state.item_idx, *days);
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
                self.apply_postpone(state.person_idx, state.todo_idx, state.item_idx, days);
                return;
            }
            _ => {}
        }

        self.postpone_modal = Some(state);
    }

    fn apply_postpone(
        &mut self,
        person_idx: Option<usize>,
        todo_idx: usize,
        item_idx: Option<usize>,
        days: i64,
    ) {
        let new_date_for = |old_date: &str, today: NaiveDate| -> String {
            let base = NaiveDate::parse_from_str(old_date, "%Y.%m.%d")
                .map(|d| d.max(today))
                .unwrap_or(today);
            (base + chrono::Duration::days(days))
                .format("%Y.%m.%d")
                .to_string()
        };

        if let Some(iidx) = item_idx {
            let Some(mut updated) = self.items.get(iidx).cloned() else {
                return;
            };
            let new_date = new_date_for(&updated.date, self.today);
            updated.date = new_date.clone();
            match save_item(&updated, &self.people_config) {
                Ok(()) => {
                    self.items[iidx] = updated;
                    self.normalize_table_selection();
                    self.error_message = None;
                    self.status_message = Some(format!("Postponed TODO to {new_date}."));
                }
                Err(err) => {
                    self.error_message = Some(format!("Failed to postpone TODO: {err}"));
                }
            }
            return;
        }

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

        match parse_yes_no_key(key.code) {
            ConfirmDecision::Confirmed => {
                let Some(person) = self.people.get(state.person_idx) else {
                    return;
                };
                let filename = person.filename.clone();
                match std::fs::remove_file(&filename) {
                    Ok(()) => {
                        self.people.remove(state.person_idx);
                        self.normalize_table_selection();
                        crate::tui_people::normalize_people_selection(self);
                        self.error_message = None;
                        self.status_message = Some(format!("Deleted {}.", state.person_name));
                    }
                    Err(err) => {
                        self.error_message = Some(format!("Failed to delete person: {err}"));
                    }
                }
            }
            ConfirmDecision::Cancelled => {}
            ConfirmDecision::Pending => {
                // No default action: keep modal open until explicit y/n/Esc
                self.delete_person_modal = Some(state);
            }
        }
    }

    fn draw_delete_person_popup(&self, frame: &mut Frame, state: &DeletePersonState) {
        let popup = centered_rect(54, 30, frame.area());
        let message = format!(
            "Delete {}?\n\nThis will permanently remove the person file.\n\nPress 'y' to confirm or 'n' / Esc to cancel.",
            state.person_name
        );
        draw_confirm_popup(frame, popup, " Confirm Delete Person ", &message);
    }

    fn handle_delete_todo_key(&mut self, key: KeyEvent) {
        let Some(state) = self.delete_todo_modal.take() else {
            return;
        };

        match parse_yes_no_key(key.code) {
            ConfirmDecision::Confirmed => self.execute_delete_todo(&state),
            ConfirmDecision::Cancelled => {}
            ConfirmDecision::Pending => {
                self.delete_todo_modal = Some(state);
            }
        }
    }

    fn execute_delete_todo(&mut self, state: &DeleteTodoState) {
        if let Some(item_idx) = state.item_idx {
            let Some(item) = self.items.get(item_idx) else {
                return;
            };
            let filename = item.filename.clone();
            match std::fs::remove_file(&filename) {
                Ok(()) => {
                    self.items.remove(item_idx);
                    self.normalize_table_selection();
                    self.error_message = None;
                    self.status_message = Some("Deleted TODO item.".to_string());
                }
                Err(err) => {
                    self.error_message = Some(format!("Failed to delete TODO: {err}"));
                }
            }
        } else if let Some(person_idx) = state.person_idx {
            let Some(original) = self.people.get(person_idx).cloned() else {
                return;
            };
            let mut updated = original;
            if state.todo_idx >= updated.todo.len() {
                return;
            }
            updated.todo.remove(state.todo_idx);
            match save_person(&updated, self.today, &self.locations, &self.people_config) {
                Ok(()) => {
                    self.people[person_idx] = updated;
                    self.normalize_table_selection();
                    self.error_message = None;
                    self.status_message = Some("Deleted TODO item.".to_string());
                }
                Err(err) => {
                    self.error_message = Some(format!("Failed to delete TODO: {err}"));
                }
            }
        }
    }

    fn draw_delete_todo_popup(&self, frame: &mut Frame, state: &DeleteTodoState) {
        let popup = centered_rect(54, 30, frame.area());
        let message = format!(
            "Delete TODO item?\n\n{}\n\nPress 'y' to confirm or 'n' / Esc to cancel.",
            state.text
        );
        draw_confirm_popup(frame, popup, " Confirm Delete TODO ", &message);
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

        let (section_title, entries): (&str, Vec<(&str, String)>) = match &self.screen {
            Screen::TodoList => {
                crate::tui_todo::help_entries(self.tui_config.effective_page_size())
            }
            Screen::MeetupsList => {
                crate::tui_meetups::help_entries(self.tui_config.effective_page_size())
            }
            Screen::CompaniesList => {
                crate::tui_companies::help_entries(self.tui_config.effective_page_size())
            }
            Screen::PersonDetail(_) | Screen::NewPerson(_) => {
                crate::tui_person::help_entries(&self.screen, self.tui_config.effective_page_size())
                    .unwrap()
            }
            Screen::CompanyDetail(_) | Screen::NewCompany(_) => crate::tui_company::help_entries(
                &self.screen,
                self.tui_config.effective_page_size(),
            )
            .unwrap(),
            Screen::PeopleList => {
                crate::tui_people::help_entries(self.tui_config.effective_page_size())
            }
            Screen::GoogleContactsList => {
                crate::tui_google::help_entries(self.tui_config.effective_page_size())
            }
            Screen::GoogleContactDetail(_) => {
                crate::tui_google::detail_help_entries(self.tui_config.effective_page_size())
            }
            Screen::EventsList | Screen::EventDetail(_) | Screen::NewEvent(_) => {
                crate::tui_events::help_entries(&self.screen, self.tui_config.effective_page_size())
                    .unwrap()
            }
            Screen::Config(_) => {
                crate::tui_config::help_entries(&self.screen, self.tui_config.effective_page_size())
                    .unwrap()
            }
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
}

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
    ViewExistingPerson(Option<usize>, String),
    DiscardNewPerson,
    OpenNewCompany,
    ValidationError(String),
}

fn handle_text_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    clipboard: &mut String,
) -> ModalAction {
    let Some(EditModal::Text {
        target,
        value,
        cursor,
        snapshot,
        filename_snapshot,
        had_validation_error,
        ..
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };
    match key.code {
        KeyCode::Enter => {
            apply_text_target(
                &mut st.draft,
                &mut st.draft_filename,
                &mut st.filename_manually_edited,
                *target,
                value,
            );
            ModalAction::Commit
        }
        KeyCode::Esc => {
            if *had_validation_error {
                ModalAction::CancelAndRevert(
                    Box::new(snapshot.clone()),
                    Some(filename_snapshot.clone()),
                )
            } else {
                apply_text_target(
                    &mut st.draft,
                    &mut st.draft_filename,
                    &mut st.filename_manually_edited,
                    *target,
                    value,
                );
                ModalAction::Commit
            }
        }
        _ => {
            apply_text_edit_key_with_clipboard(value, cursor, key, clipboard, false);
            ModalAction::None
        }
    }
}

fn handle_multiline_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    clipboard: &mut String,
) -> ModalAction {
    let Some(EditModal::MultiLineText {
        target,
        textarea,
        initial_text,
        snapshot,
        filename_snapshot,
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };
    match key.code {
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let val = textarea.lines().join("\n");
            apply_text_target(
                &mut st.draft,
                &mut st.draft_filename,
                &mut st.filename_manually_edited,
                *target,
                &val,
            );
            ModalAction::Commit
        }
        KeyCode::Esc => {
            if textarea.lines().join("\n") == *initial_text {
                ModalAction::CancelAndRevert(
                    Box::new(snapshot.clone()),
                    Some(filename_snapshot.clone()),
                )
            } else {
                ModalAction::PromptCloseItem
            }
        }
        _ => {
            textarea_input_with_clipboard(textarea, key, clipboard);
            ModalAction::None
        }
    }
}

fn step_list_selection(selected: &mut usize, len: usize, step: usize, code: KeyCode) -> bool {
    match code {
        KeyCode::Up => *selected = selected.saturating_sub(1),
        KeyCode::Down if len > 0 && *selected + 1 < len => *selected += 1,
        KeyCode::PageUp => *selected = selected.saturating_sub(step),
        KeyCode::PageDown if len > 0 => *selected = (*selected + step).min(len - 1),
        _ => return false,
    }
    true
}

fn handle_single_enum_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    step: usize,
    locations: &LocationsConfig,
    people_config: &PeopleConfig,
) -> ModalAction {
    let Some(EditModal::SingleEnum {
        target,
        filter,
        selected,
        allow_none,
        snapshot,
        ..
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };
    let options =
        filtered_single_enum_options(*target, *allow_none, filter, locations, people_config);
    if step_list_selection(selected, options.len(), step, key.code) {
        return ModalAction::None;
    }
    match key.code {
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
                    locations,
                    people_config,
                );
                return ModalAction::Commit;
            }
        }
        KeyCode::Esc => return ModalAction::CancelAndRevert(Box::new(snapshot.clone()), None),
        _ => {}
    }
    ModalAction::None
}

fn handle_company_picker_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    step: usize,
) -> ModalAction {
    let Some(EditModal::CompanyPicker {
        filter,
        options,
        selected,
        snapshot,
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };
    let rows = company_picker_rows(options, filter);
    if step_list_selection(selected, rows.len(), step, key.code) {
        return ModalAction::None;
    }
    match key.code {
        KeyCode::Backspace => {
            filter.pop();
            *selected = 0;
        }
        KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            return ModalAction::OpenNewCompany;
        }
        KeyCode::Char(c) => {
            filter.push(c);
            *selected = 0;
        }
        KeyCode::Enter => {
            if let Some((val, _)) = rows.get(*selected) {
                st.draft.company = val.clone();
                return ModalAction::Commit;
            }
        }
        KeyCode::Esc => return ModalAction::CancelAndRevert(Box::new(snapshot.clone()), None),
        _ => {}
    }
    ModalAction::None
}

fn handle_multi_enum_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    step: usize,
    people_config: &PeopleConfig,
) -> ModalAction {
    let Some(EditModal::MultiEnum {
        target,
        selected,
        chosen,
        ..
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };
    let total = multi_enum_len(*target, people_config);
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => *selected = selected.saturating_sub(1),
        KeyCode::Down | KeyCode::Char('j') if *selected + 1 < total => *selected += 1,
        KeyCode::PageUp => *selected = selected.saturating_sub(step),
        KeyCode::PageDown if total > 0 => *selected = (*selected + step).min(total - 1),
        KeyCode::Char(' ') if total > 0 => {
            if let Some(pos) = chosen.iter().position(|x| x == selected) {
                chosen.remove(pos);
            } else {
                chosen.push(*selected);
                chosen.sort_unstable();
            }
        }
        KeyCode::Enter | KeyCode::Esc => {
            apply_multi_enum_target(&mut st.draft, *target, chosen, people_config);
            return ModalAction::Commit;
        }
        _ => {}
    }
    ModalAction::None
}

fn handle_item_editor_modal_key(
    st: &mut DetailState,
    key: KeyEvent,
    channels: &[String],
    clipboard: &mut String,
) -> ModalAction {
    let Some(EditModal::ItemEditor {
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
    }) = &mut st.edit_modal
    else {
        return ModalAction::None;
    };

    match key.code {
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
            return match validate_and_apply_item_editor(
                &mut st.draft,
                *kind,
                *index,
                *item_status,
                date,
                how.as_deref(),
                &text_val,
                *is_new,
            ) {
                Ok(()) => ModalAction::Commit,
                Err(msg) => {
                    *had_validation_error = true;
                    ModalAction::ValidationError(msg)
                }
            };
        }
        KeyCode::Esc => {
            let unchanged = *item_status == *initial_item_status
                && date == initial_date
                && *how == *initial_how
                && text_area.lines().join("\n") == *initial_text;
            return if unchanged {
                ModalAction::CancelAndRevert(Box::new(snapshot.clone()), None)
            } else {
                ModalAction::PromptCloseItem
            };
        }
        _ => match *field {
            ItemField::Status => handle_item_status_key(item_status, key.code),
            ItemField::How => handle_item_how_key(how, channels, key.code),
            ItemField::Text => textarea_input_with_clipboard(text_area, key, clipboard),
            ItemField::Date => {
                apply_text_edit_key_with_clipboard(date, date_cursor, key, clipboard, false)
            }
        },
    }
    ModalAction::None
}

fn handle_item_status_key(item_status: &mut ItemKind, code: KeyCode) {
    match code {
        KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') => {
            *item_status = match item_status {
                ItemKind::Todo => ItemKind::Event,
                ItemKind::Event => ItemKind::Todo,
            };
        }
        KeyCode::Char(c) => match c.to_ascii_lowercase() {
            't' => *item_status = ItemKind::Todo,
            'd' => *item_status = ItemKind::Event,
            _ => {}
        },
        _ => {}
    }
}

fn handle_item_how_key(how: &mut Option<String>, channels: &[String], code: KeyCode) {
    match code {
        KeyCode::Up | KeyCode::Left => *how = cycle_channel(how.as_deref(), channels, -1),
        KeyCode::Down | KeyCode::Right | KeyCode::Char(' ') => {
            *how = cycle_channel(how.as_deref(), channels, 1);
        }
        KeyCode::Backspace => *how = None,
        KeyCode::Char(c) => {
            let lower = c.to_ascii_lowercase();
            if let Some(ch) = channels.iter().find(|ch| {
                ch.chars()
                    .next()
                    .is_some_and(|fc| fc.to_ascii_lowercase() == lower)
            }) {
                *how = Some(ch.clone());
            }
        }
        _ => {}
    }
}

fn handle_confirm_close_modal_key(selected: &mut usize, key: KeyEvent) -> ModalAction {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') | KeyCode::Left => {
            *selected = selected.saturating_sub(1);
            ModalAction::None
        }
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Right => {
            if *selected < 2 {
                *selected += 1;
            }
            ModalAction::None
        }
        KeyCode::Char('s') | KeyCode::Char('S') => ModalAction::SaveConfirmedClose,
        KeyCode::Char('f') | KeyCode::Char('F') => ModalAction::DiscardConfirmedClose,
        KeyCode::Esc => ModalAction::KeepEditing,
        KeyCode::Enter => match *selected {
            0 => ModalAction::SaveConfirmedClose,
            1 => ModalAction::KeepEditing,
            _ => ModalAction::DiscardConfirmedClose,
        },
        _ => ModalAction::None,
    }
}

fn handle_confirm_existing_person_modal_key(modal: &mut EditModal, key: KeyEvent) -> ModalAction {
    let EditModal::ConfirmExistingPerson {
        selected,
        filename,
        existing_person_idx,
        ..
    } = modal
    else {
        return ModalAction::None;
    };
    match key.code {
        KeyCode::Up | KeyCode::Char('k') | KeyCode::Left => {
            *selected = selected.saturating_sub(1);
            ModalAction::None
        }
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Right => {
            if *selected < 2 {
                *selected += 1;
            }
            ModalAction::None
        }
        KeyCode::Char('v') | KeyCode::Char('V') => {
            ModalAction::ViewExistingPerson(*existing_person_idx, filename.clone())
        }
        KeyCode::Char('f') | KeyCode::Char('F') => ModalAction::DiscardNewPerson,
        KeyCode::Esc => ModalAction::CancelDelete,
        KeyCode::Enter => match *selected {
            0 => ModalAction::ViewExistingPerson(*existing_person_idx, filename.clone()),
            1 => ModalAction::CancelDelete,
            _ => ModalAction::DiscardNewPerson,
        },
        _ => ModalAction::None,
    }
}

fn commit_resumed_modal(item_modal: &mut EditModal, st: &mut DetailState) -> Result<(), String> {
    match item_modal {
        EditModal::ItemEditor {
            kind,
            index,
            item_status,
            date,
            how,
            text_area,
            had_validation_error,
            is_new,
            ..
        } => {
            let text_val = text_area.lines().join("\n");
            let res = validate_and_apply_item_editor(
                &mut st.draft,
                *kind,
                *index,
                *item_status,
                date,
                how.as_deref(),
                &text_val,
                *is_new,
            );
            if res.is_err() {
                *had_validation_error = true;
            }
            res
        }
        EditModal::MultiLineText {
            target, textarea, ..
        } => {
            let val = textarea.lines().join("\n");
            apply_text_target(
                &mut st.draft,
                &mut st.draft_filename,
                &mut st.filename_manually_edited,
                *target,
                &val,
            );
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn todo_date_status(date: &str, today: NaiveDate) -> (bool, bool) {
    let today_str = today.format("%Y.%m.%d").to_string();
    (date < today_str.as_str(), date > today_str.as_str())
}

pub(crate) fn todo_date_style_from_flags(is_overdue: bool, is_future: bool) -> Style {
    if is_future {
        Style::default().fg(Color::Blue)
    } else if is_overdue {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    }
}

pub(crate) fn draw_edit_modal(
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
            let options = filtered_single_enum_options(
                *target,
                *allow_none,
                filter,
                locations,
                people_config,
            );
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
        EditModal::CompanyPicker {
            filter,
            options,
            selected,
            ..
        } => {
            let rows = company_picker_rows(options, filter);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(3)])
                .split(popup);

            let filter_widget = Paragraph::new(format!("Filter / Free text: {filter}_")).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Select Company or Type Free Text (Ctrl+A: Add, Enter: Pick, Esc: Cancel) ")
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(filter_widget, chunks[0]);

            let list_items: Vec<ListItem> = rows
                .iter()
                .map(|(_, label)| ListItem::new(label.as_str()))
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
            if !rows.is_empty() {
                ls.select(Some((*selected).min(rows.len() - 1)));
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
            let how_str = how.as_deref().unwrap_or("<None>");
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
            let message = format!(
                "Delete this {kind_name} item?\n\nPress 'y' to confirm or 'n' / Esc to cancel."
            );
            draw_confirm_popup(frame, popup, " Confirm Delete ", &message);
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
        EditModal::ConfirmExistingPerson {
            selected,
            filename,
            existing_name,
            ..
        } => {
            const OPTIONS: &[(&str, &str)] = &[
                ("v", "View existing person"),
                ("Esc", "Keep editing new person"),
                ("f", "Forget about it"),
            ];
            let prompt = match existing_name {
                Some(name) => format!(
                    "File 'people/{filename}' already exists ({name}). What would you like to do?"
                ),
                None => {
                    format!("File 'people/{filename}' already exists. What would you like to do?")
                }
            };
            let mut lines = vec![Line::from(prompt), Line::from("")];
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
                        .title(" Person Already Exists ")
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: true });
            frame.render_widget(p, popup);
        }
    }
}

pub(crate) enum ConfirmDecision {
    Confirmed,
    Cancelled,
    Pending,
}

pub(crate) fn parse_yes_no_key(code: KeyCode) -> ConfirmDecision {
    match code {
        KeyCode::Char('y') | KeyCode::Char('Y') => ConfirmDecision::Confirmed,
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => ConfirmDecision::Cancelled,
        _ => ConfirmDecision::Pending,
    }
}

pub(crate) fn draw_confirm_popup(frame: &mut Frame, popup: Rect, title: &str, message: &str) {
    frame.render_widget(Clear, popup);
    let p = Paragraph::new(message)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(Color::Red)),
        )
        .wrap(Wrap { trim: true });
    frame.render_widget(p, popup);
}

pub(crate) fn parse_help_entries_md(
    md: &'static str,
    page_size: usize,
) -> (&'static str, Vec<(&'static str, String)>) {
    let title = md
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(|h1| h1.split(" (`").next().unwrap_or(h1).trim())
        .unwrap_or("Help");
    let page_str = page_size.to_string();
    let entries = md
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("- ")?;
            let (raw_key, raw_desc) = rest.split_once(": ")?;
            let key = raw_key.trim().trim_matches('`');
            let desc = raw_desc.trim().replace("{page_size}", &page_str);
            Some((key, desc))
        })
        .collect();
    (title, entries)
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
            for d in deu.chars() {
                if qi >= query_chars.len() {
                    break;
                }
                let q_cur = query_chars[qi];
                if !q_cur.is_ascii_alphabetic() || d.to_ascii_lowercase() != q_cur {
                    return None;
                }
                qi += 1;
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

pub(crate) fn paste_text_at_cursor(
    value: &mut String,
    cursor: &mut usize,
    text: &str,
    allow_newlines: bool,
) {
    let normalized: String = if allow_newlines {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.replace("\r\n", " ").replace(['\r', '\n'], " ")
    };
    if normalized.is_empty() {
        return;
    }
    let byte_idx = value
        .char_indices()
        .nth(*cursor)
        .map(|(i, _)| i)
        .unwrap_or(value.len());
    value.insert_str(byte_idx, &normalized);
    *cursor += normalized.chars().count();
}

pub(crate) fn apply_text_edit_key_with_clipboard(
    value: &mut String,
    cursor: &mut usize,
    key: KeyEvent,
    clipboard: &mut String,
    allow_newlines: bool,
) {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('c') | KeyCode::Char('C') => {
                *clipboard = value.clone();
            }
            KeyCode::Char('x') | KeyCode::Char('X') => {
                *clipboard = value.clone();
                value.clear();
                *cursor = 0;
            }
            KeyCode::Char('v') | KeyCode::Char('V') | KeyCode::Char('y') | KeyCode::Char('Y') => {
                paste_text_at_cursor(value, cursor, clipboard, allow_newlines);
            }
            _ => {}
        }
        return;
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        return;
    }
    apply_text_edit_key(value, cursor, key.code);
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

pub(crate) fn insert_cursor_marker(s: &str, char_idx: usize) -> String {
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

fn company_picker_rows(
    options: &[(String, String)],
    filter: &str,
) -> Vec<(Option<String>, String)> {
    let mut rows = Vec::new();
    let trimmed = filter.trim();
    if trimmed.is_empty() {
        rows.push((None, "<None / Clear>".to_string()));
    }
    for (fname, name) in options {
        if trimmed.is_empty() || search_matches(name, trimmed) || search_matches(fname, trimmed) {
            rows.push((Some(fname.clone()), format!("{name} ({fname})")));
        }
    }
    if !trimmed.is_empty() {
        rows.push((
            Some(trimmed.to_string()),
            format!("Use free text: \"{trimmed}\""),
        ));
    }
    rows
}

pub(crate) fn set_modal_validation_error(modal: &mut EditModal) {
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
        | EditModal::ConfirmExistingPerson { .. }
        | EditModal::CompanyPicker { .. }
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
        TextTarget::Facebook => person.facebook = opt_string(value),
        TextTarget::Comment => person.comment = opt_string(value),
    }
}

fn filtered_single_enum_options(
    target: SingleEnumTarget,
    allow_none: bool,
    filter: &str,
    locations: &LocationsConfig,
    people_config: &PeopleConfig,
) -> Vec<(Option<usize>, String)> {
    let mut out = Vec::new();
    if allow_none && (filter.is_empty() || search_matches("<none>", filter)) {
        out.push((None, "<None>".to_string()));
    }
    let items: Vec<&str> = match target {
        SingleEnumTarget::Status => people_config.statuses.iter().map(String::as_str).collect(),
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
    people_config: &PeopleConfig,
) {
    match target {
        SingleEnumTarget::Status => {
            if let Some(s) = selected_idx.and_then(|i| people_config.statuses.get(i).cloned()) {
                person.status = s;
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
        MultiEnumTarget::Relationships => people_config.relationships.len(),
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
        MultiEnumTarget::Relationships => people_config
            .relationships
            .iter()
            .map(String::as_str)
            .collect(),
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
            let rels: Vec<String> = chosen
                .iter()
                .filter_map(|&i| people_config.relationships.get(i).cloned())
                .collect();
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
    how: Option<&str>,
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
    apply_item_editor(
        person,
        kind,
        index,
        target_kind,
        date,
        channel.to_string(),
        text,
    );
    Ok(())
}

fn apply_item_editor(
    person: &mut Person,
    kind: ItemKind,
    index: usize,
    target_kind: ItemKind,
    date: &str,
    how: String,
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

pub(crate) fn textarea_input_with_clipboard(
    ta: &mut TextArea<'static>,
    key: KeyEvent,
    clipboard: &mut String,
) {
    if !clipboard.is_empty() && ta.yank_text() != *clipboard {
        ta.set_yank_text(clipboard.clone());
    }
    if key.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(key.code, KeyCode::Char('v') | KeyCode::Char('V'))
    {
        if !clipboard.is_empty() {
            ta.insert_str(clipboard.as_str());
        }
        return;
    }
    ta.input(key);
    let yanked = ta.yank_text();
    if yanked != *clipboard {
        *clipboard = yanked;
    }
}

pub(crate) fn sort_person_items_if_valid(person: &mut Person) {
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

pub(crate) fn cycle_channel(
    current: Option<&str>,
    channels: &[String],
    delta: isize,
) -> Option<String> {
    let total = (channels.len() + 1) as isize;
    let cur_idx: isize = match current {
        None => 0,
        Some(c) => channels
            .iter()
            .position(|x| x == c)
            .map(|i| (i + 1) as isize)
            .unwrap_or(0),
    };
    let next_idx = (cur_idx + delta).rem_euclid(total) as usize;
    if next_idx == 0 {
        None
    } else {
        channels.get(next_idx - 1).cloned()
    }
}

/// Loads organized events and event task configuration and constructs the TUI [`App`].
#[allow(clippy::too_many_arguments)]
pub fn build_app(
    cm_path: &str,
    people: Vec<Person>,
    companies: Vec<Company>,
    google_contacts: Vec<GoogleContact>,
    todo_days: Option<u8>,
    tui_config: TuiConfig,
    locations: LocationsConfig,
    people_config: PeopleConfig,
) -> anyhow::Result<App> {
    let events = crate::events::read_organized_events(cm_path)?;
    let event_tasks = crate::events::read_event_tasks_config(cm_path)?;
    let items = crate::read_items(cm_path)?;
    Ok(App::new(
        cm_path,
        people,
        companies,
        todo_days,
        tui_config,
        locations,
        people_config,
    )
    .with_events(events, event_tasks)
    .with_items(items)
    .with_google_contacts(google_contacts))
}

#[allow(clippy::too_many_arguments)]
pub fn run_tui_with<B, Setup, Teardown, Poll>(
    cm_path: &str,
    people: Vec<Person>,
    companies: Vec<Company>,
    google_contacts: Vec<GoogleContact>,
    todo_days: Option<u8>,
    tui_config: TuiConfig,
    locations: LocationsConfig,
    people_config: PeopleConfig,
    setup_terminal: Setup,
    teardown_terminal: Teardown,
    next_event: Poll,
) -> anyhow::Result<()>
where
    B: ratatui::backend::Backend,
    Setup: FnOnce() -> anyhow::Result<Terminal<B>>,
    Teardown: FnOnce(&mut Terminal<B>) -> anyhow::Result<()>,
    Poll: FnMut(Duration) -> anyhow::Result<Option<CEvent>>,
{
    let mut app = build_app(
        cm_path,
        people,
        companies,
        google_contacts,
        todo_days,
        tui_config,
        locations,
        people_config,
    )?;

    let mut terminal = setup_terminal()?;
    let result = run_event_loop(&mut terminal, &mut app, next_event);
    let teardown_result = teardown_terminal(&mut terminal);
    result.and(teardown_result)
}

#[allow(clippy::too_many_arguments)]
pub fn run_tui(
    cm_path: &str,
    people: Vec<Person>,
    companies: Vec<Company>,
    google_contacts: Vec<GoogleContact>,
    todo_days: Option<u8>,
    tui_config: TuiConfig,
    locations: LocationsConfig,
    people_config: PeopleConfig,
) -> anyhow::Result<()> {
    run_tui_with(
        cm_path,
        people,
        companies,
        google_contacts,
        todo_days,
        tui_config,
        locations,
        people_config,
        || {
            enable_raw_mode()?;
            let mut stdout = io::stdout();
            execute!(stdout, EnterAlternateScreen, EnableBracketedPaste)?;
            let backend = CrosstermBackend::new(stdout);
            Ok(Terminal::new(backend)?)
        },
        |terminal| {
            disable_raw_mode()?;
            execute!(
                terminal.backend_mut(),
                LeaveAlternateScreen,
                DisableBracketedPaste
            )?;
            terminal.show_cursor()?;
            Ok(())
        },
        |timeout| {
            if event::poll(timeout)? {
                Ok(Some(event::read()?))
            } else {
                Ok(None)
            }
        },
    )
}

/// Runs the TUI draw/input loop against any ratatui `Backend` using an injected event poller.
pub fn run_event_loop<B, F>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mut next_event: F,
) -> anyhow::Result<()>
where
    B: ratatui::backend::Backend,
    F: FnMut(Duration) -> anyhow::Result<Option<CEvent>>,
{
    while !app.should_quit {
        terminal.draw(|frame| app.draw(frame))?;
        if let Some(ev) = next_event(Duration::from_millis(200))? {
            match ev {
                CEvent::Key(key) => app.handle_key_event(key),
                CEvent::Paste(text) => app.handle_paste_event(&text),
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::ModifierKeyCode;

    #[test]
    fn test_format_key_code_variants() {
        let cases = [
            (KeyCode::Char('a'), Some("'a'".to_string())),
            (KeyCode::Backspace, Some("Backspace".to_string())),
            (KeyCode::Enter, Some("Enter".to_string())),
            (KeyCode::Left, Some("Left".to_string())),
            (KeyCode::Right, Some("Right".to_string())),
            (KeyCode::Up, Some("Up".to_string())),
            (KeyCode::Down, Some("Down".to_string())),
            (KeyCode::Home, Some("Home".to_string())),
            (KeyCode::End, Some("End".to_string())),
            (KeyCode::PageUp, Some("PageUp".to_string())),
            (KeyCode::PageDown, Some("PageDown".to_string())),
            (KeyCode::Tab, Some("Tab".to_string())),
            (KeyCode::BackTab, Some("Shift+Tab".to_string())),
            (KeyCode::Delete, Some("Delete".to_string())),
            (KeyCode::Insert, Some("Insert".to_string())),
            (KeyCode::F(5), Some("F5".to_string())),
            (KeyCode::Esc, Some("Esc".to_string())),
            (KeyCode::Null, None),
            (KeyCode::Modifier(ModifierKeyCode::LeftShift), None),
            (KeyCode::CapsLock, Some("CapsLock".to_string())),
        ];
        for (code, expected) in cases {
            assert_eq!(format_key_code(code), expected, "code: {code:?}");
        }
    }

    #[test]
    fn test_tui_private_helpers() {
        let mut value = "hi".to_string();
        let mut cursor = 2;
        apply_text_edit_key(&mut value, &mut cursor, KeyCode::F(1));
        assert_eq!(value, "hi");
        assert_eq!(cursor, 2);

        assert_eq!(opt_string("   "), None);
        assert_eq!(opt_string("  ok "), Some("ok".to_string()));

        let mut modal = EditModal::ConfirmDelete {
            kind: ItemKind::Todo,
            index: 0,
        };
        set_modal_validation_error(&mut modal);

        let mut person = Person {
            filename: "a.yaml".to_string(),
            name: "Alice".to_string(),
            title: None,
            country: Some("USA".to_string()),
            state: None,
            city: None,
            languages: vec![],
            technologies: vec![],
            company: None,
            relationships: None,
            status: "Active".to_string(),
            birthday: None,
            home: None,
            linkedin: None,
            facebook: None,
            github: None,
            gitlab: None,
            crates: None,
            comment: None,
            events: vec![],
            todo: vec![],
        };
        let mut fname = "a.yaml".to_string();
        let mut manually_edited = false;
        apply_text_target(
            &mut person,
            &mut fname,
            &mut manually_edited,
            TextTarget::Company,
            "  Acme  ",
        );
        assert_eq!(person.company.as_deref(), Some("Acme"));

        apply_item_editor(
            &mut person,
            ItemKind::Todo,
            99,
            ItemKind::Event,
            "2026-03-10",
            "Email".to_string(),
            "hello",
        );
        assert!(person.events.is_empty());

        let picker = EditModal::company_picker(None, &[], person.clone());
        assert!(matches!(picker, EditModal::CompanyPicker { .. }));

        assert_eq!(selected_indices(&[10, 20, 30], |&v| v == 20), vec![1]);

        let mut ts = TableState::default();
        table_select_next(&mut ts, 3);
        assert_eq!(ts.selected(), Some(0));

        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![person.clone()],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
        );
        app.view_jump_modal = Some(0);
        assert!(app.is_input_active());
        app.view_jump_modal = None;

        app.handle_delete_person_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.delete_person_modal = Some(DeletePersonState {
            person_idx: 99,
            person_name: "Ghost".to_string(),
        });
        app.handle_delete_person_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));

        let mut st = crate::tui_person::DetailState::for_new(&app.cm_path);
        assert!(App::take_confirm_close_resume(&mut st).is_none());
        st.edit_modal = Some(EditModal::ConfirmDelete {
            kind: ItemKind::Todo,
            index: 0,
        });
        app.screen = Screen::NewPerson(Box::new(st));
        assert!(matches!(
            app.dispatch_modal_key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE), 10),
            ModalAction::None
        ));
        if let Screen::NewPerson(ref mut st) = app.screen {
            st.edit_modal = None;
            assert!(App::take_confirm_close_resume(st).is_none());
        }
        assert!(matches!(
            app.dispatch_modal_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 10),
            ModalAction::None
        ));
        app.cycle_list(true);

        app.screen = Screen::TodoList;
        assert!(matches!(
            app.dispatch_modal_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 10),
            ModalAction::None
        ));
    }

    #[test]
    fn test_tui_private_helpers_round_two() {
        let person = Person {
            filename: "/tmp/nonexistent-cm/people/alice.yaml".to_string(),
            name: "Alice".to_string(),
            title: None,
            city: None,
            state: None,
            country: Some("USA".to_string()),
            company: None,
            home: None,
            linkedin: None,
            facebook: None,
            github: None,
            gitlab: None,
            crates: None,
            birthday: None,
            technologies: vec![],
            relationships: None,
            status: "Active".to_string(),
            languages: vec!["English".to_string()],
            todo: vec![Todo {
                date: "2026.03.10".to_string(),
                how: "Email".to_string(),
                text: "Ping".to_string(),
            }],
            events: vec![],
            comment: None,
        };
        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![person.clone()],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig {
                languages: vec!["English".to_string()],
                technologies: vec![],
                relationships: vec![],
                channels: vec!["Email".to_string()],
                statuses: vec!["Active".to_string()],
            },
        );

        // is_textarea_active on NewCompany
        app.screen = Screen::NewCompany(Box::new(crate::tui_company::CompanyDetailState::for_new(
            &app.cm_path,
        )));
        assert!(!app.is_textarea_active());

        // Wrong-screen guards for save_confirmed_close, discard_confirmed_close, view_existing_person
        app.screen = Screen::TodoList;
        app.save_confirmed_close();
        app.discard_confirmed_close();
        app.view_existing_person(Some(0), "alice.yaml".to_string());

        // Missing modal guards for view_jump and postpone
        app.handle_view_jump_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        app.handle_postpone_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        // apply_postpone edge guards: out of bounds person, out of bounds todo, write error
        app.apply_postpone(Some(99), 0, None, 1);
        app.apply_postpone(Some(0), 99, None, 1);
        app.apply_postpone(Some(0), 0, None, 1);
        app.apply_postpone(None, 0, Some(99), 1);
        app.items.push(crate::Item {
            filename: "/nonexistent/items/bad.yaml".to_string(),
            date: "2026.11.18".to_string(),
            how: "InvalidChannel".to_string(),
            text: "Test item".to_string(),
            status: crate::ItemStatus::Todo,
            repeat: crate::Recurrence::None,
        });
        app.apply_postpone(None, 0, Some(0), 1);
        assert!(app
            .error_message
            .as_deref()
            .is_some_and(|m| m.starts_with("Failed to postpone TODO:")));
        app.error_message = None;

        // handle_delete_todo_key edge branches
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: None,
            todo_idx: 0,
            item_idx: Some(99),
            text: "missing".to_string(),
        });
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: None,
            todo_idx: 0,
            item_idx: Some(0),
            text: "bad file".to_string(),
        });
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        assert!(app.error_message.is_some());
        app.error_message = None;

        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: Some(99),
            todo_idx: 0,
            item_idx: None,
            text: "missing person".to_string(),
        });
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: Some(0),
            todo_idx: 99,
            item_idx: None,
            text: "missing todo".to_string(),
        });
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: Some(0),
            todo_idx: 0,
            item_idx: None,
            text: "save err".to_string(),
        });
        app.handle_delete_todo_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        assert!(app.error_message.is_some());
        app.error_message = None;

        // is_textarea_active / is_text_edit_active / handle_paste_event when delete_todo_modal is open
        app.delete_todo_modal = Some(DeleteTodoState {
            person_idx: Some(0),
            todo_idx: 0,
            item_idx: None,
            text: "open".to_string(),
        });
        assert!(!app.is_textarea_active());
        assert!(!app.is_text_edit_active());
        app.handle_paste_event("ignored");
        app.delete_todo_modal = None;

        // save_confirmed_close with invalid resumed ItemEditor & discard_confirmed_close with SingleEnum
        let mut st = crate::tui_person::DetailState::for_new(&app.cm_path);
        st.edit_modal = Some(EditModal::ConfirmClose {
            title: "t",
            prompt: "m",
            selected: 0,
            resume_modal: Some(Box::new(EditModal::item_editor(
                ItemKind::Todo,
                0,
                ItemKind::Todo,
                "bad-date".to_string(),
                None,
                "hi".to_string(),
                person.clone(),
                true,
            ))),
        });
        app.screen = Screen::NewPerson(Box::new(st));
        app.save_confirmed_close();
        assert!(app.error_message.is_some());

        if let Screen::NewPerson(ref mut st) = app.screen {
            st.edit_modal = Some(EditModal::ConfirmClose {
                title: "t",
                prompt: "m",
                selected: 0,
                resume_modal: Some(Box::new(EditModal::SingleEnum {
                    label: "Status",
                    target: SingleEnumTarget::Status,
                    filter: String::new(),
                    selected: 0,
                    allow_none: false,
                    snapshot: person.clone(),
                    had_validation_error: false,
                })),
            });
        }
        app.discard_confirmed_close();
    }

    #[test]
    fn test_tui_private_modal_and_search_helpers() {
        let person = Person {
            filename: "/tmp/nonexistent-cm/people/alice.yaml".to_string(),
            name: "Alice".to_string(),
            title: None,
            city: None,
            state: None,
            country: Some("USA".to_string()),
            company: None,
            home: None,
            linkedin: None,
            facebook: None,
            github: None,
            gitlab: None,
            crates: None,
            birthday: None,
            technologies: vec![],
            relationships: None,
            status: "Active".to_string(),
            languages: vec!["English".to_string()],
            todo: vec![],
            events: vec![],
            comment: None,
        };
        let app = App::new(
            "/tmp/nonexistent-cm",
            vec![person.clone()],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig {
                languages: vec!["English".to_string()],
                technologies: vec![],
                relationships: vec![],
                channels: vec!["Email".to_string()],
                statuses: vec!["Active".to_string()],
            },
        );

        // Modal key helper guards (wrong modal variant + unhandled keys)
        let mut st = crate::tui_person::DetailState::for_new(&app.cm_path);
        let noop = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE);
        assert!(matches!(
            handle_single_enum_modal_key(&mut st, noop, 5, &app.locations, &app.people_config),
            ModalAction::None
        ));
        assert!(matches!(
            handle_company_picker_modal_key(&mut st, noop, 5),
            ModalAction::None
        ));
        assert!(matches!(
            handle_multi_enum_modal_key(&mut st, noop, 5, &app.people_config),
            ModalAction::None
        ));
        let mut confirm_other = EditModal::ConfirmDelete {
            kind: ItemKind::Todo,
            index: 0,
        };
        assert!(matches!(
            handle_confirm_existing_person_modal_key(&mut confirm_other, noop),
            ModalAction::None
        ));

        st.edit_modal = Some(EditModal::SingleEnum {
            label: "Status",
            target: SingleEnumTarget::Status,
            filter: String::new(),
            selected: 0,
            allow_none: false,
            snapshot: person.clone(),
            had_validation_error: false,
        });
        assert!(matches!(
            handle_single_enum_modal_key(&mut st, noop, 5, &app.locations, &app.people_config),
            ModalAction::None
        ));

        st.edit_modal = Some(EditModal::company_picker(None, &[], person.clone()));
        assert!(matches!(
            handle_company_picker_modal_key(&mut st, noop, 5),
            ModalAction::None
        ));

        st.edit_modal = Some(EditModal::MultiEnum {
            label: "Languages",
            target: MultiEnumTarget::Languages,
            selected: 0,
            chosen: vec![],
            snapshot: person.clone(),
            had_validation_error: false,
        });
        assert!(matches!(
            handle_multi_enum_modal_key(&mut st, noop, 5, &app.people_config),
            ModalAction::None
        ));

        let mut confirm_existing = EditModal::ConfirmExistingPerson {
            selected: 0,
            filename: "alice.yaml".to_string(),
            existing_person_idx: None,
            existing_name: None,
        };
        assert!(matches!(
            handle_confirm_existing_person_modal_key(&mut confirm_existing, noop),
            ModalAction::None
        ));

        let mut status = ItemKind::Event;
        handle_item_status_key(&mut status, KeyCode::Char(' '));
        assert!(matches!(status, ItemKind::Todo));
        handle_item_status_key(&mut status, KeyCode::Char('d'));
        assert!(matches!(status, ItemKind::Event));
        handle_item_status_key(&mut status, KeyCode::Char('z'));

        let mut resumed = EditModal::SingleEnum {
            label: "Status",
            target: SingleEnumTarget::Status,
            filter: String::new(),
            selected: 0,
            allow_none: false,
            snapshot: person,
            had_validation_error: false,
        };
        assert!(commit_resumed_modal(&mut resumed, &mut st).is_ok());

        // Search match helpers
        assert!(find_search_match_ranges("Alice", "").is_empty());
        assert!(find_search_match_ranges("\u{200b}", "a").is_empty());
        assert!(find_search_match_ranges("\u{e000}", "a").is_empty());
        assert_eq!(find_search_match_ranges("Æther", "a"), vec![(0, 2)]);
    }

    #[test]
    fn test_tui_private_helpers_round_three() {
        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig {
                languages: vec![],
                technologies: vec![],
                relationships: vec![],
                channels: vec!["Email".to_string()],
                statuses: vec!["Active".to_string()],
            },
        );
        let mut st = crate::tui_person::DetailState::for_new(&app.cm_path);
        let noop = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE);

        // Modal key helper guards for Text, MultiLineText, ItemEditor (when modal is None)
        st.edit_modal = None;
        let mut clip = String::new();
        assert!(matches!(
            handle_text_modal_key(&mut st, noop, &mut clip),
            ModalAction::None
        ));
        assert!(matches!(
            handle_multiline_modal_key(&mut st, noop, &mut clip),
            ModalAction::None
        ));
        assert!(matches!(
            handle_item_editor_modal_key(&mut st, noop, &app.people_config.channels, &mut clip),
            ModalAction::None
        ));

        // DiscardNewPerson when screen is not NewPerson
        app.screen = Screen::TodoList;
        app.apply_modal_action(ModalAction::DiscardNewPerson);

        // Render ConfirmExistingPerson when existing_name is None
        st.edit_modal = Some(EditModal::ConfirmExistingPerson {
            selected: 0,
            filename: "ghost.yaml".to_string(),
            existing_person_idx: None,
            existing_name: None,
        });
        app.screen = Screen::NewPerson(Box::new(st));
        let backend = ratatui::backend::TestBackend::new(80, 24);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                if let Screen::NewPerson(ref st) = app.screen {
                    crate::tui_person::draw_detail_view(&app, frame, st, true);
                }
            })
            .unwrap();
    }

    #[test]
    fn test_run_tui_with_lifecycle() {
        let mut setup_called = false;
        let mut teardown_called = false;
        let res = run_tui_with(
            "tests/data/valid",
            vec![],
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
            || {
                setup_called = true;
                let backend = ratatui::backend::TestBackend::new(80, 24);
                Ok(Terminal::new(backend)?)
            },
            |_terminal| {
                teardown_called = true;
                Ok(())
            },
            |_timeout| {
                Ok(Some(CEvent::Key(KeyEvent::new(
                    KeyCode::Char('q'),
                    KeyModifiers::NONE,
                ))))
            },
        );
        assert!(res.is_ok());
        assert!(setup_called);
        assert!(teardown_called);

        let err = run_tui_with(
            "tests/data/valid",
            vec![],
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
            || -> anyhow::Result<Terminal<ratatui::backend::TestBackend>> {
                Err(anyhow::anyhow!("setup failed"))
            },
            |_terminal| Ok(()),
            |_timeout| Ok(None),
        );
        assert!(err.is_err());

        // run_tui with invalid events.toml fails in build_app before touching terminal raw mode
        let dir = std::env::temp_dir().join(format!(
            "crm_run_tui_err_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("events.toml"), "tasks = [invalid").unwrap();
        let tui_err = run_tui(
            dir.to_str().unwrap(),
            vec![],
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
        );
        assert!(tui_err.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_paste_event_and_text_edit_active_edge_guards() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
        let mut app = App::with_config(
            "/tmp/nonexistent".to_string(),
            vec![],
            None,
            today,
            TuiConfig::default(),
        );

        // TodoList: not active, paste is ignored
        assert!(!app.is_text_edit_active());
        assert!(!crate::tui_company::is_text_edit_active(&app.screen));
        assert!(!crate::tui_events::is_text_edit_active(&app.screen));
        app.handle_paste_event("ignored");

        // Overlay guards (show_help / error_message)
        app.show_help = true;
        assert!(!app.is_text_edit_active());
        app.handle_paste_event("ignored");
        app.show_help = false;

        // Non-text modal on NewPerson (SingleEnum)
        let mut st = crate::tui_person::DetailState::for_new(&app.cm_path);
        st.edit_modal = Some(EditModal::SingleEnum {
            label: "Country",
            target: SingleEnumTarget::Country,
            filter: String::new(),
            selected: 0,
            allow_none: false,
            snapshot: st.draft.clone(),
            had_validation_error: false,
        });
        app.screen = Screen::NewPerson(Box::new(st));
        assert!(!app.is_text_edit_active());
        app.handle_paste_event("ignored");

        // MultiLineText & ItemEditor Text/Date paste
        if let Screen::NewPerson(ref mut st) = app.screen {
            st.edit_modal = Some(EditModal::MultiLineText {
                target: TextTarget::Comment,
                textarea: Box::new(TextArea::default()),
                initial_text: String::new(),
                snapshot: st.draft.clone(),
                filename_snapshot: String::new(),
            });
        }
        assert!(app.is_text_edit_active());
        app.handle_paste_event("multi");
        if let Screen::NewPerson(ref mut st) = app.screen {
            st.edit_modal = Some(EditModal::ItemEditor {
                kind: ItemKind::Todo,
                index: 0,
                is_new: true,
                field: ItemField::Date,
                item_status: ItemKind::Todo,
                date: String::new(),
                date_cursor: 0,
                how: None,
                text_area: Box::new(TextArea::default()),
                initial_item_status: ItemKind::Todo,
                initial_date: String::new(),
                initial_how: None,
                initial_text: String::new(),
                snapshot: st.draft.clone(),
                had_validation_error: false,
            });
        }
        app.handle_paste_event("2026.12.13");
        if let Screen::NewPerson(ref mut st) = app.screen {
            if let Some(EditModal::ItemEditor { ref mut field, .. }) = st.edit_modal {
                *field = ItemField::Text;
            }
        }
        app.handle_paste_event("task body");

        // Company paste across variants and guards
        crate::tui_company::handle_company_paste(&mut app.screen, "wrong screen");
        let mut cst =
            crate::tui_company::CompanyDetailState::for_new(std::path::Path::new(&app.cm_path));
        cst.modal = Some(crate::tui_company::CompanyModal::Text {
            label: "Name",
            target: crate::tui_company::CompanyTextTarget::Name,
            value: String::new(),
            cursor: 0,
        });
        app.screen = Screen::NewCompany(Box::new(cst));
        assert!(app.is_text_edit_active());
        app.handle_paste_event("Acme");
        if let Screen::NewCompany(ref mut cst) = app.screen {
            let mut ta = TextArea::default();
            ta.insert_str("");
            cst.modal = Some(crate::tui_company::CompanyModal::MultiLineText {
                label: "Comments",
                textarea: Box::new(ta),
            });
        }
        app.handle_paste_event("note");
        if let Screen::NewCompany(ref mut cst) = app.screen {
            cst.modal = Some(crate::tui_company::CompanyModal::MeetupEditor {
                index: 0,
                field: crate::tui_company::MeetupField::Date,
                date: String::new(),
                date_cursor: 0,
                group: String::new(),
                group_cursor: 0,
                comments: Box::new(TextArea::default()),
                is_new: true,
            });
        }
        app.handle_paste_event("2026.12.13");
        if let Screen::NewCompany(ref mut cst) = app.screen {
            if let Some(crate::tui_company::CompanyModal::MeetupEditor { ref mut field, .. }) =
                cst.modal
            {
                *field = crate::tui_company::MeetupField::Group;
            }
        }
        app.handle_paste_event("Rust");
        if let Screen::NewCompany(ref mut cst) = app.screen {
            if let Some(crate::tui_company::CompanyModal::MeetupEditor { ref mut field, .. }) =
                cst.modal
            {
                *field = crate::tui_company::MeetupField::Comments;
            }
        }
        app.handle_paste_event("Talk");
        if let Screen::NewCompany(ref mut cst) = app.screen {
            cst.modal = None;
        }
        app.handle_paste_event("ignored");

        // Event paste across variants and guards
        crate::tui_events::handle_event_paste(&mut app.screen, "wrong screen");
        let mut est = crate::tui_events::EventDetailState::for_new(&app.cm_path);
        est.edit_modal = Some(crate::tui_events::EventEditModal::Text {
            label: "Title",
            target: crate::tui_events::EventTextTarget::Title,
            buffer: String::new(),
            cursor: 0,
            multiline: false,
            snapshot: est.draft.clone(),
            filename_snapshot: String::new(),
        });
        app.screen = Screen::NewEvent(Box::new(est));
        assert!(app.is_text_edit_active());
        app.handle_paste_event("Conf");
        if let Screen::NewEvent(ref mut est) = app.screen {
            est.edit_modal = None;
        }
        app.handle_paste_event("ignored");

        // Config paste across variants and guards
        crate::tui_config::handle_config_paste(&mut app.screen, "wrong screen");
        let mut cfg =
            crate::tui_config::ConfigState::new(crate::Config::default(), ListScreen::Todo);
        cfg.modal = Some(crate::tui_config::ConfigModal::PageSizeInput {
            value: String::new(),
            cursor: 0,
        });
        app.screen = Screen::Config(Box::new(cfg));
        assert!(app.is_text_edit_active());
        app.handle_paste_event("25");
        if let Screen::Config(ref mut cfg) = app.screen {
            cfg.modal = None;
        }
        app.handle_paste_event("ignored");
    }
}
