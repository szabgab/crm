use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState, Wrap,
};
use ratatui::Frame;

use crate::events::{
    person_filename, save_organized_event, slugify_event_filename, speaker_display_name,
    validate_event_filename, validate_organized_event, EventTask, EventTasksConfig, OrganizedEvent,
};
use crate::tui::{
    apply_text_edit_key_with_clipboard, centered_rect, insert_char_at, paste_text_at_cursor,
    search_matches, table_normalize, table_page_down, table_page_up, table_select_first,
    table_select_last, table_select_next, table_select_prev, App, Screen,
};
use crate::Person;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventDetailItem {
    Title,
    Filename,
    Date,
    Speakers,
    Url,
    Permalink,
    Notes,
    TaskHeader(usize),
    TaskStep(usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventTextTarget {
    Filename,
    Title,
    Date,
    Url,
    Permalink,
    Notes,
}

#[derive(Debug, Clone)]
pub enum EventEditModal {
    Text {
        label: &'static str,
        target: EventTextTarget,
        buffer: String,
        cursor: usize,
        multiline: bool,
        snapshot: OrganizedEvent,
        filename_snapshot: String,
    },
    Speakers {
        options: Vec<(String, String)>,
        chosen: Vec<bool>,
        filter: String,
        cursor: usize,
        snapshot: OrganizedEvent,
    },
    ConfirmClose {
        title: &'static str,
        message: &'static str,
        selected: usize,
        resume_notes: Option<(String, usize, OrganizedEvent)>,
    },
}

#[derive(Debug, Clone)]
pub struct EventDetailState {
    pub event_idx: Option<usize>,
    pub draft: OrganizedEvent,
    pub draft_filename: String,
    pub filename_manually_edited: bool,
    pub focus_idx: usize,
    pub list_state: ListState,
    pub edit_modal: Option<EventEditModal>,
}

impl EventDetailState {
    pub fn for_existing(event_idx: usize, event: OrganizedEvent) -> Self {
        let draft_filename = Path::new(&event.filename)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            event_idx: Some(event_idx),
            draft: event,
            draft_filename,
            filename_manually_edited: true,
            focus_idx: 0,
            list_state,
            edit_modal: None,
        }
    }

    pub fn for_new(cm_path: &Path) -> Self {
        let event = OrganizedEvent {
            filename: cm_path.join("events").to_string_lossy().to_string(),
            title: String::new(),
            date: None,
            speakers: Vec::new(),
            url: None,
            permalink: None,
            notes: None,
            done_tasks: Vec::new(),
        };
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            event_idx: None,
            draft: event,
            draft_filename: String::new(),
            filename_manually_edited: false,
            focus_idx: 0,
            list_state,
            edit_modal: None,
        }
    }

    pub fn is_new(&self) -> bool {
        self.event_idx.is_none()
    }

    pub fn items(&self, tasks: &[EventTask]) -> Vec<EventDetailItem> {
        let mut items = vec![EventDetailItem::Title];
        if self.is_new() {
            items.push(EventDetailItem::Filename);
        }
        items.extend_from_slice(&[
            EventDetailItem::Date,
            EventDetailItem::Speakers,
            EventDetailItem::Url,
            EventDetailItem::Permalink,
            EventDetailItem::Notes,
        ]);
        for (task_idx, task) in tasks.iter().enumerate() {
            items.push(EventDetailItem::TaskHeader(task_idx));
            for step_idx in 0..task.steps.len() {
                items.push(EventDetailItem::TaskStep(task_idx, step_idx));
            }
        }
        items
    }

    pub fn clamp_focus(&mut self, tasks: &[EventTask]) {
        let len = self.items(tasks).len();
        self.focus_idx = self.focus_idx.min(len - 1);
        self.list_state.select(Some(self.focus_idx));
    }

    fn move_focus(&mut self, delta: isize, tasks: &[EventTask]) {
        let items = self.items(tasks);
        let len = items.len();
        let mut next = (self.focus_idx as isize + delta).clamp(0, (len - 1) as isize) as usize;
        if matches!(items[next], EventDetailItem::TaskHeader(_)) {
            let dir: isize = if delta >= 0 { 1 } else { -1 };
            next = find_non_header(&items, next as isize, dir)
                .or_else(|| find_non_header(&items, next as isize - dir, -dir))
                .unwrap_or(next);
        }
        self.focus_idx = next;
        self.list_state.select(Some(next));
    }

    fn jump_section(&mut self, forward: bool, tasks: &[EventTask]) {
        let items = self.items(tasks);
        let Some(tasks_start) = items
            .iter()
            .position(|it| matches!(it, EventDetailItem::TaskStep(_, _)))
        else {
            return;
        };
        let next = if forward {
            if self.focus_idx < tasks_start {
                tasks_start
            } else {
                0
            }
        } else if self.focus_idx >= tasks_start {
            0
        } else {
            tasks_start
        };
        self.focus_idx = next;
        self.list_state.select(Some(next));
    }
}

fn find_non_header(items: &[EventDetailItem], mut idx: isize, step: isize) -> Option<usize> {
    while idx >= 0 && (idx as usize) < items.len() {
        if !matches!(items[idx as usize], EventDetailItem::TaskHeader(_)) {
            return Some(idx as usize);
        }
        idx += step;
    }
    None
}

