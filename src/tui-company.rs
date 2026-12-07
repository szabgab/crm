use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use tui_textarea::{CursorMove, TextArea};

use crate::tui::{
    centered_rect, insert_cursor_marker, textarea_input_with_clipboard, App, EditModal, Screen,
};
use crate::tui_person::wrap_text_lines;
use crate::{
    save_company, slugify_company_filename, validate_company, validate_company_filename, Company,
    Meetup,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanyDetailItem {
    Name,
    Filename,
    Url,
    Address,
    Comments,
    Meetup(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanyTextTarget {
    Name,
    Filename,
    Url,
    Address,
    Comments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeetupField {
    Date,
    Group,
    Comments,
}

#[derive(Debug, Clone)]
pub enum CompanyModal {
    Text {
        label: &'static str,
        target: CompanyTextTarget,
        value: String,
        cursor: usize,
    },
    MultiLineText {
        label: &'static str,
        textarea: Box<TextArea<'static>>,
    },
    MeetupEditor {
        index: usize,
        field: MeetupField,
        date: String,
        date_cursor: usize,
        group: String,
        group_cursor: usize,
        comments: Box<TextArea<'static>>,
        is_new: bool,
    },
    ConfirmDeleteMeetup {
        index: usize,
    },
    ConfirmClose {
        selected: usize,
    },
}

#[derive(Debug, Clone)]
pub enum CompanyReturnTarget {
    CompaniesList,
    PersonScreen(Box<Screen>),
}

#[derive(Debug, Clone)]
pub struct CompanyDetailState {
    pub company_idx: Option<usize>,
    pub draft: Company,
    pub draft_filename: String,
    pub filename_manually_edited: bool,
    pub focus_idx: usize,
    pub list_state: ListState,
    pub modal: Option<CompanyModal>,
    pub return_to: CompanyReturnTarget,
}

impl CompanyDetailState {
    pub fn for_existing(company_idx: usize, company: Company) -> Self {
        let filename = Path::new(&company.filename)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            company_idx: Some(company_idx),
            draft: company,
            draft_filename: filename,
            filename_manually_edited: true,
            focus_idx: 0,
            list_state,
            modal: None,
            return_to: CompanyReturnTarget::CompaniesList,
        }
    }

    pub fn for_new(cm_path: &Path) -> Self {
        let company = Company {
            filename: cm_path.join("companies").to_string_lossy().to_string(),
            name: String::new(),
            url: String::new(),
            address: None,
            comments: None,
            meetups: Vec::new(),
        };
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            company_idx: None,
            draft: company,
            draft_filename: String::new(),
            filename_manually_edited: false,
            focus_idx: 0,
            list_state,
            modal: None,
            return_to: CompanyReturnTarget::CompaniesList,
        }
    }

    pub fn is_new(&self) -> bool {
        self.company_idx.is_none()
    }

    pub fn items(&self) -> Vec<CompanyDetailItem> {
        let mut items = vec![CompanyDetailItem::Name];
        if self.is_new() {
            items.push(CompanyDetailItem::Filename);
        }
        items.extend_from_slice(&[
            CompanyDetailItem::Url,
            CompanyDetailItem::Address,
            CompanyDetailItem::Comments,
        ]);
        for idx in 0..self.draft.meetups.len() {
            items.push(CompanyDetailItem::Meetup(idx));
        }
        items
    }

    pub fn focused_item(&self) -> Option<CompanyDetailItem> {
        self.items().get(self.focus_idx).copied()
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

    fn section_start_indices(&self) -> [usize; 2] {
        let items = self.items();
        let meetups_start = items
            .iter()
            .position(|it| matches!(it, CompanyDetailItem::Meetup(_)))
            .unwrap_or(0);
        [0, meetups_start]
    }
}

pub fn is_input_active(screen: &Screen) -> bool {
    matches!(
        screen,
        Screen::CompanyDetail(st) | Screen::NewCompany(st) if st.modal.is_some()
    )
}

pub fn is_textarea_active(screen: &Screen) -> bool {
    match screen {
        Screen::CompanyDetail(st) | Screen::NewCompany(st) => matches!(
            st.modal,
            Some(CompanyModal::MultiLineText { .. })
                | Some(CompanyModal::MeetupEditor {
                    field: MeetupField::Comments,
                    ..
                })
        ),
        _ => false,
    }
}

pub fn help_entries(
    screen: &Screen,
    page_size: usize,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    let page_desc = format!("Jump {page_size} items up/down");
    match screen {
        Screen::CompanyDetail(_) => Some((
            "Company Detail & Edit View",
            vec![
                (
                    "Up / k, Down / j",
                    "Move focus between fields and meetups".to_string(),
                ),
                ("PageUp / PageDown", page_desc),
                ("Home / End", "Jump to first / last item".to_string()),
                (
                    "Tab / Shift+Tab",
                    "Jump between Metadata and Meetups sections".to_string(),
                ),
                ("Enter / e", "Edit focused field or meetup".to_string()),
                ("Ctrl+A", "Add a new meetup".to_string()),
                ("d", "Delete focused meetup (with confirmation)".to_string()),
                ("Ctrl+S", "Validate and save company YAML file".to_string()),
                ("Esc / <", "Return to Companies listing".to_string()),
                ("h", "Show / close this help window".to_string()),
            ],
        )),
        Screen::NewCompany(_) => Some((
            "New Company Form",
            vec![
                ("Up / k, Down / j", "Move focus between fields".to_string()),
                ("PageUp / PageDown", page_desc),
                ("Home / End", "Jump to first / last item".to_string()),
                (
                    "Tab / Shift+Tab",
                    "Jump between Metadata and Meetups sections".to_string(),
                ),
                ("Enter / e", "Edit focused field or meetup".to_string()),
                ("Ctrl+A", "Add a new meetup".to_string()),
                ("d", "Delete focused meetup".to_string()),
                (
                    "Ctrl+S",
                    "Validate and save the new company YAML file".to_string(),
                ),
                ("Esc", "Cancel and return to Companies listing".to_string()),
                ("h", "Show / close this help window".to_string()),
            ],
        )),
        _ => None,
    }
}

fn make_textarea(value: &str) -> Box<TextArea<'static>> {
    let lines: Vec<String> = if value.is_empty() {
        vec![String::new()]
    } else {
        value.split('\n').map(String::from).collect()
    };
    let mut ta = TextArea::new(lines);
    ta.move_cursor(CursorMove::Bottom);
    ta.move_cursor(CursorMove::End);
    Box::new(ta)
}

fn opt_string(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn leave_company_detail(
    app: &mut App,
    return_to: CompanyReturnTarget,
    created_company_filename: Option<&str>,
) {
    app.error_message = None;
    app.status_message = None;
    match return_to {
        CompanyReturnTarget::CompaniesList => {
            app.screen = Screen::CompaniesList;
            crate::tui_companies::normalize_companies_selection(app);
        }
        CompanyReturnTarget::PersonScreen(mut prev_screen) => {
            if let Some(created_fname) = created_company_filename {
                if let Screen::PersonDetail(st) | Screen::NewPerson(st) = &mut *prev_screen {
                    let snapshot = match &st.edit_modal {
                        Some(EditModal::CompanyPicker { snapshot, .. }) => snapshot.clone(),
                        _ => st.draft.clone(),
                    };
                    st.edit_modal = Some(EditModal::company_picker(
                        Some(created_fname),
                        &app.companies,
                        snapshot,
                    ));
                }
            }
            app.screen = *prev_screen;
        }
    }
}

fn save_company_screen(app: &mut App) {
    match &mut app.screen {
        Screen::CompanyDetail(st) => match save_company(&st.draft) {
            Ok(()) => {
                if let Some(idx) = st.company_idx {
                    app.companies[idx] = st.draft.clone();
                }
                let saved_name = st.draft.name.clone();
                let return_to = st.return_to.clone();
                leave_company_detail(app, return_to, None);
                app.status_message = Some(format!("Saved {saved_name}."));
            }
            Err(err) => {
                app.error_message = Some(format!("Cannot save: {err}"));
            }
        },
        Screen::NewCompany(st) => {
            if let Err(err) = validate_company_filename(&st.draft_filename) {
                app.error_message = Some(format!("{err}"));
                return;
            }
            let full_path = app.cm_path.join("companies").join(&st.draft_filename);
            if full_path.exists() {
                app.error_message = Some(format!(
                    "File '{}' already exists in companies/",
                    st.draft_filename
                ));
                return;
            }
            st.draft.filename = full_path.to_string_lossy().to_string();
            if let Err(err) = validate_company(&st.draft) {
                app.error_message = Some(format!("{err}"));
                return;
            }
            if let Err(err) = save_company(&st.draft) {
                app.error_message = Some(format!("Failed to write file: {err}"));
                return;
            }
            let created_name = st.draft.name.clone();
            let created_file = st.draft_filename.clone();
            let return_to = st.return_to.clone();
            app.companies.push(st.draft.clone());
            leave_company_detail(app, return_to, Some(&created_file));
            app.status_message = Some(format!("Created {created_file} ({created_name})."));
        }
        _ => {}
    }
}

pub fn handle_company_detail_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    let has_modal = matches!(
        &app.screen,
        Screen::CompanyDetail(st) | Screen::NewCompany(st) if st.modal.is_some()
    );
    if has_modal {
        handle_company_modal_key(app, key);
        return;
    }

    if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
        save_company_screen(app);
        return;
    }

    let focused = match &app.screen {
        Screen::CompanyDetail(st) | Screen::NewCompany(st) => st.focused_item(),
        _ => None,
    };

    let step = app.tui_config.effective_page_size();
    match key.code {
        KeyCode::Esc | KeyCode::Char('<') => match &mut app.screen {
            Screen::NewCompany(st) => {
                st.modal = Some(CompanyModal::ConfirmClose { selected: 0 });
            }
            Screen::CompanyDetail(st) => {
                let has_changes = st
                    .company_idx
                    .and_then(|idx| app.companies.get(idx))
                    .is_some_and(|orig| *orig != st.draft);
                if has_changes {
                    st.modal = Some(CompanyModal::ConfirmClose { selected: 0 });
                } else {
                    let return_to = st.return_to.clone();
                    leave_company_detail(app, return_to, None);
                }
            }
            _ => {}
        },
        KeyCode::Down | KeyCode::Char('j') => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                let len = st.items().len();
                if st.focus_idx + 1 < len {
                    st.focus_idx += 1;
                }
                st.clamp_focus();
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::PageDown => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_add(step);
                st.clamp_focus();
            }
        }
        KeyCode::PageUp => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                st.focus_idx = st.focus_idx.saturating_sub(step);
                st.clamp_focus();
            }
        }
        KeyCode::Home => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                st.focus_idx = 0;
                st.clamp_focus();
            }
        }
        KeyCode::End => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                st.focus_idx = st.items().len().saturating_sub(1);
                st.clamp_focus();
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                let [meta_start, meetups_start] = st.section_start_indices();
                st.focus_idx = if st.focus_idx < meetups_start {
                    meetups_start
                } else {
                    meta_start
                };
                st.clamp_focus();
            }
        }
        KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                let today_str = app.today.format("%Y.%m.%d").to_string();
                let index = st.draft.meetups.len();
                st.draft.meetups.push(Meetup {
                    date: today_str.clone(),
                    group: String::new(),
                    comments: None,
                });
                if let Some(pos) = st
                    .items()
                    .iter()
                    .position(|it| *it == CompanyDetailItem::Meetup(index))
                {
                    st.focus_idx = pos;
                    st.clamp_focus();
                }
                let date_cursor = today_str.chars().count();
                st.modal = Some(CompanyModal::MeetupEditor {
                    index,
                    field: MeetupField::Group,
                    date: today_str,
                    date_cursor,
                    group: String::new(),
                    group_cursor: 0,
                    comments: make_textarea(""),
                    is_new: true,
                });
            }
        }
        KeyCode::Char('d') => {
            if let Some(CompanyDetailItem::Meetup(index)) = focused {
                if let Screen::CompanyDetail(st) | Screen::NewCompany(st) = &mut app.screen {
                    st.modal = Some(CompanyModal::ConfirmDeleteMeetup { index });
                }
            }
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Some(item) = focused {
                open_company_edit_modal(app, item);
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

fn open_company_edit_modal(app: &mut App, item: CompanyDetailItem) {
    let (Screen::CompanyDetail(st) | Screen::NewCompany(st)) = &mut app.screen else {
        return;
    };
    let modal = match item {
        CompanyDetailItem::Name => {
            let v = st.draft.name.clone();
            let c = v.chars().count();
            CompanyModal::Text {
                label: "Name (required)",
                target: CompanyTextTarget::Name,
                value: v,
                cursor: c,
            }
        }
        CompanyDetailItem::Filename => {
            let v = st.draft_filename.clone();
            let c = v.chars().count();
            CompanyModal::Text {
                label: "Filename (^[a-z-]+\\.yaml$)",
                target: CompanyTextTarget::Filename,
                value: v,
                cursor: c,
            }
        }
        CompanyDetailItem::Url => {
            let v = st.draft.url.clone();
            let c = v.chars().count();
            CompanyModal::Text {
                label: "URL (required)",
                target: CompanyTextTarget::Url,
                value: v,
                cursor: c,
            }
        }
        CompanyDetailItem::Address => {
            let v = st.draft.address.clone().unwrap_or_default();
            let c = v.chars().count();
            CompanyModal::Text {
                label: "Address",
                target: CompanyTextTarget::Address,
                value: v,
                cursor: c,
            }
        }
        CompanyDetailItem::Comments => {
            let v = st.draft.comments.as_deref().unwrap_or("");
            CompanyModal::MultiLineText {
                label: "Comments",
                textarea: make_textarea(v),
            }
        }
        CompanyDetailItem::Meetup(index) => {
            let Some(m) = st.draft.meetups.get(index) else {
                return;
            };
            let date = m.date.clone();
            let date_cursor = date.chars().count();
            let group = m.group.clone();
            let group_cursor = group.chars().count();
            let comments = make_textarea(m.comments.as_deref().unwrap_or(""));
            CompanyModal::MeetupEditor {
                index,
                field: MeetupField::Group,
                date,
                date_cursor,
                group,
                group_cursor,
                comments,
                is_new: false,
            }
        }
    };
    st.modal = Some(modal);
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

fn handle_company_modal_key(app: &mut App, key: KeyEvent) {
    enum Action {
        None,
        SaveAndClose,
        DiscardAndClose(CompanyReturnTarget),
    }

    let mut action = Action::None;
    {
        let (Screen::CompanyDetail(st) | Screen::NewCompany(st)) = &mut app.screen else {
            return;
        };
        let is_new_company = st.is_new();
        let Some(modal) = &mut st.modal else {
            return;
        };

        match modal {
            CompanyModal::Text {
                target,
                value,
                cursor,
                ..
            } => match key.code {
                KeyCode::Esc => {
                    st.modal = None;
                }
                KeyCode::Enter => {
                    let trimmed = value.trim().to_string();
                    match target {
                        CompanyTextTarget::Name => {
                            if trimmed.is_empty() {
                                app.error_message = Some("Name cannot be empty.".to_string());
                                return;
                            }
                            st.draft.name = trimmed.clone();
                            if is_new_company && !st.filename_manually_edited {
                                st.draft_filename = slugify_company_filename(&trimmed);
                            }
                        }
                        CompanyTextTarget::Filename => {
                            if let Err(err) = validate_company_filename(&trimmed) {
                                app.error_message = Some(format!("{err}"));
                                return;
                            }
                            st.draft_filename = trimmed;
                            st.filename_manually_edited = true;
                        }
                        CompanyTextTarget::Url => {
                            if trimmed.is_empty() {
                                app.error_message = Some("URL cannot be empty.".to_string());
                                return;
                            }
                            st.draft.url = trimmed;
                        }
                        CompanyTextTarget::Address => {
                            st.draft.address = opt_string(value);
                        }
                        CompanyTextTarget::Comments => {
                            st.draft.comments = opt_string(value);
                        }
                    }
                    st.modal = None;
                }
                _ => handle_text_edit_key(value, cursor, key),
            },
            CompanyModal::MultiLineText { textarea, .. } => match key.code {
                KeyCode::Esc => {
                    st.modal = None;
                }
                KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    let val = textarea.lines().join("\n");
                    st.draft.comments = opt_string(&val);
                    st.modal = None;
                }
                _ => {
                    textarea_input_with_clipboard(textarea, key, &mut app.clipboard);
                }
            },
            CompanyModal::MeetupEditor {
                index,
                field,
                date,
                date_cursor,
                group,
                group_cursor,
                comments,
                is_new,
            } => match key.code {
                KeyCode::Esc => {
                    if *is_new && *index < st.draft.meetups.len() {
                        st.draft.meetups.remove(*index);
                        st.clamp_focus();
                    }
                    st.modal = None;
                }
                KeyCode::Tab => {
                    *field = match field {
                        MeetupField::Date => MeetupField::Group,
                        MeetupField::Group => MeetupField::Comments,
                        MeetupField::Comments => MeetupField::Date,
                    };
                }
                KeyCode::BackTab => {
                    *field = match field {
                        MeetupField::Date => MeetupField::Comments,
                        MeetupField::Group => MeetupField::Date,
                        MeetupField::Comments => MeetupField::Group,
                    };
                }
                KeyCode::Down if *field != MeetupField::Comments => {
                    *field = match field {
                        MeetupField::Date => MeetupField::Group,
                        MeetupField::Group => MeetupField::Comments,
                        MeetupField::Comments => MeetupField::Comments,
                    };
                }
                KeyCode::Up if *field != MeetupField::Comments => {
                    *field = match field {
                        MeetupField::Date => MeetupField::Comments,
                        MeetupField::Group => MeetupField::Date,
                        MeetupField::Comments => MeetupField::Comments,
                    };
                }
                KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    let d = date.trim().to_string();
                    let g = group.trim().to_string();
                    if d.is_empty() {
                        app.error_message = Some("Meetup date cannot be empty.".to_string());
                        return;
                    }
                    if g.is_empty() {
                        app.error_message = Some("Meetup group cannot be empty.".to_string());
                        return;
                    }
                    if let Some(m) = st.draft.meetups.get_mut(*index) {
                        m.date = d;
                        m.group = g;
                        m.comments = opt_string(&comments.lines().join("\n"));
                    }
                    st.modal = None;
                }
                KeyCode::Enter if *field != MeetupField::Comments => {
                    let d = date.trim().to_string();
                    let g = group.trim().to_string();
                    if d.is_empty() {
                        app.error_message = Some("Meetup date cannot be empty.".to_string());
                        return;
                    }
                    if g.is_empty() {
                        app.error_message = Some("Meetup group cannot be empty.".to_string());
                        return;
                    }
                    if let Some(m) = st.draft.meetups.get_mut(*index) {
                        m.date = d;
                        m.group = g;
                        m.comments = opt_string(&comments.lines().join("\n"));
                    }
                    st.modal = None;
                }
                _ => match field {
                    MeetupField::Date => handle_text_edit_key(date, date_cursor, key),
                    MeetupField::Group => handle_text_edit_key(group, group_cursor, key),
                    MeetupField::Comments => {
                        textarea_input_with_clipboard(comments, key, &mut app.clipboard);
                    }
                },
            },
            CompanyModal::ConfirmDeleteMeetup { index } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    let idx = *index;
                    if idx < st.draft.meetups.len() {
                        st.draft.meetups.remove(idx);
                    }
                    st.modal = None;
                    st.clamp_focus();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    st.modal = None;
                }
                _ => {}
            },
            CompanyModal::ConfirmClose { selected } => match key.code {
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
                    let rt = st.return_to.clone();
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
                        let rt = st.return_to.clone();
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
        Action::SaveAndClose => save_company_screen(app),
        Action::DiscardAndClose(rt) => leave_company_detail(app, rt, None),
    }
}

pub fn draw_company_detail(app: &App, frame: &mut Frame, st: &CompanyDetailState, is_new: bool) {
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
        format!(" New Company — companies/{} ", st.draft_filename)
    } else {
        format!(" {} — {} ", st.draft.name, st.draft.filename)
    };
    let mode_label = if st.modal.is_some() { "EDIT" } else { "VIEW" };
    let header = Paragraph::new(format!("Mode: {mode_label}"))
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(header, chunks[0]);

    let inner_width = chunks[1].width.saturating_sub(2) as usize;
    let list_items: Vec<ListItem> = st
        .items()
        .iter()
        .map(|item| build_company_list_item(st, *item, inner_width))
        .collect();

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Company Details "),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );
    let mut ls = st.list_state.clone();
    frame.render_stateful_widget(list, chunks[1], &mut ls);

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if is_new {
        Line::from(
            "↑/↓: Navigate | Tab: Section | Enter/e: Edit | Ctrl+A: Add Meetup | Ctrl+S: Save New | h: Help | Esc: Cancel",
        )
    } else {
        Line::from(
            "↑/↓: Navigate | Tab: Section | Enter/e: Edit | Ctrl+A: Add Meetup | d: Delete Meetup | Ctrl+S: Save | h: Help | Esc: Back",
        )
    };
    frame.render_widget(
        Paragraph::new(footer_line).wrap(Wrap { trim: true }),
        chunks[2],
    );

    if let Some(modal) = &st.modal {
        draw_company_modal(frame, modal, area);
    }
}

