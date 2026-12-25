use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    highlight_matches, search_matches, table_normalize, table_page_down, table_page_up,
    table_select_first, table_select_last, table_select_next, table_select_prev, App,
    DeletePersonState, DetailState, PersonReturnTarget, Screen,
};
use crate::{company_display_name, is_company_mapped, Person};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeopleRow {
    pub person_idx: usize,
    pub name: String,
    pub company: String,
    pub company_mapped: bool,
    pub country: String,
    pub status: String,
    pub how: String,
    pub has_birthday: bool,
    pub has_facebook: bool,
    pub has_linkedin: bool,
}

/// Returns the `how` field of the next TODO item (earliest `date`), or if there
/// is no TODO, the last event item (latest `date`), or an empty string.
pub fn person_next_or_last_how(person: &Person) -> String {
    if let Some(next_todo) = person.todo.iter().min_by(|a, b| a.date.cmp(&b.date)) {
        return next_todo.how.clone();
    }
    if let Some(last_event) = person.events.iter().max_by(|a, b| a.date.cmp(&b.date)) {
        return last_event.how.clone();
    }
    String::new()
}

pub fn people_rows(app: &App) -> Vec<PeopleRow> {
    let filter = app.people_country_filter.as_str();
    let mut rows: Vec<PeopleRow> = app
        .people
        .iter()
        .enumerate()
        .filter(|(_, person)| {
            if filter.is_empty() {
                true
            } else {
                person
                    .country
                    .as_deref()
                    .is_some_and(|c| search_matches(c, filter))
                    || search_matches(person.status.as_str(), filter)
            }
        })
        .map(|(person_idx, person)| PeopleRow {
            person_idx,
            name: person.name.clone(),
            company: person
                .company
                .as_deref()
                .map(|c| company_display_name(c, &app.companies))
                .unwrap_or_else(|| "-".to_string()),
            company_mapped: person
                .company
                .as_deref()
                .is_some_and(|c| is_company_mapped(c, &app.companies)),
            country: person.country.as_deref().unwrap_or("-").to_string(),
            status: person.status.clone(),
            how: person_next_or_last_how(person),
            has_birthday: person
                .birthday
                .as_deref()
                .is_some_and(|b| !b.trim().is_empty()),
            has_facebook: person
                .facebook
                .as_deref()
                .is_some_and(|f| !f.trim().is_empty()),
            has_linkedin: person
                .linkedin
                .as_deref()
                .is_some_and(|l| !l.trim().is_empty()),
        })
        .collect();

    rows.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.company.cmp(&b.company))
            .then_with(|| a.country.cmp(&b.country))
    });
    rows
}

pub fn normalize_people_selection(app: &mut App) {
    let len = people_rows(app).len();
    table_normalize(&mut app.people_table_state, len);
}