pub fn sorted_event_indices(events: &[OrganizedEvent]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..events.len()).collect();
    indices.sort_by(|&a, &b| {
        let ea = &events[a];
        let eb = &events[b];
        ea.date
            .as_deref()
            .unwrap_or("")
            .cmp(eb.date.as_deref().unwrap_or(""))
            .then_with(|| ea.title.cmp(&eb.title))
    });
    indices
}

pub fn normalize_events_selection(app: &mut App) {
    table_normalize(&mut app.events_table_state, app.events.len());
}

pub fn is_input_active(screen: &Screen) -> bool {
    match screen {
        Screen::EventDetail(st) | Screen::NewEvent(st) => st.edit_modal.is_some(),
        _ => false,
    }
}

pub fn is_text_edit_active(screen: &Screen) -> bool {
    match screen {
        Screen::EventDetail(st) | Screen::NewEvent(st) => {
            matches!(st.edit_modal, Some(EventEditModal::Text { .. }))
        }
        _ => false,
    }
}

pub fn handle_event_paste(screen: &mut Screen, text: &str) {
    let (Screen::EventDetail(st) | Screen::NewEvent(st)) = screen else {
        return;
    };
    if let Some(EventEditModal::Text {
        buffer,
        cursor,
        multiline,
        ..
    }) = &mut st.edit_modal
    {
        paste_text_at_cursor(buffer, cursor, text, *multiline);
    }
}

const EVENTS_KEYS_MD: &str = include_str!("../spec/tui-events-keys.md");
const EVENT_DETAIL_KEYS_MD: &str = include_str!("../spec/tui-event-detail-keys.md");

pub fn help_entries(
    screen: &Screen,
    page_size: usize,
) -> Option<(&'static str, Vec<(&'static str, String)>)> {
    match screen {
        Screen::EventsList => Some(crate::tui::parse_help_entries_md(EVENTS_KEYS_MD, page_size)),
        Screen::EventDetail(_) | Screen::NewEvent(_) => Some(crate::tui::parse_help_entries_md(
            EVENT_DETAIL_KEYS_MD,
            page_size,
        )),
        _ => None,
    }
}

