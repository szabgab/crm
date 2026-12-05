use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    highlight_matches, search_matches, table_normalize, table_page_down, table_page_up,
    table_select_first, table_select_last, table_select_next, table_select_prev, App, Screen,
};
use crate::tui_company::CompanyDetailState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyRow {
    pub company_idx: usize,
    pub name: String,
    pub url: String,
    pub address: String,
    pub meetups_count: usize,
    pub comments: String,
}

pub fn company_rows(app: &App) -> Vec<CompanyRow> {
    let filter = app.companies_filter.as_str();
    let mut rows: Vec<CompanyRow> = app
        .companies
        .iter()
        .enumerate()
        .filter(|(_, company)| {
            if filter.is_empty() {
                true
            } else {
                search_matches(&company.name, filter)
                    || search_matches(&company.url, filter)
                    || company
                        .address
                        .as_deref()
                        .is_some_and(|a| search_matches(a, filter))
                    || company
                        .comments
                        .as_deref()
                        .is_some_and(|c| search_matches(c, filter))
            }
        })
        .map(|(company_idx, company)| CompanyRow {
            company_idx,
            name: company.name.clone(),
            url: company.url.clone(),
            address: company.address.as_deref().unwrap_or("-").to_string(),
            meetups_count: company.meetups.len(),
            comments: company.comments.as_deref().unwrap_or("").to_string(),
        })
        .collect();

    rows.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.url.cmp(&b.url)));
    rows
}

pub fn normalize_companies_selection(app: &mut App) {
    let len = company_rows(app).len();
    table_normalize(&mut app.companies_table_state, len);
}

pub fn help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    (
        "Companies Listing",
        vec![
            ("Up / k", "Move selection up one row".to_string()),
            ("Down / j", "Move selection down one row".to_string()),
            (
                "PageUp / PageDown",
                format!("Jump {page_size} rows up/down"),
            ),
            ("Home / End", "Jump to first / last row".to_string()),
            ("Enter", "Open Company Detail & Edit view".to_string()),
            ("Ctrl+A", "Add a new company".to_string()),
            (
                "/",
                "Filter companies (Up/Down/PgUp/PgDn navigate while typing)".to_string(),
            ),
            ("Esc", "Clear filter or return to TODOs".to_string()),
            (
                "Tab / Shift+Tab",
                "Switch to next / previous list view".to_string(),
            ),
            ("h", "Show / close this help window".to_string()),
            ("q / Ctrl+C", "Quit the application".to_string()),
        ],
    )
}

fn open_new_company(app: &mut App) {
    app.status_message = None;
    let st = CompanyDetailState::for_new(&app.cm_path);
    app.screen = Screen::NewCompany(Box::new(st));
}

pub fn handle_companies_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    if key.code == KeyCode::Char('a') && key.modifiers.contains(KeyModifiers::CONTROL) {
        open_new_company(app);
        return;
    }
    if app.companies_filter_active {
        match key.code {
            KeyCode::Esc => {
                app.companies_filter.clear();
                app.companies_filter_active = false;
                normalize_companies_selection(app);
            }
            KeyCode::Enter => {
                app.companies_filter_active = false;
            }
            KeyCode::Backspace => {
                app.companies_filter.pop();
                normalize_companies_selection(app);
            }
            KeyCode::Down => {
                let len = company_rows(app).len();
                table_select_next(&mut app.companies_table_state, len);
            }
            KeyCode::Up => {
                let len = company_rows(app).len();
                table_select_prev(&mut app.companies_table_state, len);
            }
            KeyCode::PageDown => {
                let len = company_rows(app).len();
                table_page_down(
                    &mut app.companies_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::PageUp => {
                let len = company_rows(app).len();
                table_page_up(
                    &mut app.companies_table_state,
                    len,
                    app.tui_config.effective_page_size(),
                );
            }
            KeyCode::Home => {
                let len = company_rows(app).len();
                table_select_first(&mut app.companies_table_state, len);
            }
            KeyCode::End => {
                let len = company_rows(app).len();
                table_select_last(&mut app.companies_table_state, len);
            }
            KeyCode::Char(c) => {
                app.companies_filter.push(c);
                normalize_companies_selection(app);
            }
            _ => {}
        }
        return;
    }

    let len = company_rows(app).len();
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Char('/') => {
            app.companies_filter_active = true;
        }
        KeyCode::Esc => {
            if !app.companies_filter.is_empty() {
                app.companies_filter.clear();
                normalize_companies_selection(app);
            } else {
                app.return_to_todo_list();
            }
        }
        KeyCode::Tab => {
            app.cycle_list(true);
        }
        KeyCode::BackTab => {
            app.cycle_list(false);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            table_select_next(&mut app.companies_table_state, len);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            table_select_prev(&mut app.companies_table_state, len);
        }
        KeyCode::PageDown => {
            table_page_down(
                &mut app.companies_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::PageUp => {
            table_page_up(
                &mut app.companies_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::Home => {
            table_select_first(&mut app.companies_table_state, len);
        }
        KeyCode::End => {
            table_select_last(&mut app.companies_table_state, len);
        }
        KeyCode::Enter => {
            let rows = company_rows(app);
            if let Some(selected) = app.companies_table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    let company = app.companies[row.company_idx].clone();
                    let st = CompanyDetailState::for_existing(row.company_idx, company);
                    app.status_message = None;
                    app.screen = Screen::CompanyDetail(Box::new(st));
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_companies_list(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let rows_data = company_rows(app);

    let filter_display = if app.companies_filter_active {
        format!(" | Search: {}_", app.companies_filter)
    } else if !app.companies_filter.is_empty() {
        format!(" | Filter: '{}'", app.companies_filter)
    } else {
        String::new()
    };
    let header_text = format!(
        "CRM Companies | Showing: {}{}",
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

    let selected_idx = app.companies_table_state.selected();
    let table_rows: Vec<Row> = rows_data
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let addr_cell = if r.address == "-" {
                Cell::from(r.address.clone())
            } else {
                Cell::from(highlight_matches(&r.address, &app.companies_filter))
            };
            let row = Row::new(vec![
                Cell::from(highlight_matches(&r.name, &app.companies_filter)),
                Cell::from(highlight_matches(&r.url, &app.companies_filter)),
                addr_cell,
                Cell::from(r.meetups_count.to_string()),
                Cell::from(highlight_matches(&r.comments, &app.companies_filter)),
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
            Constraint::Length(24),
            Constraint::Length(30),
            Constraint::Length(24),
            Constraint::Length(7),
            Constraint::Min(16),
        ],
    )
    .header(
        Row::new(vec!["Name", "URL", "Address", "Meetups", "Comments"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().borders(Borders::ALL).title(" Companies "));
    frame.render_stateful_widget(table, chunks[1], &mut app.companies_table_state);

    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if app.companies_filter_active {
        Line::from("Search: type to filter | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear")
    } else {
        let step = app.tui_config.effective_page_size();
        let esc_hint = if app.companies_filter.is_empty() {
            ""
        } else {
            " | Esc: Clear Filter"
        };
        Line::from(format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: Details | Ctrl+A: Add | /: Filter{esc_hint} | Tab: Next | h: Help | q: Quit"
        ))
    };
    let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}
