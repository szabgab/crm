use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    highlight_matches, search_matches, table_normalize, table_page_down, table_page_up,
    table_select_first, table_select_last, table_select_next, table_select_prev, App, Screen,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleContactRow {
    pub contact_idx: usize,
    pub first_name: String,
    pub middle_name: String,
    pub last_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleContactDetailState {
    pub contact_idx: usize,
    pub scroll_offset: usize,
}

impl GoogleContactDetailState {
    pub fn new(contact_idx: usize) -> Self {
        Self {
            contact_idx,
            scroll_offset: 0,
        }
    }
}

pub fn google_contact_rows(app: &App) -> Vec<GoogleContactRow> {
    let filter = app.google_contacts_filter.as_str();
    let mut rows: Vec<GoogleContactRow> = app
        .google_contacts
        .iter()
        .enumerate()
        .filter(|(_, contact)| {
            if filter.is_empty() {
                true
            } else {
                search_matches(&contact.first_name, filter)
                    || search_matches(&contact.middle_name, filter)
                    || search_matches(&contact.last_name, filter)
            }
        })
        .map(|(contact_idx, contact)| GoogleContactRow {
            contact_idx,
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
            ("Enter", "View contact details (read-only)".to_string()),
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
            ("q", "Quit the application".to_string()),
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
        KeyCode::Esc if !app.google_contacts_filter.is_empty() => {
            app.google_contacts_filter.clear();
            normalize_google_contacts_selection(app);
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
        KeyCode::Enter => {
            let rows = google_contact_rows(app);
            if let Some(selected) = app.google_contacts_table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    app.status_message = None;
                    app.screen = Screen::GoogleContactDetail(Box::new(
                        GoogleContactDetailState::new(row.contact_idx),
                    ));
                }
            }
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
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: View | /: Search | Tab: Next View | h: Help | q: Quit"
        ))
    };
    let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}

pub fn detail_help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    (
        "Google Contact Details (Read-Only)",
        vec![
            ("Up / k", "Scroll up one line".to_string()),
            ("Down / j", "Scroll down one line".to_string()),
            (
                "PageUp / PageDown",
                format!("Scroll {page_size} lines up/down"),
            ),
            ("Home / End", "Jump to top / bottom".to_string()),
            ("Esc / <", "Return to Google Contacts listing".to_string()),
            ("h", "Show / close this help window".to_string()),
            ("q", "Quit the application".to_string()),
        ],
    )
}

fn detail_lines(contact: &crate::GoogleContact) -> Vec<Line<'static>> {
    let fields = contact.non_empty_fields();
    if fields.is_empty() {
        return vec![Line::from(Span::styled(
            "No contact fields available.",
            Style::default().fg(Color::DarkGray),
        ))];
    }
    let mut lines = Vec::new();
    for (label, value) in fields {
        let mut value_lines = value.lines();
        if let Some(first) = value_lines.next() {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{label}: "),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(first.to_string()),
            ]));
            for rest in value_lines {
                lines.push(Line::from(vec![
                    Span::raw(" ".repeat(label.len() + 2)),
                    Span::raw(rest.to_string()),
                ]));
            }
        }
    }
    lines
}

pub fn handle_google_contact_detail_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    let total_lines = match &app.screen {
        Screen::GoogleContactDetail(st) => app
            .google_contacts
            .get(st.contact_idx)
            .map(|c| detail_lines(c).len())
            .unwrap_or(0),
        _ => return,
    };
    let max_offset = total_lines.saturating_sub(1);
    let step = app.tui_config.effective_page_size();

    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Esc | KeyCode::Char('<') => {
            app.screen = Screen::GoogleContactsList;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                if st.scroll_offset < max_offset {
                    st.scroll_offset += 1;
                }
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                st.scroll_offset = st.scroll_offset.saturating_sub(1);
            }
        }
        KeyCode::PageDown => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                st.scroll_offset = (st.scroll_offset + step).min(max_offset);
            }
        }
        KeyCode::PageUp => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                st.scroll_offset = st.scroll_offset.saturating_sub(step);
            }
        }
        KeyCode::Home => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                st.scroll_offset = 0;
            }
        }
        KeyCode::End => {
            if let Screen::GoogleContactDetail(st) = &mut app.screen {
                st.scroll_offset = max_offset;
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_google_contact_detail(app: &App, frame: &mut Frame, st: &GoogleContactDetailState) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let contact = app.google_contacts.get(st.contact_idx);
    let title_name = contact
        .map(|c| c.display_name())
        .unwrap_or_else(|| "(Missing Contact)".to_string());

    let header = Paragraph::new(format!("Google Contact: {title_name} | Read-Only"))
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Google Contact Details "),
        );
    frame.render_widget(header, chunks[0]);

    let lines = contact
        .map(detail_lines)
        .unwrap_or_else(|| vec![Line::from("Contact not found.")]);
    let body = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Contact Information (Read-Only) "),
        )
        .wrap(Wrap { trim: false })
        .scroll((st.scroll_offset.min(u16::MAX as usize) as u16, 0));
    frame.render_widget(body, chunks[1]);

    let step = app.tui_config.effective_page_size();
    let footer = Paragraph::new(Line::from(format!(
        "↑/↓: Scroll | PgUp/PgDn: ±{step} | Home/End: Top/Bottom | Esc/<: Back | h: Help | q: Quit"
    )))
    .wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocationsConfig, PeopleConfig, TuiConfig};
    use crossterm::event::KeyModifiers;

    #[test]
    fn test_google_contact_detail_key_ignores_non_detail_screen() {
        let mut app = App::new(
            "/tmp/nonexistent-cm",
            vec![],
            vec![],
            None,
            TuiConfig::default(),
            LocationsConfig::default(),
            PeopleConfig::default(),
        );
        app.screen = Screen::TodoList;
        handle_google_contact_detail_key(
            &mut app,
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        );
        assert!(!app.should_quit);
    }
}
