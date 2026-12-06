use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    highlight_matches, search_matches, table_normalize, table_page_down, table_page_up,
    table_select_first, table_select_last, table_select_next, table_select_prev, App,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleContactRow {
    pub first_name: String,
    pub middle_name: String,
    pub last_name: String,
}

pub fn google_contact_rows(app: &App) -> Vec<GoogleContactRow> {
    let filter = app.google_contacts_filter.as_str();
    let mut rows: Vec<GoogleContactRow> = app
        .google_contacts
        .iter()
        .filter(|contact| {
            if filter.is_empty() {
                true
            } else {
                search_matches(&contact.first_name, filter)
                    || search_matches(&contact.middle_name, filter)
                    || search_matches(&contact.last_name, filter)
            }
        })
        .map(|contact| GoogleContactRow {
            first_name: contact.first_name.clone(),
            middle_name: contact.middle_name.clone(),
            last_name: contact.last_name.clone(),
        })
        .collect();

    rows.sort_by(|a, b| {
        a.first_name
            .cmp(&b.first_name)
            .then_with(|| a.middle_name.cmp(&b.middle_name))
            .then_with(|| a.last_name.cmp(&b.last_name))
    });
    rows
}

pub fn normalize_google_contacts_selection(app: &mut App) {
    let len = google_contact_rows(app).len();
    table_normalize(&mut app.google_contacts_table_state, len);
}

pub fn help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    (
        "Google Contacts Listing",
        vec![
            ("Up / k", "Move selection up one row".to_string()),
            ("Down / j", "Move selection down one row".to_string()),
            (
                "PageUp / PageDown",
                format!("Jump {page_size} rows up/down"),
            ),
            ("Home / End", "Jump to first / last row".to_string()),
            (
                "/",
                "Search by first, middle, or last name (Up/Down/PgUp/PgDn navigate while typing)"
                    .to_string(),
            ),
            (
                "Tab / Shift+Tab",
                "Switch to next / previous list view".to_string(),
            ),
            ("Ctrl+G", "Open view switcher popup".to_string()),
            ("h", "Show / close this help window".to_string()),
            ("q / Ctrl+C", "Quit the application".to_string()),
        ],
    )
}

pub fn handle_google_contacts_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    if app.google_contacts_filter_active {
        match key.code {
            KeyCode::Esc => {
                app.google_contacts_filter.clear();
                app.google_contacts_filter_active = false;
                normalize_google_contacts_selection(app);
            }
            KeyCode::Enter => {
                app.google_contacts_filter_active = false;
            }
            KeyCode::Backspace => {
                app.google_contacts_filter.pop();
                normalize_google_contacts_selection(app);
            }
            KeyCode::Down => {
                let len = google_contact_rows(app).len();
                table_select_next(&mut app.google_contacts_table_state, len);
            }
            KeyCode::Up => {
                let len = google_contact_rows(app).len();
                table_select_prev(&mut app.google_contacts_table_state, len);
            }
            KeyCode::PageDown => {
                let len = google_contact_rows(app).len();
                table_page_down(
                    &mut app.google_contacts_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::PageUp => {
                let len = google_contact_rows(app).len();
                table_page_up(
                    &mut app.google_contacts_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::Home => {
                let len = google_contact_rows(app).len();
                table_select_first(&mut app.google_contacts_table_state, len);
            }
            KeyCode::End => {
                let len = google_contact_rows(app).len();
                table_select_last(&mut app.google_contacts_table_state, len);
            }
            KeyCode::Char(c) => {
                app.google_contacts_filter.push(c);
                normalize_google_contacts_selection(app);
            }
            _ => {}
        }
        return;
    }

    let len = google_contact_rows(app).len();
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('/') => {
            app.google_contacts_filter_active = true;
        }
        KeyCode::Tab => {
            app.cycle_list(true);
        }
        KeyCode::BackTab => {
            app.cycle_list(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            table_select_next(&mut app.google_contacts_table_state, len);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            table_select_prev(&mut app.google_contacts_table_state, len);
        }
        KeyCode::PageDown => {
            table_page_down(
                &mut app.google_contacts_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::PageUp => {
            table_page_up(
                &mut app.google_contacts_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::Home => {
            table_select_first(&mut app.google_contacts_table_state, len);
        }
        KeyCode::End => {
            table_select_last(&mut app.google_contacts_table_state, len);
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_google_contacts_list(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let rows_data = google_contact_rows(app);

    let filter_display = if app.google_contacts_filter_active {
        format!(" | Search: {}_", app.google_contacts_filter)
    } else if !app.google_contacts_filter.is_empty() {
        format!(" | Search: '{}'", app.google_contacts_filter)
    } else {
        String::new()
    };
    let header_text = format!(
        "CRM Google Contacts | Showing: {}{}",
        rows_data.len(),
        filter_display
    );
    let header = Paragraph::new(header_text)
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(" CRM TUI "));
    frame.render_widget(header, chunks[0]);

    let selected_idx = app.google_contacts_table_state.selected();
    let table_rows: Vec<Row> = rows_data
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let row = Row::new(vec![
                Cell::from(highlight_matches(
                    &r.first_name,
                    &app.google_contacts_filter,
                )),
                Cell::from(highlight_matches(
                    &r.middle_name,
                    &app.google_contacts_filter,
                )),
                Cell::from(highlight_matches(&r.last_name, &app.google_contacts_filter)),
            ]);
            if selected_idx == Some(idx) {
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
            Constraint::Percentage(34),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ],
    )
    .header(
        Row::new(vec!["First Name", "Middle Name", "Last Name"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Google Contacts (Read-Only) "),
    );
    frame.render_stateful_widget(table, chunks[1], &mut app.google_contacts_table_state);

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if app.google_contacts_filter_active {
        Line::from("Search: type to filter | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear")
    } else {
        let step = app.tui_config.effective_page_size();
        Line::from(format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | /: Search | Tab: Next View | h: Help | q: Quit"
        ))
    };
    let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}
