use std::path::Path;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use ratatui::Frame;
use tui_textarea::{CursorMove, TextArea};

use crate::tui::{
    apply_text_edit_key_with_clipboard, centered_rect, cycle_channel, insert_cursor_marker,
    paste_text_at_cursor, textarea_input_with_clipboard, App, ItemField,
};
use crate::{next_available_item_filename, save_item, Item, ItemStatus};

#[derive(Debug, Clone)]
pub struct StandaloneItemModal {
    pub item_idx: Option<usize>,
    pub field: ItemField,
    pub status: ItemStatus,
    pub date: String,
    pub date_cursor: usize,
    pub how: Option<String>,
    pub text_area: Box<TextArea<'static>>,
    pub initial_status: ItemStatus,
    pub initial_date: String,
    pub initial_how: Option<String>,
    pub initial_text: String,
    pub confirm_close: Option<usize>,
}

impl StandaloneItemModal {
    pub fn for_new(today: chrono::NaiveDate) -> Self {
        let date = today.format("%Y.%m.%d").to_string();
        let date_cursor = date.chars().count();
        Self {
            item_idx: None,
            field: ItemField::Text,
            status: ItemStatus::Todo,
            date: date.clone(),
            date_cursor,
            how: None,
            text_area: Box::new(TextArea::default()),
            initial_status: ItemStatus::Todo,
            initial_date: date,
            initial_how: None,
            initial_text: String::new(),
            confirm_close: None,
        }
    }

    pub fn for_existing(item_idx: usize, item: &Item) -> Self {
        let lines: Vec<String> = if item.text.is_empty() {
            vec![String::new()]
        } else {
            item.text.split('\n').map(String::from).collect()
        };
        let mut text_area = TextArea::new(lines);
        text_area.move_cursor(CursorMove::Bottom);
        text_area.move_cursor(CursorMove::End);
        let date_cursor = item.date.chars().count();
        Self {
            item_idx: Some(item_idx),
            field: ItemField::Text,
            status: item.status,
            date: item.date.clone(),
            date_cursor,
            how: Some(item.how.clone()),
            text_area: Box::new(text_area),
            initial_status: item.status,
            initial_date: item.date.clone(),
            initial_how: Some(item.how.clone()),
            initial_text: item.text.clone(),
            confirm_close: None,
        }
    }

    pub fn is_unchanged(&self) -> bool {
        self.status == self.initial_status
            && self.date == self.initial_date
            && self.how == self.initial_how
            && self.text_area.lines().join("\n") == self.initial_text
    }
}

pub(crate) fn is_textarea_active(modal: &StandaloneItemModal) -> bool {
    modal.confirm_close.is_none() && modal.field == ItemField::Text
}

pub(crate) fn is_text_edit_active(modal: &StandaloneItemModal) -> bool {
    modal.confirm_close.is_none() && matches!(modal.field, ItemField::Text | ItemField::Date)
}

pub(crate) fn handle_paste(modal: &mut StandaloneItemModal, text: &str) {
    if modal.confirm_close.is_some() {
        return;
    }
    match modal.field {
        ItemField::Date => {
            paste_text_at_cursor(&mut modal.date, &mut modal.date_cursor, text, false)
        }
        ItemField::Text => {
            modal.text_area.insert_str(text);
        }
        ItemField::Status | ItemField::How => {}
    }
}

fn cycle_item_status(status: ItemStatus, delta: isize) -> ItemStatus {
    const STATUSES: [ItemStatus; 3] = [ItemStatus::Todo, ItemStatus::Done, ItemStatus::Skipped];
    let idx = STATUSES.iter().position(|&s| s == status).unwrap_or(0) as isize;
    let next = (idx + delta).rem_euclid(STATUSES.len() as isize) as usize;
    STATUSES[next]
}

fn handle_status_key(status: &mut ItemStatus, code: KeyCode) {
    match code {
        KeyCode::Up | KeyCode::Left => *status = cycle_item_status(*status, -1),
        KeyCode::Down | KeyCode::Right | KeyCode::Char(' ') => {
            *status = cycle_item_status(*status, 1);
        }
        KeyCode::Char(c) => match c.to_ascii_lowercase() {
            't' => *status = ItemStatus::Todo,
            'd' => *status = ItemStatus::Done,
            's' => *status = ItemStatus::Skipped,
            _ => {}
        },
        _ => {}
    }
}