pub fn help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    (
        "People Listing",
        vec![
            ("Up / k", "Move selection up one row".to_string()),
            ("Down / j", "Move selection down one row".to_string()),
            (
                "PageUp / PageDown",
                format!("Jump {page_size} rows up/down"),
            ),
            ("Home / End", "Jump to first / last row".to_string()),
            ("Enter", "Open Person Detail & Edit view".to_string()),
            ("Ctrl+A", "Add a new person".to_string()),
            (
                "d",
                "Delete selected person (with confirmation)".to_string(),
            ),
            (
                "/",
                "Filter by country or status (Up/Down/PgUp/PgDn navigate while typing)".to_string(),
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

fn open_new_person(app: &mut App) {
    app.status_message = None;
    let mut state = DetailState::for_new(&app.cm_path);
    state.return_to = PersonReturnTarget::PeopleList;
    app.screen = Screen::NewPerson(Box::new(state));
}

pub fn handle_people_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    if key.code == KeyCode::Char('a') && key.modifiers.contains(KeyModifiers::CONTROL) {
        open_new_person(app);
        return;
    }
    if app.people_filter_active {
        match key.code {
            KeyCode::Esc => {
                app.people_country_filter.clear();
                app.people_filter_active = false;
                normalize_people_selection(app);
            }
            KeyCode::Enter => {
                app.people_filter_active = false;
            }
            KeyCode::Backspace => {
                app.people_country_filter.pop();
                normalize_people_selection(app);
            }
            KeyCode::Down => {
                let len = people_rows(app).len();
                table_select_next(&mut app.people_table_state, len);
            }
            KeyCode::Up => {
                let len = people_rows(app).len();
                table_select_prev(&mut app.people_table_state, len);
            }
            KeyCode::PageDown => {
                let len = people_rows(app).len();
                table_page_down(
                    &mut app.people_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::PageUp => {
                let len = people_rows(app).len();
                table_page_up(
                    &mut app.people_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::Home => {
                let len = people_rows(app).len();
                table_select_first(&mut app.people_table_state, len);
            }
            KeyCode::End => {
                let len = people_rows(app).len();
                table_select_last(&mut app.people_table_state, len);
            }
            KeyCode::Char(c) => {
                app.people_country_filter.push(c);
                normalize_people_selection(app);
            }
            _ => {}
        }
        return;
    }

    let len = people_rows(app).len();
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('/') => {
            app.people_filter_active = true;
        }
        KeyCode::Esc if !app.people_country_filter.is_empty() => {
            app.people_country_filter.clear();
            normalize_people_selection(app);
        }
        KeyCode::Tab => {
            app.cycle_list(true);
        }
        KeyCode::BackTab => {
            app.cycle_list(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            table_select_next(&mut app.people_table_state, len);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            table_select_prev(&mut app.people_table_state, len);
        }
        KeyCode::PageDown => {
            table_page_down(
                &mut app.people_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::PageUp => {
            table_page_up(
                &mut app.people_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::Home => {
            table_select_first(&mut app.people_table_state, len);
        }
        KeyCode::End => {
            table_select_last(&mut app.people_table_state, len);
        }
        KeyCode::Char('d') => {
            let rows = people_rows(app);
            if let Some(selected) = app.people_table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    if let Some(person) = app.people.get(row.person_idx) {
                        app.delete_person_modal = Some(DeletePersonState {
                            person_idx: row.person_idx,
                            person_name: person.name.clone(),
                        });
                    }
                }
            }
        }
        KeyCode::Enter => {
            let rows = people_rows(app);
            if let Some(selected) = app.people_table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    let person = app.people[row.person_idx].clone();
                    let mut state = DetailState::for_existing(row.person_idx, person, None);
                    state.return_to = PersonReturnTarget::PeopleList;
                    app.status_message = None;
                    app.screen = Screen::PersonDetail(Box::new(state));
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_people_list(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let rows_data = people_rows(app);

    let filter_display = if app.people_filter_active {
        format!(" | Country/Status Search: {}_", app.people_country_filter)
    } else if !app.people_country_filter.is_empty() {
        format!(" | Country/Status: '{}'", app.people_country_filter)
    } else {
        String::new()
    };
    let header_text = format!(
        "CRM People | Showing: {}{}",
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

    let selected_idx = app.people_table_state.selected();
    let table_rows: Vec<Row> = rows_data
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let country_cell = if r.country == "-" {
                Cell::from(r.country.clone())
            } else {
                Cell::from(highlight_matches(&r.country, &app.people_country_filter))
            };
            let bday_cell = if r.has_birthday {
                Cell::from("🎂")
            } else {
                Cell::from("")
            };
            let fb_cell = if r.has_facebook {
                Cell::from("✓")
            } else {
                Cell::from("")
            };
            let li_cell = if r.has_linkedin {
                Cell::from("✓")
            } else {
                Cell::from("")
            };
            let status_cell = Cell::from(highlight_matches(&r.status, &app.people_country_filter));
            let company_cell = if r.company_mapped {
                Cell::from(format!("🏢 {}", r.company))
            } else {
                Cell::from(r.company.clone())
            };
            let row = Row::new(vec![
                bday_cell,
                fb_cell,
                li_cell,
                Cell::from(r.name.clone()),
                company_cell,
                country_cell,
                status_cell,
                Cell::from(r.how.clone()),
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
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Length(24),
            Constraint::Length(22),
            Constraint::Length(18),
            Constraint::Length(10),
            Constraint::Min(12),
        ],
    )
    .header(
        Row::new(vec![
            "🎂", "FB", "LI", "Name", "Company", "Country", "Status", "How",
        ])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().borders(Borders::ALL).title(" People "));
    frame.render_stateful_widget(table, chunks[1], &mut app.people_table_state);

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if app.people_filter_active {
        Line::from(
            "Filter (country/status): type to filter | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear",
        )
    } else {
        let step = app.tui_config.effective_page_size();
        Line::from(format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: Details | Ctrl+A: Add | d: Delete | /: Filter Country/Status | Tab: TODOs | h: Help | q: Quit"
        ))
    };
    let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}
