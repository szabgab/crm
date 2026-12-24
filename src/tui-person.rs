use std::path::Path;

use chrono::NaiveDate;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::tui::{
    draw_edit_modal, optional_list_index, selected_indices, set_modal_validation_error,
    sort_person_items_if_valid, todo_date_status, todo_date_style_from_flags, App, EditModal,
    ItemKind, MultiEnumTarget, PostponeState, Screen, SingleEnumTarget, TextTarget,
};
use crate::{
    find_company, save_person, validate_person, validate_person_filename, Company, Event,
    LocationsConfig, PeopleConfig, Person, Todo,
};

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
    Facebook,
    Technologies,
    Relationships,
    Languages,
    Comment,
    Todo(usize),
    Event(usize),
}

#[derive(Debug, Clone)]
pub enum PersonReturnTarget {
    TodoList,
    PeopleList,
    NewPerson(Box<DetailState>),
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
    pub return_to: PersonReturnTarget,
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
            return_to: PersonReturnTarget::TodoList,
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
            facebook: None,
            technologies: vec![],
            relationships: None,
            status: "Active".to_string(),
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
            return_to: PersonReturnTarget::TodoList,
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
            DetailItem::Facebook,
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
        self.focus_idx = self.focus_idx.min(len - 1);
        self.list_state.select(Some(self.focus_idx));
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

pub fn help_entries(
    screen: &Screen,
    page_size: usize,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    let page_desc = format!("Jump {page_size} items up/down");
    match screen {
        Screen::PersonDetail(_) => Some((
            "Person Detail & Edit View",
            vec![
                (
                    "Up / k, Down / j",
                    "Move focus between fields and items".to_string(),
                ),
                ("PageUp / PageDown", page_desc),
                ("Home / End", "Jump to first / last item".to_string()),
                (
                    "Tab / Shift+Tab",
                    "Jump between Metadata, TODOs, and Events sections".to_string(),
                ),
                (
                    "Enter / e",
                    "Edit focused field, TODO, or Event (auto-saves on exit)".to_string(),
                ),
                ("Ctrl+A", "Add a new TODO or Event item".to_string()),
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
        )),
        Screen::NewPerson(_) => Some((
            "New Person Form",
            vec![
                ("Up / k, Down / j", "Move focus between fields".to_string()),
                ("PageUp / PageDown", page_desc),
                ("Home / End", "Jump to first / last item".to_string()),
                ("Tab / Shift+Tab", "Jump between sections".to_string()),
                ("Enter / e", "Edit focused field".to_string()),
                ("Ctrl+A", "Add a TODO or Event item".to_string()),
                ("d", "Delete focused TODO or Event".to_string()),
                (
                    "Ctrl+S",
                    "Validate and save the new person YAML file".to_string(),
                ),
                ("Esc", "Cancel and return to listing".to_string()),
                ("h", "Show / close this help window".to_string()),
            ],
        )),
        _ => None,
    }
}

pub fn handle_detail_key(app: &mut App, key: KeyEvent) {
    let (is_modal_open, focused) = match &app.screen {
        Screen::PersonDetail(st) | Screen::NewPerson(st) => {
            (st.edit_modal.is_some(), st.focused_item())
        }
        _ => return,
    };
    if is_modal_open {
        app.handle_modal_key(key);
        return;
    }

    // Ctrl+S explicitly saves NewPerson (or existing Person)
    if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
        save_current_screen(app);
        return;
    }

    let step = app.tui_config.effective_page_size();
    match key.code {
        KeyCode::Esc | KeyCode::Char('<') => {
            if let Screen::NewPerson(st) = &mut app.screen {
                st.edit_modal = Some(EditModal::confirm_close(
                    " Unsaved New Person ",
                    "New person has not been saved yet. What would you like to do?",
                    None,
                ));
            } else if let Screen::PersonDetail(st) = &mut app.screen {
                let has_changes = st
                    .person_idx
                    .and_then(|idx| app.people.get(idx))
                    .is_some_and(|orig| *orig != st.draft);
                if has_changes {
                    st.edit_modal = Some(EditModal::confirm_close(
                        " Unsaved Person ",
                        "Person changes have not been saved yet. What would you like to do?",
                        None,
                    ));
                } else {
                    let return_to = st.return_to.clone();
                    leave_person_detail(app, return_to);
                }
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                let len = st.items().len();
                if st.focus_idx + 1 < len {
                    st.focus_idx += 1;
                }
                st.clamp_focus();
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::PageDown => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_add(step);
                st.clamp_focus();
            }
        }
        KeyCode::PageUp => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_sub(step);
                st.clamp_focus();
            }
        }
        KeyCode::Home => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                st.focus_idx = 0;
                st.clamp_focus();
            }
        }
        KeyCode::End => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                st.focus_idx = st.items().len().saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                let [meta_start, items_start] = st.section_start_indices();
                st.focus_idx = if st.focus_idx < items_start {
                    items_start
                } else {
                    meta_start
                };
                st.clamp_focus();
            }
        }
        KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let kind = match focused {
                Some(DetailItem::Event(_)) => ItemKind::Event,
                _ => ItemKind::Todo,
            };
            add_and_edit_item(app, kind);
        }
        KeyCode::Char('d') => {
            let target = match focused {
                Some(DetailItem::Todo(idx)) => Some((ItemKind::Todo, idx)),
                Some(DetailItem::Event(idx)) => Some((ItemKind::Event, idx)),
                _ => None,
            };
            if let Some((kind, index)) = target {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
                    st.edit_modal = Some(EditModal::ConfirmDelete { kind, index });
                }
            }
        }
        KeyCode::Char('x') => {
            if let Some(DetailItem::Todo(idx)) = focused {
                complete_todo_item(app, idx);
            }
        }
        KeyCode::Char('p') => {
            if let Some(DetailItem::Todo(todo_idx)) = focused {
                let person_idx = match &app.screen {
                    Screen::PersonDetail(st) => st.person_idx,
                    _ => None,
                };
                app.postpone_modal = Some(PostponeState {
                    person_idx,
                    todo_idx,
                    item_idx: None,
                    selected: 0,
                    custom_days: String::new(),
                });
            }
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Some(item) = focused {
                open_edit_modal(app, item);
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

fn add_and_edit_item(app: &mut App, kind: ItemKind) {
    let today_str = app.today.format("%Y.%m.%d").to_string();
    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
        let snapshot = st.draft.clone();
        match kind {
            ItemKind::Todo => {
                let index = st.draft.todo.len();
                st.draft.todo.push(Todo {
                    date: today_str.clone(),
                    how: String::new(),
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
                    how: String::new(),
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

fn complete_todo_item(app: &mut App, todo_idx: usize) {
    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
        if todo_idx >= st.draft.todo.len() {
            return;
        }
        let snapshot = st.draft.clone();
        let todo = st.draft.todo.remove(todo_idx);
        let event = Event {
            date: todo.date.clone(),
            how: todo.how.clone(),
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
        app.status_message = Some("Moved TODO to Events.".to_string());
    }
}

fn open_edit_modal(app: &mut App, item: DetailItem) {
    app.error_message = None;
    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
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
            DetailItem::Company => {
                EditModal::company_picker(st.draft.company.as_deref(), &app.companies, snapshot)
            }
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
            DetailItem::Facebook => EditModal::text(
                "Facebook",
                TextTarget::Facebook,
                st.draft.facebook.clone().unwrap_or_default(),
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
                let selected = app
                    .people_config
                    .statuses
                    .iter()
                    .position(|s| s == &st.draft.status)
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
                    optional_list_index(st.draft.city.as_deref(), &app.locations.cities, true);
                EditModal::single_enum("City", SingleEnumTarget::City, selected, true, snapshot)
            }
            DetailItem::State => {
                let selected =
                    optional_list_index(st.draft.state.as_deref(), &app.locations.states, true);
                EditModal::single_enum("State", SingleEnumTarget::State, selected, true, snapshot)
            }
            DetailItem::Country => {
                let selected = optional_list_index(
                    st.draft.country.as_deref(),
                    &app.locations.countries,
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
                let chosen = selected_indices(&app.people_config.technologies, |t| {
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
                let chosen = selected_indices(&app.people_config.relationships, |r| {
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
                let chosen = selected_indices(&app.people_config.languages, |l| {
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
                        Some(todo.how.clone()),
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
                        Some(ev.how.clone()),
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

pub(crate) fn finish_edit_modal(app: &mut App) {
    let is_existing = matches!(app.screen, Screen::PersonDetail(_));
    if !is_existing {
        // In NewPerson mode, check if the computed/edited filename already exists
        if let Screen::NewPerson(st) = &mut app.screen {
            let checked_name_or_file = matches!(
                st.edit_modal,
                Some(EditModal::Text {
                    target: TextTarget::Name | TextTarget::Filename,
                    ..
                })
            );
            let existing_path = app.cm_path.join("people").join(&st.draft_filename);
            if checked_name_or_file && !st.draft_filename.is_empty() && existing_path.exists() {
                let existing_idx = app.people.iter().position(|p| {
                    Path::new(&p.filename).file_name()
                        == Some(std::ffi::OsStr::new(&st.draft_filename))
                });
                let existing_name = existing_idx.map(|i| app.people[i].name.clone());
                st.edit_modal = Some(EditModal::ConfirmExistingPerson {
                    selected: 0,
                    filename: st.draft_filename.clone(),
                    existing_person_idx: existing_idx,
                    existing_name,
                });
                app.error_message = None;
                return;
            }
            st.edit_modal = None;
            st.clamp_focus();
        }
        app.error_message = None;
        return;
    }

    // Existing person: keep events/todo sorted ascending by valid date, then validate (save happens when leaving the person page)
    if let Screen::PersonDetail(st) = &mut app.screen {
        sort_person_items_if_valid(&mut st.draft);
        match validate_person(&st.draft, app.today, &app.locations, &app.people_config) {
            Ok(()) => {
                st.edit_modal = None;
                st.clamp_focus();
                app.error_message = None;
            }
            Err(err) => {
                app.error_message = Some(format!(
                    "Validation error: {err} (fix or press Esc to revert)"
                ));
                if let Some(modal) = &mut st.edit_modal {
                    set_modal_validation_error(modal);
                }
            }
        }
    }
}

pub(crate) fn delete_item(app: &mut App, kind: ItemKind, idx: usize) {
    if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut app.screen {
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
        app.error_message = None;
        app.status_message = Some("Item deleted.".to_string());
    }
}

pub(crate) fn leave_person_detail(app: &mut App, return_to: PersonReturnTarget) {
    app.error_message = None;
    app.status_message = None;
    match return_to {
        PersonReturnTarget::TodoList => {
            app.screen = Screen::TodoList;
            app.normalize_table_selection();
        }
        PersonReturnTarget::PeopleList => {
            app.screen = Screen::PeopleList;
            crate::tui_people::normalize_people_selection(app);
        }
        PersonReturnTarget::NewPerson(st) => {
            app.screen = Screen::NewPerson(st);
        }
    }
}

pub(crate) fn save_current_screen(app: &mut App) {
    save_current_screen_with(app, save_person);
}

fn save_current_screen_with<F>(app: &mut App, mut write_person: F)
where
    F: FnMut(&Person, NaiveDate, &LocationsConfig, &PeopleConfig) -> anyhow::Result<()>,
{
    match &mut app.screen {
        Screen::PersonDetail(st) => {
            sort_person_items_if_valid(&mut st.draft);
            match write_person(&st.draft, app.today, &app.locations, &app.people_config) {
                Ok(()) => {
                    if let Some(idx) = st.person_idx {
                        app.people[idx] = st.draft.clone();
                    }
                    let return_to = st.return_to.clone();
                    leave_person_detail(app, return_to);
                }
                Err(err) => {
                    app.error_message = Some(format!("Cannot save: {err}"));
                }
            }
        }
        Screen::NewPerson(st) => {
            if let Err(err) = validate_person_filename(&st.draft_filename) {
                app.error_message = Some(format!("{err}"));
                return;
            }
            let full_path = app.cm_path.join("people").join(&st.draft_filename);
            if full_path.exists() {
                app.error_message = Some(format!(
                    "File '{}' already exists in people/",
                    st.draft_filename
                ));
                return;
            }
            st.draft.filename = full_path.to_string_lossy().to_string();
            sort_person_items_if_valid(&mut st.draft);
            if let Err(err) =
                validate_person(&st.draft, app.today, &app.locations, &app.people_config)
            {
                app.error_message = Some(format!("{err}"));
                return;
            }
            if let Err(err) = write_person(&st.draft, app.today, &app.locations, &app.people_config)
            {
                app.error_message = Some(format!("Failed to write file: {err}"));
                return;
            }
            let created_name = st.draft.name.clone();
            let created_file = st.draft_filename.clone();
            let return_to = st.return_to.clone();
            app.people.push(st.draft.clone());
            leave_person_detail(app, return_to);
            app.status_message = Some(format!("Created {created_file} ({created_name})."));
        }
        _ => {}
    }
}

pub fn draw_detail_view(app: &App, frame: &mut Frame, st: &DetailState, is_new: bool) {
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
        .map(|item| build_detail_list_item(st, *item, inner_width, app.today, &app.companies))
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

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if is_new {
        Line::from(
            "↑/↓: Navigate | Tab: Section | Enter/e: Edit | Ctrl+A: Add Todo/Event | Ctrl+S: Save New | h: Help | Esc: Cancel",
        )
    } else {
        Line::from(
            "↑/↓: Navigate | Tab: Section | Enter/e: Edit | Ctrl+A: Add | d: Delete | x: Complete TODO | h: Help | Esc: Back",
        )
    };
    frame.render_widget(
        Paragraph::new(footer_line).wrap(Wrap { trim: true }),
        chunks[2],
    );

    if let Some(modal) = &st.edit_modal {
        draw_edit_modal(frame, modal, area, &app.locations, &app.people_config);
    }
}

fn todo_date_style(date: &str, today: NaiveDate) -> Style {
    let (is_overdue, is_future) = todo_date_status(date, today);
    todo_date_style_from_flags(is_overdue, is_future)
}

pub(crate) fn wrap_text_lines(text: &str, avail: usize) -> Vec<String> {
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
    companies: &[Company],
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
        DetailItem::Comment => {
            let prefix = "Comment       : ";
            let prefix_len = prefix.chars().count();
            let comment = p.comment.as_deref().unwrap_or("");
            if comment.is_empty() {
                return ListItem::new(prefix.to_string());
            }
            let avail = inner_width.saturating_sub(prefix_len).max(1);
            let wrapped = wrap_text_lines(comment, avail);
            let indent = " ".repeat(prefix_len);
            let lines: Vec<Line<'static>> = wrapped
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    let pfx = if i == 0 { prefix } else { indent.as_str() };
                    Line::from(format!("{pfx}{line}"))
                })
                .collect();
            ListItem::new(lines)
        }
        _ => ListItem::new(format_detail_item(st, item, companies)),
    }
}

fn format_detail_item(st: &DetailState, item: DetailItem, companies: &[Company]) -> String {
    let p = &st.draft;
    match item {
        DetailItem::Filename => format!("Filename      : {}", st.draft_filename),
        DetailItem::Name => format!("Name*         : {}", p.name),
        DetailItem::Birthday => format!("Birthday      : {}", p.birthday.as_deref().unwrap_or("")),
        DetailItem::Title => format!("Title         : {}", p.title.as_deref().unwrap_or("")),
        DetailItem::Company => {
            let display = p
                .company
                .as_deref()
                .map(|c| match find_company(c, companies) {
                    Some(company) if !company.url.trim().is_empty() => {
                        format!("🏢 {} ({})", company.name, company.url.trim())
                    }
                    Some(company) => format!("🏢 {}", company.name),
                    None => c.to_string(),
                })
                .unwrap_or_default();
            format!("Company       : {display}")
        }
        DetailItem::Status => format!("Status*       : {}", p.status),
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
        DetailItem::Facebook => format!("Facebook      : {}", p.facebook.as_deref().unwrap_or("")),
        DetailItem::Technologies => {
            format!("Technologies  : [{}]", p.technologies.join(", "))
        }
        DetailItem::Relationships => {
            let list: Vec<&str> = p
                .relationships
                .as_deref()
                .map(|r| r.iter().map(String::as_str).collect())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TuiConfig;

    fn sample_app_with_person() -> App {
        let locations = LocationsConfig {
            countries: vec!["USA".to_string()],
            states: vec![],
            cities: vec![],
        };
        let people_config = PeopleConfig {
            languages: vec!["English".to_string()],
            technologies: vec![],
            relationships: vec![],
            channels: vec!["Email".to_string()],
            statuses: vec!["Active".to_string()],
        };
        let person = Person {
            filename: "/tmp/nonexistent-cm/people/alice.yaml".to_string(),
            name: "Alice".to_string(),
            title: None,
            country: Some("USA".to_string()),
            state: None,
            city: None,
            languages: vec!["English".to_string()],
            technologies: vec![],
            company: None,
            relationships: None,
            status: "Active".to_string(),
            birthday: None,
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            comment: None,
            events: vec![],
            todo: vec![],
        };
        App::new(
            "/tmp/nonexistent-cm",
            vec![person],
            vec![],
            None,
            TuiConfig::default(),
            locations,
            people_config,
        )
    }

    #[test]
    fn test_save_current_screen_write_errors() {
        let mut app = sample_app_with_person();
        let existing = app.people[0].clone();
        app.screen = Screen::PersonDetail(Box::new(DetailState::for_existing(0, existing, None)));
        save_current_screen_with(&mut app, |_, _, _, _| Err(anyhow::anyhow!("disk full")));
        assert_eq!(app.error_message.as_deref(), Some("Cannot save: disk full"));

        let mut new_state = DetailState::for_new(&app.cm_path);
        new_state.draft.name = "Bob".to_string();
        new_state.draft.country = Some("USA".to_string());
        new_state.draft.status = "Active".to_string();
        new_state.draft_filename = "bob.yaml".to_string();
        app.error_message = None;
        app.screen = Screen::NewPerson(Box::new(new_state));
        save_current_screen_with(&mut app, |_, _, _, _| Err(anyhow::anyhow!("read-only fs")));
        assert_eq!(
            app.error_message.as_deref(),
            Some("Failed to write file: read-only fs")
        );
    }

    #[test]
    fn test_detail_state_items_same_date_tie_breakers() {
        let app = sample_app_with_person();
        let mut person = app.people[0].clone();
        person.events = vec![
            Event {
                date: "2026.03.10".to_string(),
                how: "Email".to_string(),
                text: "First event".to_string(),
            },
            Event {
                date: "2026.03.10".to_string(),
                how: "Phone".to_string(),
                text: "Second event".to_string(),
            },
        ];
        person.todo = vec![Todo {
            date: "2026.03.10".to_string(),
            how: "Meeting".to_string(),
            text: "Same day todo".to_string(),
        }];
        let st = DetailState::for_existing(0, person, None);
        let tail: Vec<DetailItem> = st
            .items()
            .into_iter()
            .filter(|i| matches!(i, DetailItem::Event(_) | DetailItem::Todo(_)))
            .collect();
        assert_eq!(
            tail,
            vec![
                DetailItem::Event(0),
                DetailItem::Event(1),
                DetailItem::Todo(0),
            ]
        );
    }

    #[test]
    fn test_person_edge_guards() {
        let mut app = sample_app_with_person();
        assert!(help_entries(&Screen::TodoList, 10).is_none());

        // Wrong-screen guards
        app.screen = Screen::TodoList;
        handle_detail_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        save_current_screen_with(&mut app, |_, _, _, _| Ok(()));

        // Out-of-bounds todo / event
        let st = DetailState::for_new(&app.cm_path);
        app.screen = Screen::NewPerson(Box::new(st));
        complete_todo_item(&mut app, 99);
        open_edit_modal(&mut app, DetailItem::Todo(99));
        open_edit_modal(&mut app, DetailItem::Event(99));
        finish_edit_modal(&mut app);

        // format_detail_item for Comment, Todo, Event
        let mut p = app.people[0].clone();
        p.comment = Some("hello".to_string());
        let st_item = DetailState::for_existing(0, p, None);
        assert_eq!(
            format_detail_item(&st_item, DetailItem::Comment, &[]),
            "Comment       : hello"
        );
        assert_eq!(format_detail_item(&st_item, DetailItem::Todo(0), &[]), "");
        assert_eq!(format_detail_item(&st_item, DetailItem::Event(0), &[]), "");
    }

    #[test]
    fn test_person_mutation_fixes() {
        let mut app = sample_app_with_person();
        app.people_config.statuses = vec!["Active".to_string(), "Dormant".to_string()];

        // clamp_focus bounds
        let mut p = app.people[0].clone();
        p.status = "Dormant".to_string();
        p.company = Some("acme.yaml".to_string());
        let mut st = DetailState::for_existing(0, p.clone(), None);
        let max_idx = st.items().len() - 1;
        st.focus_idx = 999;
        st.clamp_focus();
        assert_eq!(st.focus_idx, max_idx);

        // Down at 0 -> 1, Down at max_idx stays at max_idx
        st.focus_idx = 0;
        app.screen = Screen::PersonDetail(Box::new(st));
        handle_detail_key(&mut app, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        if let Screen::PersonDetail(ref st) = app.screen {
            assert_eq!(st.focus_idx, 1);
        }
        if let Screen::PersonDetail(ref mut st) = app.screen {
            st.focus_idx = max_idx;
        }
        handle_detail_key(&mut app, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        if let Screen::PersonDetail(ref st) = app.screen {
            assert_eq!(st.focus_idx, max_idx);
        }

        // Plain 'a' without Ctrl is an unknown key
        app.error_message = None;
        handle_detail_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
        );
        assert!(app.error_message.is_some());

        // open_edit_modal on Status selects index 1 ("Dormant")
        open_edit_modal(&mut app, DetailItem::Status);
        if let Screen::PersonDetail(ref st) = app.screen {
            assert!(matches!(
                st.edit_modal,
                Some(EditModal::SingleEnum { selected: 1, .. })
            ));
        }

        // delete_item with idx == len does not panic
        delete_item(&mut app, ItemKind::Todo, p.todo.len());
        delete_item(&mut app, ItemKind::Event, p.events.len());

        // wrap_text_lines boundary cases
        assert_eq!(wrap_text_lines("ab cd", 5), vec!["ab cd"]);
        assert_eq!(wrap_text_lines("ab cde", 5), vec!["ab", "cde"]);
        assert_eq!(wrap_text_lines("abcde", 5), vec!["abcde"]);
        assert_eq!(wrap_text_lines("abcdef", 3), vec!["abc", "def"]);

        // format_detail_item with company having whitespace-only URL omits "()"
        let blank_url_co = Company {
            filename: "/tmp/nonexistent-cm/companies/acme.yaml".to_string(),
            name: "Acme".to_string(),
            url: "   ".to_string(),
            address: None,
            comments: None,
            meetups: vec![],
        };
        if let Screen::PersonDetail(ref st) = app.screen {
            let line = format_detail_item(st, DetailItem::Company, &[blank_url_co]);
            assert_eq!(line, "Company       : 🏢 Acme");
            assert!(!line.contains("()"), "line: {line}");
        }
    }
}