fn handle_how_key(how: &mut Option<String>, channels: &[String], code: KeyCode) {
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

fn save_standalone_item(app: &mut App, modal: &StandaloneItemModal) -> Result<(), String> {
    const MIN_ITEM_VISIBLE_CHARS: usize = 5;
    let text_val = modal.text_area.lines().join("\n");
    let visible = text_val.chars().filter(|c| !c.is_whitespace()).count();
    if visible < MIN_ITEM_VISIBLE_CHARS {
        return Err(format!(
            "Text must have at least {MIN_ITEM_VISIBLE_CHARS} visible characters (press Esc to cancel)"
        ));
    }
    let Some(channel) = modal.how.as_deref() else {
        return Err("Please select a channel for 'How' (press Esc to cancel)".to_string());
    };
    let trimmed_date = modal.date.trim().to_string();
    let trimmed_text = text_val.trim().to_string();
    let filename = match modal.item_idx {
        Some(idx) => app.items[idx].filename.clone(),
        None => next_available_item_filename(&app.cm_path, &trimmed_date, &trimmed_text),
    };
    let item = Item {
        filename: filename.clone(),
        date: trimmed_date,
        how: channel.to_string(),
        text: trimmed_text,
        status: modal.status,
    };
    save_item(&item, &app.people_config).map_err(|e| e.to_string())?;
    if let Some(idx) = modal.item_idx {
        app.items[idx] = item;
    } else {
        app.items.push(item);
    }
    app.normalize_table_selection();
    let short_name = Path::new(&filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&filename);
    app.status_message = Some(format!("Saved item {short_name}."));
    Ok(())
}

pub(crate) fn handle_standalone_item_modal_key(app: &mut App, key: KeyEvent) {
    let Some(mut modal) = app.item_modal.take() else {
        return;
    };

    if let Some(mut selected) = modal.confirm_close {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Left => {
                selected = selected.saturating_sub(1);
                modal.confirm_close = Some(selected);
                app.item_modal = Some(modal);
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Right => {
                if selected < 2 {
                    selected += 1;
                }
                modal.confirm_close = Some(selected);
                app.item_modal = Some(modal);
            }
            KeyCode::Char('s') | KeyCode::Char('S') => match save_standalone_item(app, &modal) {
                Ok(()) => {}
                Err(msg) => {
                    modal.confirm_close = None;
                    app.error_message = Some(msg);
                    app.item_modal = Some(modal);
                }
            },
            KeyCode::Char('f') | KeyCode::Char('F') => {}
            KeyCode::Esc => {
                modal.confirm_close = None;
                app.item_modal = Some(modal);
            }
            KeyCode::Enter => match selected {
                0 => match save_standalone_item(app, &modal) {
                    Ok(()) => {}
                    Err(msg) => {
                        modal.confirm_close = None;
                        app.error_message = Some(msg);
                        app.item_modal = Some(modal);
                    }
                },
                1 => {
                    modal.confirm_close = None;
                    app.item_modal = Some(modal);
                }
                _ => {}
            },
            _ => {
                app.item_modal = Some(modal);
            }
        }
        return;
    }

    match key.code {
        KeyCode::Tab => {
            modal.field = match modal.field {
                ItemField::Status => ItemField::Date,
                ItemField::Date => ItemField::How,
                ItemField::How => ItemField::Text,
                ItemField::Text => ItemField::Status,
            };
        }
        KeyCode::BackTab => {
            modal.field = match modal.field {
                ItemField::Status => ItemField::Text,
                ItemField::Date => ItemField::Status,
                ItemField::How => ItemField::Date,
                ItemField::Text => ItemField::How,
            };
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if let Err(msg) = save_standalone_item(app, &modal) {
                app.error_message = Some(msg);
                app.item_modal = Some(modal);
            }
            return;
        }
        KeyCode::Esc => {
            if !modal.is_unchanged() {
                modal.confirm_close = Some(0);
                app.item_modal = Some(modal);
            }
            return;
        }
        _ => match modal.field {
            ItemField::Status => handle_status_key(&mut modal.status, key.code),
            ItemField::How => handle_how_key(&mut modal.how, &app.people_config.channels, key.code),
            ItemField::Date => apply_text_edit_key_with_clipboard(
                &mut modal.date,
                &mut modal.date_cursor,
                key,
                &mut app.clipboard,
                false,
            ),
            ItemField::Text => {
                textarea_input_with_clipboard(&mut modal.text_area, key, &mut app.clipboard);
            }
        },
    }

    app.item_modal = Some(modal);
}

pub(crate) fn draw_standalone_item_modal(frame: &mut Frame, modal: &StandaloneItemModal) {
    let area = frame.area();
    let popup = centered_rect(65, 55, area);
    frame.render_widget(Clear, popup);

    if let Some(selected) = modal.confirm_close {
        const OPTIONS: &[(&str, &str)] = &[
            ("s", "Save before closing"),
            ("Esc", "Keep editing"),
            ("f", "Forget about it"),
        ];
        let mut lines = vec![Line::from("Save changes to this item?"), Line::from("")];
        for (idx, (shortcut, label)) in OPTIONS.iter().enumerate() {
            let marker = if selected == idx { "> " } else { "  " };
            let style = if selected == idx {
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
                    .title(" Unsaved Item Changes ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .wrap(Wrap { trim: true });
        frame.render_widget(p, popup);
        return;
    }

    let status_prefix = if modal.field == ItemField::Status {
        "> "
    } else {
        "  "
    };
    let date_prefix = if modal.field == ItemField::Date {
        "> "
    } else {
        "  "
    };
    let how_prefix = if modal.field == ItemField::How {
        "> "
    } else {
        "  "
    };
    let text_prefix = if modal.field == ItemField::Text {
        "> "
    } else {
        "  "
    };
    let how_str = modal.how.as_deref().unwrap_or("<None>");
    let date_display = if modal.field == ItemField::Date {
        insert_cursor_marker(&modal.date, modal.date_cursor)
    } else {
        modal.date.clone()
    };
    let title = if modal.item_idx.is_some() {
        " Edit Item "
    } else {
        " New Item "
    };

    let outer_block = Block::default()
        .borders(Borders::ALL)
        .title(title)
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
        Line::from(format!(
            "{status_prefix}Status (↑/↓/Space): {}",
            modal.status.label()
        )),
        Line::from(format!("{date_prefix}Date (YYYY.MM.DD) : {date_display}")),
        Line::from(format!("{how_prefix}How (↑/↓ or char) : {how_str}")),
    ];
    frame.render_widget(Paragraph::new(meta_lines), chunks[0]);

    let mut ta = (*modal.text_area).clone();
    let text_border_style = if modal.field == ItemField::Text {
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    #[test]
    fn test_standalone_item_modal_edge_branches() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let mut app = App::with_today("/tmp", vec![], None, today);

        // Guard when item_modal is None
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        // for_existing with empty text
        let empty_item = Item {
            filename: "/tmp/items/empty.yaml".to_string(),
            date: "2026.12.24".to_string(),
            how: "Email".to_string(),
            text: String::new(),
            status: ItemStatus::Todo,
        };
        let mut modal = StandaloneItemModal::for_existing(0, &empty_item);
        handle_paste(&mut modal, "abc");
        modal.field = ItemField::Date;
        handle_paste(&mut modal, "1");
        modal.field = ItemField::Status;
        handle_paste(&mut modal, "x");
        handle_status_key(&mut modal.status, KeyCode::Char('z'));
        handle_status_key(&mut modal.status, KeyCode::Tab);
        handle_how_key(&mut modal.how, &[], KeyCode::Char('z'));
        handle_how_key(&mut modal.how, &[], KeyCode::Tab);

        // Render each field focus
        let backend = TestBackend::new(80, 24);
        let mut term = Terminal::new(backend).unwrap();
        for f in [
            ItemField::Status,
            ItemField::Date,
            ItemField::How,
            ItemField::Text,
        ] {
            modal.field = f;
            term.draw(|frame| draw_standalone_item_modal(frame, &modal))
                .unwrap();
        }

        // confirm_close branches
        modal.confirm_close = Some(0);
        handle_paste(&mut modal, "ignored");
        term.draw(|frame| draw_standalone_item_modal(frame, &modal))
            .unwrap();
        app.item_modal = Some(modal);

        // Unknown key in confirm_close
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Null, KeyModifiers::NONE),
        );
        // Esc in confirm_close resumes editing
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(app.item_modal.as_ref().unwrap().confirm_close.is_none());

        // Exercise Tab from How -> Text and typing in Date
        app.item_modal.as_mut().unwrap().field = ItemField::How;
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert_eq!(app.item_modal.as_ref().unwrap().field, ItemField::Text);
        app.item_modal.as_mut().unwrap().field = ItemField::Date;
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
        );

        // Trigger confirm_close again -> 's' fails validation -> returns to editing with error
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
        );
        assert!(app.error_message.is_some());
        app.error_message = None;

        // Trigger confirm_close -> Enter on 0 fails validation -> returns to editing with error
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        );
        assert!(app.error_message.is_some());
        app.error_message = None;

        // Trigger confirm_close -> Down, Down -> Enter on 2 discards modal
        handle_standalone_item_modal_key(&mut app, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        );
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        );
        handle_standalone_item_modal_key(
            &mut app,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        );
        assert!(app.item_modal.is_none());
    }
}