fn indented_lines(
    first_prefix: &str,
    cont_indent: &str,
    text: &str,
    inner_width: usize,
) -> ListItem<'static> {
    let col_width = first_prefix.chars().count();
    let avail = inner_width.saturating_sub(col_width).max(1);
    let wrapped = wrap_text_lines(text, avail);
    let lines: Vec<Line<'static>> = wrapped
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let pfx = if i == 0 { first_prefix } else { cont_indent };
            Line::from(format!("{pfx}{line}"))
        })
        .collect();
    ListItem::new(lines)
}

fn build_company_list_item(
    st: &CompanyDetailState,
    item: CompanyDetailItem,
    inner_width: usize,
) -> ListItem<'static> {
    let c = &st.draft;
    match item {
        CompanyDetailItem::Name => ListItem::new(format!("Name*     : {}", c.name)),
        CompanyDetailItem::Filename => ListItem::new(format!("Filename* : {}", st.draft_filename)),
        CompanyDetailItem::Url => ListItem::new(format!("URL*      : {}", c.url)),
        CompanyDetailItem::Address => ListItem::new(format!(
            "Address   : {}",
            c.address.as_deref().unwrap_or("")
        )),
        CompanyDetailItem::Comments => {
            let prefix = "Comments  : ";
            let indent = " ".repeat(prefix.chars().count());
            indented_lines(
                prefix,
                &indent,
                c.comments.as_deref().unwrap_or(""),
                inner_width,
            )
        }
        CompanyDetailItem::Meetup(idx) => {
            let m = &c.meetups[idx];
            let mut lines = vec![Line::from(format!("  [MEETUP] {} — {}", m.date, m.group))];
            if let Some(cmt) = m.comments.as_deref() {
                if !cmt.is_empty() {
                    let indent = "           ";
                    let avail = inner_width.saturating_sub(indent.chars().count()).max(1);
                    for line in wrap_text_lines(cmt, avail) {
                        lines.push(Line::from(format!("{indent}{line}")));
                    }
                }
            }
            ListItem::new(lines)
        }
    }
}