pub fn handle_events_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    let len = app.events.len();
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Tab => {
            app.cycle_list(true);
        }
        KeyCode::BackTab => {
            app.cycle_list(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            table_select_next(&mut app.events_table_state, len);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            table_select_prev(&mut app.events_table_state, len);
        }
        KeyCode::PageDown => {
            table_page_down(
                &mut app.events_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::PageUp => {
            table_page_up(
                &mut app.events_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::Home => {
            table_select_first(&mut app.events_table_state, len);
        }
        KeyCode::End => {
            table_select_last(&mut app.events_table_state, len);
        }
        KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.status_message = None;
            let st = EventDetailState::for_new(&app.cm_path);
            app.screen = Screen::NewEvent(Box::new(st));
        }
        KeyCode::Enter => {
            let indices = sorted_event_indices(&app.events);
            if let Some(selected) = app.events_table_state.selected() {
                if let Some(&event_idx) = indices.get(selected) {
                    let event = app.events[event_idx].clone();
                    let st = EventDetailState::for_existing(event_idx, event);
                    app.status_message = None;
                    app.screen = Screen::EventDetail(Box::new(st));
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn handle_event_detail_key(app: &mut App, key: KeyEvent) {
    let is_modal_open = match &app.screen {
        Screen::EventDetail(st) | Screen::NewEvent(st) => st.edit_modal.is_some(),
        _ => false,
    };
    if is_modal_open {
        handle_event_modal_key(app, key);
        return;
    }

    let tasks = app.event_tasks_config.tasks.clone();
    let page_step = app.tui_config.effective_page_size() as isize;
    let mut should_exit_to_list = false;
    let mut should_prompt_close = false;
    let mut should_save_new = false;
    let mut toggled_existing = false;

    match &mut app.screen {
        Screen::EventDetail(st) | Screen::NewEvent(st) => {
            let is_new = st.is_new();
            let items = st.items(&tasks);
            match key.code {
                KeyCode::Down | KeyCode::Char('j') => st.move_focus(1, &tasks),
                KeyCode::Up | KeyCode::Char('k') => st.move_focus(-1, &tasks),
                KeyCode::PageDown => st.move_focus(page_step, &tasks),
                KeyCode::PageUp => st.move_focus(-page_step, &tasks),
                KeyCode::Home => {
                    st.focus_idx = 0;
                    st.clamp_focus(&tasks);
                }
                KeyCode::End => st.move_focus(items.len() as isize, &tasks),
                KeyCode::Tab => st.jump_section(true, &tasks),
                KeyCode::BackTab => st.jump_section(false, &tasks),
                KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if is_new {
                        should_save_new = true;
                    } else {
                        toggled_existing = true;
                    }
                }
                KeyCode::Esc => {
                    if is_new {
                        let dirty = !st.draft.title.is_empty()
                            || !st.draft_filename.is_empty()
                            || st.draft.date.is_some()
                            || !st.draft.speakers.is_empty()
                            || st.draft.url.is_some()
                            || st.draft.permalink.is_some()
                            || st.draft.notes.is_some()
                            || !st.draft.done_tasks.is_empty();
                        if dirty {
                            should_prompt_close = true;
                        } else {
                            should_exit_to_list = true;
                        }
                    } else {
                        should_exit_to_list = true;
                    }
                }
                KeyCode::Char(' ') => {
                    if let Some(EventDetailItem::TaskStep(task_idx, step_idx)) =
                        items.get(st.focus_idx).copied()
                    {
                        if let Some(step_name) =
                            tasks.get(task_idx).and_then(|t| t.steps.get(step_idx))
                        {
                            toggle_done_task(&mut st.draft, step_name);
                            if !is_new {
                                toggled_existing = true;
                            }
                        }
                    } else {
                        app.show_unknown_key_error(key);
                        return;
                    }
                }
                KeyCode::Enter | KeyCode::Char('e') => {
                    if let Some(item) = items.get(st.focus_idx).copied() {
                        match item {
                            EventDetailItem::TaskHeader(_) => {}
                            EventDetailItem::TaskStep(task_idx, step_idx) => {
                                if let Some(step_name) =
                                    tasks.get(task_idx).and_then(|t| t.steps.get(step_idx))
                                {
                                    toggle_done_task(&mut st.draft, step_name);
                                    if !is_new {
                                        toggled_existing = true;
                                    }
                                }
                            }
                            _ => {
                                open_event_edit_modal(st, item, &app.people);
                            }
                        }
                    }
                }
                _ => {
                    app.show_unknown_key_error(key);
                    return;
                }
            }
        }
        _ => return,
    }

    if should_prompt_close {
        if let Screen::NewEvent(st) = &mut app.screen {
            st.edit_modal = Some(EventEditModal::ConfirmClose {
                title: " Unsaved New Event ",
                message: "New event has not been saved yet. What would you like to do?",
                selected: 0,
                resume_notes: None,
            });
        }
        return;
    }

    if should_exit_to_list {
        app.screen = Screen::EventsList;
        normalize_events_selection(app);
        return;
    }

    if should_save_new {
        save_new_event(app);
        return;
    }

    if toggled_existing {
        persist_existing_event(app);
    }
}

fn toggle_done_task(event: &mut OrganizedEvent, task_name: &str) {
    if let Some(pos) = event.done_tasks.iter().position(|t| t == task_name) {
        event.done_tasks.remove(pos);
    } else {
        event.done_tasks.push(task_name.to_string());
    }
}

fn open_event_edit_modal(
    st: &mut EventDetailState,
    item: EventDetailItem,
    people: &[crate::Person],
) {
    let snapshot = st.draft.clone();
    let filename_snapshot = st.draft_filename.clone();
    let make_text = |label: &'static str, target: EventTextTarget, buf: String, multiline: bool| {
        let cursor = buf.chars().count();
        EventEditModal::Text {
            label,
            target,
            buffer: buf,
            cursor,
            multiline,
            snapshot: snapshot.clone(),
            filename_snapshot: filename_snapshot.clone(),
        }
    };
    let modal = match item {
        EventDetailItem::Title => make_text(
            "Title (required)",
            EventTextTarget::Title,
            st.draft.title.clone(),
            false,
        ),
        EventDetailItem::Filename => make_text(
            "Filename (.yaml)",
            EventTextTarget::Filename,
            st.draft_filename.clone(),
            false,
        ),
        EventDetailItem::Date => make_text(
            "Date (YYYY.MM.DD)",
            EventTextTarget::Date,
            st.draft.date.clone().unwrap_or_default(),
            false,
        ),
        EventDetailItem::Url => make_text(
            "URL",
            EventTextTarget::Url,
            st.draft.url.clone().unwrap_or_default(),
            false,
        ),
        EventDetailItem::Permalink => make_text(
            "Permalink",
            EventTextTarget::Permalink,
            st.draft.permalink.clone().unwrap_or_default(),
            false,
        ),
        EventDetailItem::Notes => make_text(
            "Notes",
            EventTextTarget::Notes,
            st.draft.notes.clone().unwrap_or_default(),
            true,
        ),
        EventDetailItem::Speakers => {
            let mut options: Vec<(String, String)> = people
                .iter()
                .map(|p| (person_filename(p), p.name.clone()))
                .collect();
            options.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
            let chosen = options
                .iter()
                .map(|(fname, _)| st.draft.speakers.contains(fname))
                .collect();
            EventEditModal::Speakers {
                options,
                chosen,
                filter: String::new(),
                cursor: 0,
                snapshot,
            }
        }
        EventDetailItem::TaskHeader(_) | EventDetailItem::TaskStep(_, _) => return,
    };
    st.edit_modal = Some(modal);
}

enum EventModalAction {
    None,
    SaveText(EventTextTarget, String, OrganizedEvent, String),
    SaveSpeakers(Vec<String>, OrganizedEvent),
    PromptConfirmNotes(String, usize, OrganizedEvent),
    Revert(OrganizedEvent, Option<String>),
    ConfirmChoice(usize, Option<(String, usize, OrganizedEvent)>),
}

fn handle_event_modal_key(app: &mut App, key: KeyEvent) {
    let action = dispatch_event_modal_key(app, key);
    apply_event_modal_action(app, action);
}

fn dispatch_event_modal_key(app: &mut App, key: KeyEvent) -> EventModalAction {
    let step = app.tui_config.effective_page_size();
    let clipboard = &mut app.clipboard;
    let (Screen::EventDetail(st) | Screen::NewEvent(st)) = &mut app.screen else {
        return EventModalAction::None;
    };
    let Some(modal) = &mut st.edit_modal else {
        return EventModalAction::None;
    };
    match modal {
        EventEditModal::Text {
            target,
            buffer,
            cursor,
            multiline,
            snapshot,
            filename_snapshot,
            ..
        } => handle_event_text_modal_key(
            *target,
            buffer,
            cursor,
            *multiline,
            snapshot,
            filename_snapshot,
            key,
            clipboard,
        ),
        EventEditModal::Speakers {
            options,
            chosen,
            filter,
            cursor,
            snapshot,
        } => handle_event_speakers_modal_key(options, chosen, filter, cursor, snapshot, key, step),
        EventEditModal::ConfirmClose {
            selected,
            resume_notes,
            ..
        } => handle_event_confirm_close_key(selected, resume_notes, key),
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_event_text_modal_key(
    target: EventTextTarget,
    buffer: &mut String,
    cursor: &mut usize,
    multiline: bool,
    snapshot: &OrganizedEvent,
    filename_snapshot: &str,
    key: KeyEvent,
    clipboard: &mut String,
) -> EventModalAction {
    match key.code {
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            EventModalAction::SaveText(
                target,
                buffer.clone(),
                snapshot.clone(),
                filename_snapshot.to_string(),
            )
        }
        KeyCode::Enter if multiline => {
            insert_char_at(buffer, *cursor, '\n');
            *cursor += 1;
            EventModalAction::None
        }
        KeyCode::Enter => EventModalAction::SaveText(
            target,
            buffer.clone(),
            snapshot.clone(),
            filename_snapshot.to_string(),
        ),
        KeyCode::Esc => {
            if multiline && *buffer != snapshot.notes.clone().unwrap_or_default() {
                EventModalAction::PromptConfirmNotes(buffer.clone(), *cursor, snapshot.clone())
            } else {
                EventModalAction::Revert(snapshot.clone(), Some(filename_snapshot.to_string()))
            }
        }
        _ => {
            apply_text_edit_key_with_clipboard(buffer, cursor, key, clipboard, multiline);
            EventModalAction::None
        }
    }
}

fn handle_event_speakers_modal_key(
    options: &[(String, String)],
    chosen: &mut [bool],
    filter: &mut String,
    cursor: &mut usize,
    snapshot: &OrganizedEvent,
    key: KeyEvent,
    step: usize,
) -> EventModalAction {
    let filtered = filtered_speaker_indices(options, filter);
    match key.code {
        KeyCode::Down if !filtered.is_empty() && *cursor + 1 < filtered.len() => *cursor += 1,
        KeyCode::Up => *cursor = cursor.saturating_sub(1),
        KeyCode::PageUp => *cursor = cursor.saturating_sub(step),
        KeyCode::PageDown if !filtered.is_empty() => {
            *cursor = (*cursor + step).min(filtered.len() - 1);
        }
        KeyCode::Home => *cursor = 0,
        KeyCode::End => *cursor = filtered.len().saturating_sub(1),
        KeyCode::Char(' ') => {
            if let Some(&opt_idx) = filtered.get(*cursor) {
                if let Some(val) = chosen.get_mut(opt_idx) {
                    *val = !*val;
                }
            }
        }
        KeyCode::Backspace => {
            filter.pop();
            let new_len = filtered_speaker_indices(options, filter).len();
            *cursor = (*cursor).min(new_len.saturating_sub(1));
        }
        KeyCode::Char(c) => {
            filter.push(c);
            *cursor = 0;
        }
        KeyCode::Enter | KeyCode::Esc => {
            let selected = options
                .iter()
                .zip(chosen.iter())
                .filter(|&(_, &on)| on)
                .map(|((fname, _), _)| fname.clone())
                .collect();
            return EventModalAction::SaveSpeakers(selected, snapshot.clone());
        }
        _ => {}
    }
    EventModalAction::None
}

fn handle_event_confirm_close_key(
    selected: &mut usize,
    resume_notes: &Option<(String, usize, OrganizedEvent)>,
    key: KeyEvent,
) -> EventModalAction {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            *selected = selected.saturating_sub(1);
            EventModalAction::None
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if *selected < 2 {
                *selected += 1;
            }
            EventModalAction::None
        }
        KeyCode::Char('s') => EventModalAction::ConfirmChoice(0, resume_notes.clone()),
        KeyCode::Esc => EventModalAction::ConfirmChoice(1, resume_notes.clone()),
        KeyCode::Char('f') => EventModalAction::ConfirmChoice(2, resume_notes.clone()),
        KeyCode::Enter => EventModalAction::ConfirmChoice(*selected, resume_notes.clone()),
        _ => EventModalAction::None,
    }
}

fn commit_event_modal_change(app: &mut App, snap: OrganizedEvent, filename_snap: Option<String>) {
    let is_new = matches!(app.screen, Screen::NewEvent(_));
    if is_new {
        if let Screen::NewEvent(st) = &mut app.screen {
            st.edit_modal = None;
        }
    } else if persist_existing_event(app) {
        if let Screen::EventDetail(st) = &mut app.screen {
            st.edit_modal = None;
        }
    } else if let Screen::EventDetail(st) = &mut app.screen {
        st.draft = snap;
        if let Some(f) = filename_snap {
            st.draft_filename = f;
        }
    }
}

fn apply_event_modal_action(app: &mut App, action: EventModalAction) {
    match action {
        EventModalAction::None => {}
        EventModalAction::PromptConfirmNotes(buf, cur, snap) => {
            if let Screen::EventDetail(st) | Screen::NewEvent(st) = &mut app.screen {
                st.edit_modal = Some(EventEditModal::ConfirmClose {
                    title: " Unsaved Notes ",
                    message: "Notes have unsaved changes. What would you like to do?",
                    selected: 0,
                    resume_notes: Some((buf, cur, snap)),
                });
            }
        }
        EventModalAction::Revert(snap, filename_snap) => {
            if let Screen::EventDetail(st) | Screen::NewEvent(st) = &mut app.screen {
                st.draft = snap;
                if let Some(f) = filename_snap {
                    st.draft_filename = f;
                }
                st.edit_modal = None;
            }
        }
        EventModalAction::SaveText(target, value, snap, filename_snap) => {
            let (Screen::EventDetail(st) | Screen::NewEvent(st)) = &mut app.screen else {
                return;
            };
            apply_event_text_target(
                &mut st.draft,
                &mut st.draft_filename,
                &mut st.filename_manually_edited,
                target,
                &value,
            );
            if st.is_new() && target == EventTextTarget::Filename {
                if let Err(err) = validate_event_filename(&st.draft_filename) {
                    st.draft_filename = filename_snap;
                    app.error_message = Some(format!("{err}"));
                    return;
                }
            }
            commit_event_modal_change(app, snap, Some(filename_snap));
        }
        EventModalAction::SaveSpeakers(speakers, snap) => {
            let (Screen::EventDetail(st) | Screen::NewEvent(st)) = &mut app.screen else {
                return;
            };
            st.draft.speakers = speakers;
            commit_event_modal_change(app, snap, None);
        }
        EventModalAction::ConfirmChoice(choice, resume_notes) => {
            handle_event_confirm_choice(app, choice, resume_notes);
        }
    }
}

fn handle_event_confirm_choice(
    app: &mut App,
    choice: usize,
    resume_notes: Option<(String, usize, OrganizedEvent)>,
) {
    let Some((buf, cur, snap)) = resume_notes else {
        match choice {
            0 => {
                if let Screen::NewEvent(st) = &mut app.screen {
                    st.edit_modal = None;
                }
                save_new_event(app);
            }
            1 => {
                if let Screen::NewEvent(st) = &mut app.screen {
                    st.edit_modal = None;
                }
            }
            _ => {
                app.screen = Screen::EventsList;
                normalize_events_selection(app);
            }
        }
        return;
    };

    match choice {
        0 => {
            let (Screen::EventDetail(st) | Screen::NewEvent(st)) = &mut app.screen else {
                return;
            };
            apply_event_text_target(
                &mut st.draft,
                &mut st.draft_filename,
                &mut st.filename_manually_edited,
                EventTextTarget::Notes,
                &buf,
            );
            commit_event_modal_change(app, snap, None);
        }
        1 => {
            if let Screen::EventDetail(st) | Screen::NewEvent(st) = &mut app.screen {
                let fsnap = st.draft_filename.clone();
                st.edit_modal = Some(EventEditModal::Text {
                    label: "Notes",
                    target: EventTextTarget::Notes,
                    buffer: buf,
                    cursor: cur,
                    multiline: true,
                    snapshot: snap,
                    filename_snapshot: fsnap,
                });
            }
        }
        _ => {
            if let Screen::EventDetail(st) | Screen::NewEvent(st) = &mut app.screen {
                st.draft = snap;
                st.edit_modal = None;
            }
        }
    }
}

fn apply_event_text_target(
    event: &mut OrganizedEvent,
    draft_filename: &mut String,
    filename_manually_edited: &mut bool,
    target: EventTextTarget,
    value: &str,
) {
    let opt = |s: &str| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    };
    match target {
        EventTextTarget::Filename => {
            *draft_filename = value.trim().to_string();
            *filename_manually_edited = true;
        }
        EventTextTarget::Title => {
            event.title = value.trim().to_string();
            if !*filename_manually_edited {
                *draft_filename = slugify_event_filename(&event.title);
            }
        }
        EventTextTarget::Date => event.date = opt(value),
        EventTextTarget::Url => event.url = opt(value),
        EventTextTarget::Permalink => event.permalink = opt(value),
        EventTextTarget::Notes => {
            event.notes = if value.trim().is_empty() {
                None
            } else {
                Some(value.to_string())
            };
        }
    }
}

fn persist_existing_event(app: &mut App) -> bool {
    persist_existing_event_with(app, save_organized_event)
}

fn persist_existing_event_with<F>(app: &mut App, mut write_event: F) -> bool
where
    F: FnMut(&OrganizedEvent, &[Person], &EventTasksConfig) -> anyhow::Result<()>,
{
    let (event_idx, updated) = match &app.screen {
        Screen::EventDetail(st) => {
            let Some(idx) = st.event_idx else {
                return false;
            };
            (idx, st.draft.clone())
        }
        _ => return false,
    };
    if let Err(err) = write_event(&updated, &app.people, &app.event_tasks_config) {
        app.error_message = Some(format!("Failed to save event: {err}"));
        return false;
    }
    app.events[event_idx] = updated;
    app.error_message = None;
    app.status_message = Some("Saved event changes to YAML.".to_string());
    true
}

fn save_new_event(app: &mut App) {
    save_new_event_with(app, save_organized_event);
}

fn save_new_event_with<F>(app: &mut App, mut write_event: F)
where
    F: FnMut(&OrganizedEvent, &[Person], &EventTasksConfig) -> anyhow::Result<()>,
{
    let (mut draft, draft_filename) = match &app.screen {
        Screen::NewEvent(st) => (st.draft.clone(), st.draft_filename.clone()),
        _ => return,
    };
    if let Err(err) = validate_event_filename(&draft_filename) {
        app.error_message = Some(format!("{err}"));
        return;
    }
    let full_path = app.cm_path.join("events").join(&draft_filename);
    if full_path.exists() {
        app.error_message = Some(format!(
            "Event file '{}' already exists.",
            full_path.display()
        ));
        return;
    }
    draft.filename = full_path.to_string_lossy().to_string();
    if let Err(err) = validate_organized_event(&draft, &app.people, &app.event_tasks_config) {
        app.error_message = Some(format!("{err}"));
        return;
    }
    if let Err(err) = write_event(&draft, &app.people, &app.event_tasks_config) {
        app.error_message = Some(format!("Failed to save new event: {err}"));
        return;
    }
    app.events.push(draft.clone());
    let new_idx = app.events.len() - 1;
    let st = EventDetailState::for_existing(new_idx, draft);
    app.screen = Screen::EventDetail(Box::new(st));
    app.error_message = None;
    app.status_message = Some(format!("Created {}.", full_path.display()));
}

pub fn draw_events_list(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let indices = sorted_event_indices(&app.events);
    let total_steps = app.event_tasks_config.total_steps();

    let header = Paragraph::new(format!(
        "Events ({})  |  Checklist tasks: {} ({} steps)",
        indices.len(),
        app.event_tasks_config.tasks.len(),
        total_steps
    ))
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .block(Block::default().borders(Borders::ALL).title(" CRM Events "));
    frame.render_widget(header, chunks[0]);

    let selected_idx = app.events_table_state.selected();
    let rows: Vec<Row> = indices
        .iter()
        .enumerate()
        .map(|(row_idx, &event_idx)| {
            let ev = &app.events[event_idx];
            let date_str = ev.date.as_deref().unwrap_or("TBD").to_string();
            let speakers_str = if ev.speakers.is_empty() {
                "-".to_string()
            } else {
                ev.speakers
                    .iter()
                    .map(|s| speaker_display_name(s, &app.people))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let done_count = app
                .event_tasks_config
                .all_steps()
                .filter(|s| ev.done_tasks.iter().any(|d| d == s))
                .count();
            let progress_str = format!("{done_count}/{total_steps} done");
            let progress_style = if total_steps > 0 && done_count == total_steps {
                Style::default().fg(Color::Green)
            } else if done_count < total_steps {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            };
            let row = Row::new(vec![
                Cell::from(date_str),
                Cell::from(ev.title.clone()),
                Cell::from(speakers_str),
                Cell::from(progress_str).style(progress_style),
            ]);
            if selected_idx == Some(row_idx) {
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
        rows,
        [
            Constraint::Length(12),
            Constraint::Min(24),
            Constraint::Length(24),
            Constraint::Length(14),
        ],
    )
    .header(
        Row::new(["Date", "Title", "Speakers", "Tasks"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().borders(Borders::ALL));
    let mut table_state: TableState = app.events_table_state.clone();
    frame.render_stateful_widget(table, chunks[1], &mut table_state);

    let step = app.tui_config.effective_page_size();
    let footer_text = app.status_message.clone().unwrap_or_else(|| {
        format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: Details | Ctrl+A: New | Tab: TODOs | h: Help | q: Quit"
        )
    });
    frame.render_widget(
        Paragraph::new(footer_text).style(Style::default().fg(Color::DarkGray)),
        chunks[2],
    );
}

pub fn draw_event_detail(app: &App, frame: &mut Frame, st: &EventDetailState, is_new: bool) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let tasks = &app.event_tasks_config.tasks;
    let total_steps = app.event_tasks_config.total_steps();
    let done_count = app
        .event_tasks_config
        .all_steps()
        .filter(|s| st.draft.done_tasks.iter().any(|d| d == s))
        .count();
    let header_title = if is_new {
        " New Event ".to_string()
    } else {
        format!(" {} ", st.draft.title)
    };
    let header_text = format!(
        "Done: {}/{}  |  {}",
        done_count,
        total_steps,
        if is_new {
            st.draft_filename.as_str()
        } else {
            st.draft.filename.as_str()
        }
    );
    frame.render_widget(
        Paragraph::new(header_text)
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL).title(header_title)),
        chunks[0],
    );

    let items = st.items(tasks);
    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(idx, &item)| {
            let line = format_event_detail_item(st, item, tasks, &app.people);
            let mut li = ListItem::new(line);
            match item {
                EventDetailItem::TaskHeader(_) => {
                    li = li.style(
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    );
                }
                EventDetailItem::TaskStep(ti, si) => {
                    if let Some(step_name) = tasks.get(ti).and_then(|t| t.steps.get(si)) {
                        if st.draft.done_tasks.contains(step_name) {
                            li = li.style(Style::default().fg(Color::Green));
                        } else {
                            li = li.style(Style::default().fg(Color::Yellow));
                        }
                    }
                }
                _ => {}
            }
            if idx == st.focus_idx {
                li = li.style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                );
            }
            li
        })
        .collect();

    let list = List::new(list_items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Event Details & Task Checklist "),
    );
    let mut ls = st.list_state.clone();
    frame.render_stateful_widget(list, chunks[1], &mut ls);

    let footer_text = app.status_message.clone().unwrap_or_else(|| {
        if is_new {
            "Enter/e: Edit | Space: Toggle Task | Ctrl+S: Save New Event | Esc: Cancel".to_string()
        } else {
            "Enter/e: Edit | Space: Toggle Task | Tab: Jump Section | Esc: Back".to_string()
        }
    });
    frame.render_widget(
        Paragraph::new(footer_text).style(Style::default().fg(Color::DarkGray)),
        chunks[2],
    );

    if let Some(modal) = &st.edit_modal {
        draw_event_modal(frame, modal);
    }
}

fn format_event_detail_item(
    st: &EventDetailState,
    item: EventDetailItem,
    tasks: &[EventTask],
    people: &[Person],
) -> String {
    let e = &st.draft;
    match item {
        EventDetailItem::Title => format!("Title*        : {}", e.title),
        EventDetailItem::Filename => format!("Filename*     : {}", st.draft_filename),
        EventDetailItem::Date => format!("Date          : {}", e.date.as_deref().unwrap_or("")),
        EventDetailItem::Speakers => {
            let names: Vec<String> = e
                .speakers
                .iter()
                .map(|s| speaker_display_name(s, people))
                .collect();
            format!("Speakers      : {}", names.join(", "))
        }
        EventDetailItem::Url => format!("URL           : {}", e.url.as_deref().unwrap_or("")),
        EventDetailItem::Permalink => {
            format!("Permalink     : {}", e.permalink.as_deref().unwrap_or(""))
        }
        EventDetailItem::Notes => format!("Notes         : {}", e.notes.as_deref().unwrap_or("")),
        EventDetailItem::TaskHeader(ti) => {
            tasks.get(ti).map(|t| t.title.clone()).unwrap_or_default()
        }
        EventDetailItem::TaskStep(ti, si) => {
            let name = tasks
                .get(ti)
                .and_then(|t| t.steps.get(si))
                .map(String::as_str)
                .unwrap_or("");
            let mark = if e.done_tasks.iter().any(|t| t == name) {
                "[x]"
            } else {
                "[ ]"
            };
            format!("  {mark} {name}")
        }
    }
}

fn draw_event_modal(frame: &mut Frame, modal: &EventEditModal) {
    let area = frame.area();
    match modal {
        EventEditModal::Text {
            label,
            buffer,
            cursor,
            multiline,
            ..
        } => {
            let popup = if *multiline {
                centered_rect(70, 50, area)
            } else {
                centered_rect(60, 20, area)
            };
            frame.render_widget(Clear, popup);
            let display = insert_cursor_marker(buffer, *cursor);
            let title = format!(" Edit {label} ");
            let hint = if *multiline {
                "Enter: newline | Ctrl+S: save | Esc: close"
            } else {
                "Enter/Ctrl+S: save | Esc: cancel"
            };
            let content = format!("{display}\n\n{hint}");
            let p = Paragraph::new(content)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(title)
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: false });
            frame.render_widget(p, popup);
        }
        EventEditModal::Speakers {
            options,
            chosen,
            filter,
            cursor,
            ..
        } => {
            let popup = centered_rect(55, 65, area);
            frame.render_widget(Clear, popup);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(3)])
                .split(popup);

            let search_box = Paragraph::new(format!("Search: {filter}|")).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Select Speakers (Type to filter, Space: toggle, Enter/Esc: done) ")
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            frame.render_widget(search_box, chunks[0]);

            let filtered = filtered_speaker_indices(options, filter);
            let items: Vec<ListItem> = if options.is_empty() {
                vec![ListItem::new("(No people loaded)")]
            } else if filtered.is_empty() {
                vec![ListItem::new("(No matching people)")]
            } else {
                filtered
                    .iter()
                    .enumerate()
                    .map(|(row_idx, &opt_idx)| {
                        let name = &options[opt_idx].1;
                        let mark = if chosen.get(opt_idx).copied().unwrap_or(false) {
                            "[x]"
                        } else {
                            "[ ]"
                        };
                        let mut li = ListItem::new(format!("{mark} {name}"));
                        if row_idx == *cursor {
                            li = li.style(
                                Style::default()
                                    .bg(Color::DarkGray)
                                    .fg(Color::White)
                                    .add_modifier(Modifier::BOLD),
                            );
                        }
                        li
                    })
                    .collect()
            };
            let list = List::new(items).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow)),
            );
            let mut ls = ListState::default();
            if !filtered.is_empty() {
                ls.select(Some((*cursor).min(filtered.len() - 1)));
            }
            frame.render_stateful_widget(list, chunks[1], &mut ls);
        }
        EventEditModal::ConfirmClose {
            title,
            message,
            selected,
            ..
        } => {
            let popup = centered_rect(56, 30, area);
            frame.render_widget(Clear, popup);
            let options = [
                ("s", "Save before closing"),
                ("Esc", "Keep editing"),
                ("f", "Forget about it"),
            ];
            let mut lines = vec![Line::from(*message), Line::from("")];
            for (idx, (key_hint, label)) in options.iter().enumerate() {
                let prefix = if *selected == idx { "> " } else { "  " };
                let style = if *selected == idx {
                    Style::default()
                        .bg(Color::DarkGray)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                };
                lines.push(Line::from(Span::styled(
                    format!("{prefix}[{key_hint}] {label}"),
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

fn filtered_speaker_indices(options: &[(String, String)], filter: &str) -> Vec<usize> {
    options
        .iter()
        .enumerate()
        .filter(|(_, (_, name))| filter.is_empty() || search_matches(name, filter))
        .map(|(i, _)| i)
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocationsConfig, PeopleConfig, TuiConfig};

    #[test]
    fn test_event_save_write_errors() {
        let event = OrganizedEvent {
            filename: "/tmp/nonexistent-cm/events/2026-05-01-meetup.yaml".to_string(),
            title: "Meetup".to_string(),
            date: Some("2026-05-01".to_string()),
            speakers: vec![],
            url: None,
            permalink: None,
            notes: None,
            done_tasks: vec![],
        };
        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
        )
        .with_events(vec![event.clone()], EventTasksConfig::default());

        app.screen = Screen::EventDetail(Box::new(EventDetailState::for_existing(0, event)));
        let saved =
            persist_existing_event_with(&mut app, |_, _, _| Err(anyhow::anyhow!("disk full")));
        assert!(!saved);
        assert_eq!(
            app.error_message.as_deref(),
            Some("Failed to save event: disk full")
        );

        let mut new_state = EventDetailState::for_new(&app.cm_path);
        new_state.draft.title = "Conf".to_string();
        new_state.draft.date = Some("2026.06.01".to_string());
        new_state.draft_filename = "2026-06-01-conf.yaml".to_string();
        app.error_message = None;
        app.screen = Screen::NewEvent(Box::new(new_state));
        save_new_event_with(&mut app, |_, _, _| Err(anyhow::anyhow!("read-only fs")));
        assert_eq!(
            app.error_message.as_deref(),
            Some("Failed to save new event: read-only fs")
        );
    }

    #[test]
    fn test_event_edge_guards_and_speakers_render() {
        let event = OrganizedEvent {
            filename: "/tmp/nonexistent-cm/events/2026-06-01-conf.yaml".to_string(),
            title: "Conf".to_string(),
            date: Some("2026.06.01".to_string()),
            speakers: vec!["alice.yaml".to_string()],
            url: None,
            permalink: None,
            notes: None,
            done_tasks: vec![],
        };
        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
        )
        .with_events(vec![event.clone()], EventTasksConfig::default());

        assert!(!is_input_active(&Screen::EventsList));
        assert!(help_entries(&Screen::TodoList, 10).is_none());

        // Wrong-screen guards
        app.screen = Screen::TodoList;
        handle_event_detail_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(
            dispatch_event_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            EventModalAction::None
        ));
        apply_event_modal_action(
            &mut app,
            EventModalAction::SaveText(
                EventTextTarget::Title,
                "x".to_string(),
                event.clone(),
                "f.yaml".to_string(),
            ),
        );
        apply_event_modal_action(
            &mut app,
            EventModalAction::SaveSpeakers(vec![], event.clone()),
        );
        apply_event_modal_action(
            &mut app,
            EventModalAction::ConfirmChoice(0, Some(("note".to_string(), 0, event.clone()))),
        );
        assert!(!persist_existing_event_with(&mut app, |_, _, _| Ok(())));
        save_new_event_with(&mut app, |_, _, _| Ok(()));

        // NewEvent without event_idx on EventDetail, and missing modal
        let mut st = EventDetailState::for_existing(0, event.clone());
        st.event_idx = None;
        open_event_edit_modal(&mut st, EventDetailItem::TaskHeader(0), &[]);
        open_event_edit_modal(&mut st, EventDetailItem::TaskStep(0, 0), &[]);
        app.event_tasks_config = EventTasksConfig {
            tasks: vec![EventTask {
                title: "Empty".to_string(),
                steps: vec![],
            }],
        };
        st.focus_idx = st
            .items(&app.event_tasks_config.tasks)
            .iter()
            .position(|it| matches!(it, EventDetailItem::TaskHeader(0)))
            .unwrap();
        app.screen = Screen::EventDetail(Box::new(st));
        handle_event_detail_key(&mut app, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(
            dispatch_event_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            EventModalAction::None
        ));
        assert!(!persist_existing_event_with(&mut app, |_, _, _| Ok(())));

        // Speakers modal with chosen speaker & unhandled key + render
        if let Screen::EventDetail(ref mut st) = app.screen {
            st.edit_modal = Some(EventEditModal::Speakers {
                options: vec![("alice.yaml".to_string(), "Alice".to_string())],
                chosen: vec![true],
                filter: String::new(),
                cursor: 0,
                snapshot: event,
            });
        }
        assert!(matches!(
            dispatch_event_modal_key(&mut app, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            EventModalAction::None
        ));
        let backend = ratatui::backend::TestBackend::new(80, 24);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                if let Screen::EventDetail(ref st) = app.screen {
                    draw_event_detail(&app, frame, st, false);
                }
            })
            .unwrap();
    }
}
