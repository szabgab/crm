use chrono::NaiveDate;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::tui::{
    centered_rect, highlight_matches, insert_cursor_marker, search_matches, App, ListScreen, Screen,
};
use crate::{
    save_app_config, save_person, validate_person, Config, LocationsConfig, PeopleConfig, Person,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigField {
    PageSize,
    Countries,
    States,
    Cities,
    Languages,
    Technologies,
    Relationships,
    Channels,
    Statuses,
}

impl ConfigField {
    const ALL: &'static [Self] = &[
        Self::PageSize,
        Self::Countries,
        Self::States,
        Self::Cities,
        Self::Languages,
        Self::Technologies,
        Self::Relationships,
        Self::Channels,
        Self::Statuses,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigListField {
    Countries,
    States,
    Cities,
    Languages,
    Technologies,
    Relationships,
    Channels,
    Statuses,
}

impl ConfigListField {
    fn title(self) -> &'static str {
        match self {
            Self::Countries => "locations.countries",
            Self::States => "locations.states",
            Self::Cities => "locations.cities",
            Self::Languages => "people.languages",
            Self::Technologies => "people.technologies",
            Self::Relationships => "people.relationships",
            Self::Channels => "people.channels",
            Self::Statuses => "people.statuses",
        }
    }

    fn list(self, cfg: &Config) -> &Vec<String> {
        match self {
            Self::Countries => &cfg.locations.countries,
            Self::States => &cfg.locations.states,
            Self::Cities => &cfg.locations.cities,
            Self::Languages => &cfg.people.languages,
            Self::Technologies => &cfg.people.technologies,
            Self::Relationships => &cfg.people.relationships,
            Self::Channels => &cfg.people.channels,
            Self::Statuses => &cfg.people.statuses,
        }
    }

    fn list_mut(self, cfg: &mut Config) -> &mut Vec<String> {
        match self {
            Self::Countries => &mut cfg.locations.countries,
            Self::States => &mut cfg.locations.states,
            Self::Cities => &mut cfg.locations.cities,
            Self::Languages => &mut cfg.people.languages,
            Self::Technologies => &mut cfg.people.technologies,
            Self::Relationships => &mut cfg.people.relationships,
            Self::Channels => &mut cfg.people.channels,
            Self::Statuses => &mut cfg.people.statuses,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ConfigModal {
    PageSizeInput {
        value: String,
        cursor: usize,
    },
    ListItemInput {
        field: ConfigListField,
        editing_old: Option<String>,
        value: String,
        cursor: usize,
    },
    ConfirmClose {
        selected: usize,
    },
}

#[derive(Debug, Clone)]
pub struct ConfigListEditorState {
    pub field: ConfigListField,
    pub selected: usize,
    pub list_state: ListState,
    pub filter: String,
    pub filter_active: bool,
}

impl ConfigListEditorState {
    fn new(field: ConfigListField) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            field,
            selected: 0,
            list_state,
            filter: String::new(),
            filter_active: false,
        }
    }

    fn filtered_indices(&self, cfg: &Config) -> Vec<usize> {
        let list = self.field.list(cfg);
        list.iter()
            .enumerate()
            .filter(|(_, item)| self.filter.is_empty() || search_matches(item, &self.filter))
            .map(|(i, _)| i)
            .collect()
    }

    fn clamp(&mut self, cfg: &Config) {
        let len = self.filtered_indices(cfg).len();
        if len == 0 {
            self.selected = 0;
            self.list_state.select(None);
        } else {
            if self.selected >= len {
                self.selected = len - 1;
            }
            self.list_state.select(Some(self.selected));
        }
    }

    fn select_value(&mut self, cfg: &Config, target: &str) {
        let indices = self.filtered_indices(cfg);
        let list = self.field.list(cfg);
        if let Some(pos) = indices.iter().position(|&i| list[i] == target) {
            self.selected = pos;
            self.list_state.select(Some(pos));
        } else {
            self.clamp(cfg);
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConfigState {
    pub original: Config,
    pub draft: Config,
    pub renames: Vec<(ConfigListField, String, String)>,
    pub focus_idx: usize,
    pub list_state: ListState,
    pub list_editor: Option<ConfigListEditorState>,
    pub modal: Option<ConfigModal>,
    pub(crate) return_to: ListScreen,
}

impl ConfigState {
    pub(crate) fn new(config: Config, return_to: ListScreen) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            original: config.clone(),
            draft: config,
            renames: Vec::new(),
            focus_idx: 0,
            list_state,
            list_editor: None,
            modal: None,
            return_to,
        }
    }

    fn has_unsaved_changes(&self) -> bool {
        self.draft != self.original || !self.renames.is_empty()
    }

    fn clamp_focus(&mut self) {
        let len = ConfigField::ALL.len();
        if self.focus_idx >= len {
            self.focus_idx = len - 1;
        }
        self.list_state.select(Some(self.focus_idx));
    }
}

pub fn open_config_screen(app: &mut App) {
    let Some(return_to) = app.screen.as_list() else {
        return;
    };
    let config = Config {
        tui: app.tui_config.clone(),
        locations: app.locations.clone(),
        people: app.people_config.clone(),
    };
    app.status_message = None;
    app.error_message = None;
    app.screen = Screen::Config(Box::new(ConfigState::new(config, return_to)));
}

pub fn is_input_active(screen: &Screen) -> bool {
    if let Screen::Config(st) = screen {
        if st.modal.is_some() {
            return true;
        }
        if let Some(editor) = &st.list_editor {
            return editor.filter_active;
        }
    }
    false
}

pub fn help_entries(
    screen: &Screen,
    page_size: usize,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    let Screen::Config(st) = screen else {
        return None;
    };
    if st.list_editor.is_some() {
        return Some((
            "Config List Editor",
            vec![
                ("Up / k", "Move selection up one item".to_string()),
                ("Down / j", "Move selection down one item".to_string()),
                (
                    "PageUp / PageDown",
                    format!("Jump {page_size} items up/down"),
                ),
                ("Home / End", "Jump to first / last item".to_string()),
                ("/", "Filter items (Enter applies, Esc clears)".to_string()),
                ("Ctrl+A", "Add a new value".to_string()),
                ("Enter / e", "Rename selected value".to_string()),
                ("d", "Delete selected value (blocked if in use)".to_string()),
                ("Esc", "Return to Config overview".to_string()),
                ("h", "Show / close this help window".to_string()),
            ],
        ));
    }
    Some((
        "Config Editor (config.toml)",
        vec![
            (
                "Up / k, Down / j",
                "Move selection between fields".to_string(),
            ),
            ("Home / End", "Jump to first / last field".to_string()),
            (
                "Enter / e",
                "Edit tui.page_size or open list editor".to_string(),
            ),
            (
                "Ctrl+S",
                "Validate and save config.toml (and renamed people)".to_string(),
            ),
            (
                "Esc",
                "Return to previous list (prompts if unsaved)".to_string(),
            ),
            ("h", "Show / close this help window".to_string()),
            ("q", "Quit the application".to_string()),
        ],
    ))
}

fn sort_config_list(list: &mut [String]) {
    list.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
}

fn apply_renames_to_value(
    renames: &[(ConfigListField, String, String)],
    field: ConfigListField,
    initial: &str,
) -> String {
    let mut cur = initial.to_string();
    for (rf, old, new) in renames {
        if *rf == field && cur == *old {
            cur = new.clone();
        }
    }
    cur
}

fn count_people_using(
    people: &[Person],
    renames: &[(ConfigListField, String, String)],
    field: ConfigListField,
    value: &str,
) -> usize {
    people
        .iter()
        .filter(|p| match field {
            ConfigListField::Countries => p
                .country
                .as_deref()
                .is_some_and(|c| apply_renames_to_value(renames, field, c) == value),
            ConfigListField::States => p
                .state
                .as_deref()
                .is_some_and(|s| apply_renames_to_value(renames, field, s) == value),
            ConfigListField::Cities => p
                .city
                .as_deref()
                .is_some_and(|c| apply_renames_to_value(renames, field, c) == value),
            ConfigListField::Languages => p
                .languages
                .iter()
                .any(|l| apply_renames_to_value(renames, field, l) == value),
            ConfigListField::Technologies => p
                .technologies
                .iter()
                .any(|t| apply_renames_to_value(renames, field, t) == value),
            ConfigListField::Relationships => p
                .relationships
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|r| apply_renames_to_value(renames, field, r) == value),
            ConfigListField::Channels => {
                p.todo
                    .iter()
                    .any(|t| apply_renames_to_value(renames, field, &t.how) == value)
                    || p.events
                        .iter()
                        .any(|e| apply_renames_to_value(renames, field, &e.how) == value)
            }
            ConfigListField::Statuses => apply_renames_to_value(renames, field, &p.status) == value,
        })
        .count()
}

fn apply_renames_to_person(
    person: &mut Person,
    renames: &[(ConfigListField, String, String)],
) -> bool {
    let mut changed = false;
    if let Some(c) = &person.country {
        let updated = apply_renames_to_value(renames, ConfigListField::Countries, c);
        if &updated != c {
            person.country = Some(updated);
            changed = true;
        }
    }
    if let Some(s) = &person.state {
        let updated = apply_renames_to_value(renames, ConfigListField::States, s);
        if &updated != s {
            person.state = Some(updated);
            changed = true;
        }
    }
    if let Some(c) = &person.city {
        let updated = apply_renames_to_value(renames, ConfigListField::Cities, c);
        if &updated != c {
            person.city = Some(updated);
            changed = true;
        }
    }
    for lang in &mut person.languages {
        let updated = apply_renames_to_value(renames, ConfigListField::Languages, lang);
        if &updated != lang {
            *lang = updated;
            changed = true;
        }
    }
    for tech in &mut person.technologies {
        let updated = apply_renames_to_value(renames, ConfigListField::Technologies, tech);
        if &updated != tech {
            *tech = updated;
            changed = true;
        }
    }
    if let Some(rels) = &mut person.relationships {
        for rel in rels {
            let updated = apply_renames_to_value(renames, ConfigListField::Relationships, rel);
            if &updated != rel {
                *rel = updated;
                changed = true;
            }
        }
    }
    for todo in &mut person.todo {
        let updated = apply_renames_to_value(renames, ConfigListField::Channels, &todo.how);
        if updated != todo.how {
            todo.how = updated;
            changed = true;
        }
    }
    for ev in &mut person.events {
        let updated = apply_renames_to_value(renames, ConfigListField::Channels, &ev.how);
        if updated != ev.how {
            ev.how = updated;
            changed = true;
        }
    }
    let updated_status = apply_renames_to_value(renames, ConfigListField::Statuses, &person.status);
    if updated_status != person.status {
        person.status = updated_status;
        changed = true;
    }
    changed
}

fn leave_config(app: &mut App, return_to: ListScreen) {
    app.error_message = None;
    app.screen = Screen::from_list(return_to);
    app.normalize_list(return_to);
}

fn save_config_screen(
    app: &mut App,
    draft: Config,
    renames: Vec<(ConfigListField, String, String)>,
    return_to: ListScreen,
) {
    save_config_screen_with(app, draft, renames, return_to, save_app_config, save_person);
}

fn save_config_screen_with<FConfig, FPerson>(
    app: &mut App,
    draft: Config,
    renames: Vec<(ConfigListField, String, String)>,
    return_to: ListScreen,
    mut write_config: FConfig,
    mut write_person: FPerson,
) where
    FConfig: FnMut(&std::path::Path, &Config) -> anyhow::Result<()>,
    FPerson: FnMut(&Person, NaiveDate, &LocationsConfig, &PeopleConfig) -> anyhow::Result<()>,
{
    if draft.tui.page_size < 1 {
        app.error_message = Some("tui.page_size must be at least 1.".to_string());
        return;
    }

    let mut updated_people: Vec<(usize, Person)> = Vec::new();
    if !renames.is_empty() {
        for (idx, p) in app.people.iter().enumerate() {
            let mut candidate = p.clone();
            if apply_renames_to_person(&mut candidate, &renames) {
                if let Err(err) =
                    validate_person(&candidate, app.today, &draft.locations, &draft.people)
                {
                    app.error_message = Some(format!(
                        "Cannot save: '{}' failed validation: {err}",
                        p.name
                    ));
                    return;
                }
                updated_people.push((idx, candidate));
            }
        }
    }

    if let Err(err) = write_config(&app.cm_path, &draft) {
        app.error_message = Some(format!("Failed to save config.toml: {err}"));
        return;
    }

    for (idx, person) in &updated_people {
        if let Err(err) = write_person(person, app.today, &draft.locations, &draft.people) {
            app.error_message = Some(format!(
                "Saved config.toml, but failed to update '{}': {err}",
                person.name
            ));
            return;
        }
        app.people[*idx] = person.clone();
    }

    app.tui_config = draft.tui;
    app.locations = draft.locations;
    app.people_config = draft.people;
    leave_config(app, return_to);
    app.status_message = if updated_people.is_empty() {
        Some("Saved config.toml.".to_string())
    } else {
        Some(format!(
            "Saved config.toml and updated {} person file(s).",
            updated_people.len()
        ))
    };
}

pub fn handle_config_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    let has_modal = matches!(&app.screen, Screen::Config(st) if st.modal.is_some());
    if has_modal {
        handle_config_modal_key(app, key);
        return;
    }

    let has_editor = matches!(&app.screen, Screen::Config(st) if st.list_editor.is_some());
    if has_editor {
        handle_list_editor_key(app, key);
        return;
    }

    if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
        if let Screen::Config(st) = &app.screen {
            let (draft, renames, return_to) = (st.draft.clone(), st.renames.clone(), st.return_to);
            save_config_screen(app, draft, renames, return_to);
        }
        return;
    }

    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Esc => {
            if let Screen::Config(st) = &mut app.screen {
                if st.has_unsaved_changes() {
                    st.modal = Some(ConfigModal::ConfirmClose { selected: 0 });
                } else {
                    let return_to = st.return_to;
                    app.status_message = None;
                    leave_config(app, return_to);
                }
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Screen::Config(st) = &mut app.screen {
                if st.focus_idx + 1 < ConfigField::ALL.len() {
                    st.focus_idx += 1;
                }
                st.clamp_focus();
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Screen::Config(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::Home => {
            if let Screen::Config(st) = &mut app.screen {
                st.focus_idx = 0;
                st.clamp_focus();
            }
        }
        KeyCode::End => {
            if let Screen::Config(st) = &mut app.screen {
                st.focus_idx = ConfigField::ALL.len().saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Screen::Config(st) = &mut app.screen {
                match ConfigField::ALL[st.focus_idx] {
                    ConfigField::PageSize => {
                        let val = st.draft.tui.page_size.to_string();
                        let cursor = val.chars().count();
                        st.modal = Some(ConfigModal::PageSizeInput { value: val, cursor });
                    }
                    ConfigField::Countries => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Countries);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::States => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::States);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Cities => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Cities);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Languages => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Languages);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Technologies => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Technologies);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Relationships => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Relationships);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Channels => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Channels);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                    ConfigField::Statuses => {
                        let mut ed = ConfigListEditorState::new(ConfigListField::Statuses);
                        ed.clamp(&st.draft);
                        st.list_editor = Some(ed);
                    }
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

fn handle_list_editor_key(app: &mut App, key: KeyEvent) {
    let page_size = app.tui_config.effective_page_size();
    let Screen::Config(st) = &mut app.screen else {
        return;
    };
    let Some(ed) = &mut st.list_editor else {
        return;
    };

    if key.code == KeyCode::Char('a') && key.modifiers.contains(KeyModifiers::CONTROL) {
        st.modal = Some(ConfigModal::ListItemInput {
            field: ed.field,
            editing_old: None,
            value: String::new(),
            cursor: 0,
        });
        return;
    }

    if ed.filter_active {
        match key.code {
            KeyCode::Esc => {
                ed.filter.clear();
                ed.filter_active = false;
                ed.clamp(&st.draft);
            }
            KeyCode::Enter => {
                ed.filter_active = false;
            }
            KeyCode::Backspace => {
                ed.filter.pop();
                ed.clamp(&st.draft);
            }
            KeyCode::Down => {
                let len = ed.filtered_indices(&st.draft).len();
                if ed.selected + 1 < len {
                    ed.selected += 1;
                }
                ed.clamp(&st.draft);
            }
            KeyCode::Up => {
                ed.selected = ed.selected.saturating_sub(1);
                ed.clamp(&st.draft);
            }
            KeyCode::PageDown => {
                let len = ed.filtered_indices(&st.draft).len();
                if len > 0 {
                    ed.selected = (ed.selected + page_size).min(len - 1);
                }
                ed.clamp(&st.draft);
            }
            KeyCode::PageUp => {
                ed.selected = ed.selected.saturating_sub(page_size);
                ed.clamp(&st.draft);
            }
            KeyCode::Home => {
                ed.selected = 0;
                ed.clamp(&st.draft);
            }
            KeyCode::End => {
                let len = ed.filtered_indices(&st.draft).len();
                ed.selected = len.saturating_sub(1);
                ed.clamp(&st.draft);
            }
            KeyCode::Char(c) => {
                ed.filter.push(c);
                ed.clamp(&st.draft);
            }
            _ => {}
        }
        return;
    }

    let indices = ed.filtered_indices(&st.draft);
    let len = indices.len();
    match key.code {
        KeyCode::Esc => {
            if !ed.filter.is_empty() {
                ed.filter.clear();
                ed.clamp(&st.draft);
            } else {
                st.list_editor = None;
            }
        }
        KeyCode::Char('/') => {
            ed.filter_active = true;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if ed.selected + 1 < len {
                ed.selected += 1;
            }
            ed.clamp(&st.draft);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            ed.selected = ed.selected.saturating_sub(1);
            ed.clamp(&st.draft);
        }
        KeyCode::PageDown => {
            if len > 0 {
                ed.selected = (ed.selected + page_size).min(len - 1);
            }
            ed.clamp(&st.draft);
        }
        KeyCode::PageUp => {
            ed.selected = ed.selected.saturating_sub(page_size);
            ed.clamp(&st.draft);
        }
        KeyCode::Home => {
            ed.selected = 0;
            ed.clamp(&st.draft);
        }
        KeyCode::End => {
            ed.selected = len.saturating_sub(1);
            ed.clamp(&st.draft);
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Some(&item_idx) = indices.get(ed.selected) {
                let current = ed.field.list(&st.draft)[item_idx].clone();
                let cursor = current.chars().count();
                st.modal = Some(ConfigModal::ListItemInput {
                    field: ed.field,
                    editing_old: Some(current.clone()),
                    value: current,
                    cursor,
                });
            }
        }
        KeyCode::Char('d') => {
            if let Some(&item_idx) = indices.get(ed.selected) {
                let field = ed.field;
                let value = field.list(&st.draft)[item_idx].clone();
                let used_count = count_people_using(&app.people, &st.renames, field, &value);
                if used_count > 0 {
                    app.error_message = Some(format!(
                        "Cannot remove '{value}' from {}: used by {used_count} person(s).",
                        field.title()
                    ));
                } else {
                    field.list_mut(&mut st.draft).remove(item_idx);
                    ed.clamp(&st.draft);
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

fn handle_text_edit_key(value: &mut String, cursor: &mut usize, key: KeyEvent) {
    match key.code {
        KeyCode::Left => *cursor = cursor.saturating_sub(1),
        KeyCode::Right => {
            let len = value.chars().count();
            if *cursor < len {
                *cursor += 1;
            }
        }
        KeyCode::Home => *cursor = 0,
        KeyCode::End => *cursor = value.chars().count(),
        KeyCode::Backspace => {
            if *cursor > 0 {
                let mut chars: Vec<char> = value.chars().collect();
                chars.remove(*cursor - 1);
                *value = chars.into_iter().collect();
                *cursor -= 1;
            }
        }
        KeyCode::Delete => {
            let mut chars: Vec<char> = value.chars().collect();
            if *cursor < chars.len() {
                chars.remove(*cursor);
                *value = chars.into_iter().collect();
            }
        }
        KeyCode::Char(c) => {
            let mut chars: Vec<char> = value.chars().collect();
            chars.insert(*cursor, c);
            *value = chars.into_iter().collect();
            *cursor += 1;
        }
        _ => {}
    }
}

fn handle_config_modal_key(app: &mut App, key: KeyEvent) {
    enum Action {
        None,
        SaveAndClose,
        DiscardAndClose(ListScreen),
    }

    let mut action = Action::None;
    {
        let Screen::Config(st) = &mut app.screen else {
            return;
        };
        let Some(modal) = &mut st.modal else {
            return;
        };

        match modal {
            ConfigModal::PageSizeInput { value, cursor } => match key.code {
                KeyCode::Esc => {
                    st.modal = None;
                }
                KeyCode::Enter => {
                    let trimmed = value.trim();
                    match trimmed.parse::<usize>() {
                        Ok(n) if n >= 1 => {
                            st.draft.tui.page_size = n;
                            st.modal = None;
                        }
                        _ => {
                            app.error_message =
                                Some("Invalid page_size: must be an integer >= 1.".to_string());
                        }
                    }
                }
                _ => handle_text_edit_key(value, cursor, key),
            },
            ConfigModal::ListItemInput {
                field,
                editing_old,
                value,
                cursor,
            } => match key.code {
                KeyCode::Esc => {
                    st.modal = None;
                }
                KeyCode::Enter => {
                    let trimmed = value.trim().to_string();
                    if trimmed.is_empty() {
                        app.error_message = Some("Value cannot be empty.".to_string());
                        return;
                    }
                    let field = *field;
                    let old_opt = editing_old.clone();
                    let list = field.list_mut(&mut st.draft);
                    let is_dup = match &old_opt {
                        Some(old) => trimmed != *old && list.iter().any(|x| x == &trimmed),
                        None => list.iter().any(|x| x == &trimmed),
                    };
                    if is_dup {
                        app.error_message = Some(format!(
                            "'{}' already exists in {}.",
                            trimmed,
                            field.title()
                        ));
                        return;
                    }
                    match old_opt {
                        Some(old) => {
                            if trimmed != old {
                                if let Some(pos) = list.iter().position(|x| x == &old) {
                                    list[pos] = trimmed.clone();
                                }
                                sort_config_list(list);
                                st.renames.push((field, old, trimmed.clone()));
                            }
                        }
                        None => {
                            list.push(trimmed.clone());
                            sort_config_list(list);
                        }
                    }
                    if let Some(ed) = &mut st.list_editor {
                        ed.select_value(&st.draft, &trimmed);
                    }
                    st.modal = None;
                }
                _ => handle_text_edit_key(value, cursor, key),
            },
            ConfigModal::ConfirmClose { selected } => match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    *selected = selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if *selected < 2 {
                        *selected += 1;
                    }
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    st.modal = None;
                    action = Action::SaveAndClose;
                }
                KeyCode::Esc => {
                    st.modal = None;
                }
                KeyCode::Char('f') | KeyCode::Char('F') => {
                    let rt = st.return_to;
                    st.modal = None;
                    action = Action::DiscardAndClose(rt);
                }
                KeyCode::Enter => match *selected {
                    0 => {
                        st.modal = None;
                        action = Action::SaveAndClose;
                    }
                    1 => {
                        st.modal = None;
                    }
                    _ => {
                        let rt = st.return_to;
                        st.modal = None;
                        action = Action::DiscardAndClose(rt);
                    }
                },
                _ => {}
            },
        }
    }

    match action {
        Action::None => {}
        Action::SaveAndClose => {
            if let Screen::Config(st) = &app.screen {
                let (draft, renames, return_to) =
                    (st.draft.clone(), st.renames.clone(), st.return_to);
                save_config_screen(app, draft, renames, return_to);
            }
        }
        Action::DiscardAndClose(rt) => {
            app.status_message = None;
            leave_config(app, rt);
        }
    }
}

pub fn draw_config_view(app: &App, frame: &mut Frame, st: &ConfigState) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(area);

    let dirty_marker = if st.has_unsaved_changes() {
        " [modified]"
    } else {
        ""
    };
    let header_title = format!(
        " Config — {}/config.toml{} ",
        app.cm_path.display(),
        dirty_marker
    );
    let header_text = if let Some(ed) = &st.list_editor {
        let filter_info = if ed.filter_active {
            format!(" | Search: {}_", ed.filter)
        } else if !ed.filter.is_empty() {
            format!(" | Filter: '{}'", ed.filter)
        } else {
            String::new()
        };
        format!("Editing {}{}", ed.field.title(), filter_info)
    } else {
        "Edit config.toml settings".to_string()
    };
    let header = Paragraph::new(header_text)
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(header_title));
    frame.render_widget(header, chunks[0]);

    if let Some(ed) = &st.list_editor {
        draw_list_editor(frame, chunks[1], &st.draft, ed);
    } else {
        draw_main_config_list(frame, chunks[1], st);
    }

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if let Some(ed) = &st.list_editor {
        if ed.filter_active {
            Line::from(
                "Filter: type to search | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear",
            )
        } else {
            Line::from(
                "↑/↓: Navigate | /: Filter | Ctrl+A: Add | Enter/e: Rename | d: Delete | h: Help | Esc: Back",
            )
        }
    } else {
        Line::from("↑/↓: Navigate | Enter/e: Edit | Ctrl+S: Save | h: Help | Esc: Back")
    };
    frame.render_widget(
        Paragraph::new(footer_line).wrap(Wrap { trim: true }),
        chunks[2],
    );

    if let Some(modal) = &st.modal {
        draw_config_modal(frame, modal, area);
    }
}

fn format_list_preview(items: &[String]) -> String {
    if items.is_empty() {
        return "0 items".to_string();
    }
    let preview: Vec<&str> = items.iter().take(4).map(String::as_str).collect();
    let suffix = if items.len() > 4 { ", ..." } else { "" };
    format!("{} items [{}{}]", items.len(), preview.join(", "), suffix)
}

fn draw_main_config_list(frame: &mut Frame, area: Rect, st: &ConfigState) {
    let items: Vec<ListItem> = ConfigField::ALL
        .iter()
        .map(|field| {
            let line = match field {
                ConfigField::PageSize => {
                    format!("tui.page_size         : {}", st.draft.tui.page_size)
                }
                ConfigField::Countries => format!(
                    "locations.countries   : {}",
                    format_list_preview(&st.draft.locations.countries)
                ),
                ConfigField::States => format!(
                    "locations.states      : {}",
                    format_list_preview(&st.draft.locations.states)
                ),
                ConfigField::Cities => format!(
                    "locations.cities      : {}",
                    format_list_preview(&st.draft.locations.cities)
                ),
                ConfigField::Languages => format!(
                    "people.languages      : {}",
                    format_list_preview(&st.draft.people.languages)
                ),
                ConfigField::Technologies => format!(
                    "people.technologies   : {}",
                    format_list_preview(&st.draft.people.technologies)
                ),
                ConfigField::Relationships => format!(
                    "people.relationships  : {}",
                    format_list_preview(&st.draft.people.relationships)
                ),
                ConfigField::Channels => format!(
                    "people.channels       : {}",
                    format_list_preview(&st.draft.people.channels)
                ),
                ConfigField::Statuses => format!(
                    "people.statuses       : {}",
                    format_list_preview(&st.draft.people.statuses)
                ),
            };
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Configuration Fields "),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );
    let mut ls = st.list_state.clone();
    frame.render_stateful_widget(list, area, &mut ls);
}

fn draw_list_editor(frame: &mut Frame, area: Rect, cfg: &Config, ed: &ConfigListEditorState) {
    let indices = ed.filtered_indices(cfg);
    let full_list = ed.field.list(cfg);
    let items: Vec<ListItem> = indices
        .iter()
        .map(|&i| ListItem::new(highlight_matches(&full_list[i], &ed.filter)))
        .collect();

    let title = format!(" {} ({}) ", ed.field.title(), indices.len());
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );
    let mut ls = ed.list_state.clone();
    frame.render_stateful_widget(list, area, &mut ls);
}

fn draw_config_modal(frame: &mut Frame, modal: &ConfigModal, area: Rect) {
    let popup = centered_rect(64, 40, area);
    frame.render_widget(Clear, popup);

    match modal {
        ConfigModal::PageSizeInput { value, cursor } => {
            let display = insert_cursor_marker(value, *cursor);
            let p = Paragraph::new(vec![
                Line::from(display),
                Line::from(""),
                Line::from(Span::styled(
                    "Enter: Save | Esc: Cancel",
                    Style::default().fg(Color::DarkGray),
                )),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Edit tui.page_size (>= 1) ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
        ConfigModal::ListItemInput {
            field,
            editing_old,
            value,
            cursor,
        } => {
            let action = if editing_old.is_some() {
                "Rename"
            } else {
                "Add"
            };
            let title = format!(" {action} {} ", field.title());
            let display = insert_cursor_marker(value, *cursor);
            let p = Paragraph::new(vec![
                Line::from(display),
                Line::from(""),
                Line::from(Span::styled(
                    "Enter: Save | Esc: Cancel",
                    Style::default().fg(Color::DarkGray),
                )),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(title)
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
        ConfigModal::ConfirmClose { selected } => {
            let opts = [
                ("s", "Save before closing"),
                ("Esc", "Keep editing"),
                ("f", "Forget about it"),
            ];
            let mut lines = vec![
                Line::from("Config has unsaved changes. What would you like to do?"),
                Line::from(""),
            ];
            for (i, (k, label)) in opts.iter().enumerate() {
                let marker = if *selected == i { "> " } else { "  " };
                let style = if *selected == i {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                lines.push(Line::from(Span::styled(
                    format!("{marker}[{k}] {label}"),
                    style,
                )));
            }
            let p = Paragraph::new(lines)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(" Unsaved Config ")
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TuiConfig;

    fn sample_config() -> Config {
        Config {
            tui: TuiConfig { page_size: 10 },
            locations: LocationsConfig {
                countries: vec!["USA".to_string(), "Canada".to_string()],
                states: vec![],
                cities: vec![],
            },
            people: PeopleConfig {
                languages: vec!["English".to_string()],
                technologies: vec![],
                relationships: vec![],
                channels: vec!["Email".to_string()],
                statuses: vec!["Active".to_string()],
            },
        }
    }

    fn sample_app(config: &Config) -> App {
        let person = Person {
            filename: "alice.yaml".to_string(),
            name: "Alice".to_string(),
            title: None,
            country: Some("Canada".to_string()),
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
            config.tui.clone(),
            config.locations.clone(),
            config.people.clone(),
        )
    }

    #[test]
    fn test_save_config_screen_validation_and_write_errors() {
        let cfg = sample_config();
        let mut app = sample_app(&cfg);

        // 1. page_size < 1
        let mut bad_page = cfg.clone();
        bad_page.tui.page_size = 0;
        save_config_screen_with(
            &mut app,
            bad_page,
            vec![],
            ListScreen::Todo,
            |_, _| Ok(()),
            |_, _, _, _| Ok(()),
        );
        assert_eq!(
            app.error_message.as_deref(),
            Some("tui.page_size must be at least 1.")
        );

        // 2. write_config fails
        app.error_message = None;
        save_config_screen_with(
            &mut app,
            cfg.clone(),
            vec![],
            ListScreen::Todo,
            |_, _| Err(anyhow::anyhow!("disk full")),
            |_, _, _, _| Ok(()),
        );
        assert_eq!(
            app.error_message.as_deref(),
            Some("Failed to save config.toml: disk full")
        );

        // 3. write_person fails after rename
        app.error_message = None;
        let mut renamed_cfg = cfg;
        renamed_cfg.locations.countries = vec!["USA".to_string(), "CA".to_string()];
        save_config_screen_with(
            &mut app,
            renamed_cfg,
            vec![(
                ConfigListField::Countries,
                "Canada".to_string(),
                "CA".to_string(),
            )],
            ListScreen::Todo,
            |_, _| Ok(()),
            |_, _, _, _| Err(anyhow::anyhow!("permission denied")),
        );
        assert_eq!(
            app.error_message.as_deref(),
            Some("Saved config.toml, but failed to update 'Alice': permission denied")
        );
    }

    #[test]
    fn test_config_edge_guards() {
        let cfg = sample_config();
        let mut st = ConfigState::new(cfg.clone(), ListScreen::Todo);
        st.focus_idx = 999;
        st.clamp_focus();
        assert_eq!(st.focus_idx, ConfigField::ALL.len() - 1);

        let mut app = sample_app(&cfg);
        assert!(help_entries(&Screen::TodoList, 10).is_none());
        handle_list_editor_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_config_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        open_config_screen(&mut app);
        assert!(matches!(app.screen, Screen::Config(_)));
        open_config_screen(&mut app);
        handle_list_editor_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_config_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        let mut list = vec!["alpha".to_string(), "Alpha".to_string()];
        sort_config_list(&mut list);
        assert_eq!(list, vec!["Alpha".to_string(), "alpha".to_string()]);

        if let Screen::Config(ref mut st) = app.screen {
            st.modal = Some(ConfigModal::ConfirmClose { selected: 0 });
        }
        handle_config_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        );
        assert!(matches!(
            app.screen,
            Screen::Config(ref st) if matches!(st.modal, Some(ConfigModal::ConfirmClose { .. }))
        ));
    }
}