fn draw_company_modal(frame: &mut Frame, modal: &CompanyModal, area: Rect) {
    let popup = centered_rect(68, 44, area);
    frame.render_widget(Clear, popup);

    match modal {
        CompanyModal::Text {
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
                    "Enter: Save | Esc: Cancel",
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
        CompanyModal::MultiLineText { label, textarea } => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(3), Constraint::Length(1)])
                .split(popup);
            let mut ta = (**textarea).clone();
            ta.set_block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" Edit {label} "))
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(&ta, chunks[0]);
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    "Enter: Newline | ↑/↓/←/→: Move | Ctrl+S: Save | Esc: Cancel",
                    Style::default().fg(Color::DarkGray),
                ))),
                chunks[1],
            );
        }
        CompanyModal::MeetupEditor {
            field,
            date,
            date_cursor,
            group,
            group_cursor,
            comments,
            ..
        } => {
            let date_disp = if *field == MeetupField::Date {
                insert_cursor_marker(date, *date_cursor)
            } else {
                date.clone()
            };
            let group_disp = if *field == MeetupField::Group {
                insert_cursor_marker(group, *group_cursor)
            } else {
                group.clone()
            };
            let field_style = |f: MeetupField| {
                if *field == f {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                }
            };
            let outer_block = Block::default()
                .borders(Borders::ALL)
                .title(" Edit Meetup ")
                .border_style(Style::default().fg(Color::Yellow));
            let inner = outer_block.inner(popup);
            frame.render_widget(outer_block, popup);

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(2),
                    Constraint::Min(3),
                    Constraint::Length(1),
                ])
                .split(inner);

            frame.render_widget(
                Paragraph::new(vec![
                    Line::from(Span::styled(
                        format!("Date*     : {date_disp}"),
                        field_style(MeetupField::Date),
                    )),
                    Line::from(Span::styled(
                        format!("Group*    : {group_disp}"),
                        field_style(MeetupField::Group),
                    )),
                ]),
                chunks[0],
            );

            let mut ta = (**comments).clone();
            let cmt_border_style = if *field == MeetupField::Comments {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            ta.set_block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Comments")
                    .border_style(cmt_border_style),
            );
            frame.render_widget(&ta, chunks[1]);

            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    "Tab: Next | Enter (Comments): Newline | Ctrl+S: Save | Esc: Cancel",
                    Style::default().fg(Color::DarkGray),
                ))),
                chunks[2],
            );
        }
        CompanyModal::ConfirmDeleteMeetup { index } => {
            let p = Paragraph::new(vec![
                Line::from(format!("Delete meetup #{}?", index + 1)),
                Line::from(""),
                Line::from(Span::styled(
                    "y / Enter: Delete | n / Esc: Cancel",
                    Style::default().fg(Color::DarkGray),
                )),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Confirm Delete Meetup ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
        CompanyModal::ConfirmClose { selected } => {
            let opts = [
                ("s", "Save before closing"),
                ("Esc", "Keep editing"),
                ("f", "Forget about it"),
            ];
            let mut lines = vec![
                Line::from("Company has unsaved changes. What would you like to do?"),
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
                        .title(" Unsaved Company ")
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
    }
}
