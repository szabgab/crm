use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    table_normalize, table_page_down, table_page_up, table_select_first, table_select_last,
    table_select_next, table_select_prev, App, Screen,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetupRow {
    pub date: String,
    pub group: String,
    pub company_name: String,
}

pub fn meetup_rows(app: &App) -> Vec<MeetupRow> {
    let mut rows: Vec<MeetupRow> = app
        .companies
        .iter()
        .flat_map(|company| {
            company.meetups.iter().map(move |meetup| MeetupRow {
                date: meetup.date.clone(),
                group: meetup.group.clone(),
                company_name: company.name.clone(),
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then_with(|| a.group.cmp(&b.group))
            .then_with(|| a.company_name.cmp(&b.company_name))
    });
    rows
}

pub fn normalize_meetups_selection(app: &mut App) {
    let len = meetup_rows(app).len();
    table_normalize(&mut app.meetups_table_state, len);
}

pub fn help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    (
        "Meetups Listing",
        vec![
            ("Up / k", "Move selection up one row".to_string()),
            ("Down / j", "Move selection down one row".to_string()),
            (
                "PageUp / PageDown",
                format!("Move selection up/down {page_size} rows"),
            ),
            ("Home / End", "Jump to first / last row".to_string()),
            (
                "t / m / Tab / Esc",
                "Switch back to TODOs & People listing".to_string(),
            ),
            ("h", "Show / close this help window".to_string()),
            ("q / Ctrl+C", "Quit the application".to_string()),
        ],
    )
}

pub fn handle_meetups_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Tab => {
            app.status_message = None;
            app.screen = Screen::CompaniesList;
            crate::tui_companies::normalize_companies_selection(app);
        }
        KeyCode::Char('t') | KeyCode::Char('m') | KeyCode::BackTab | KeyCode::Esc => {
            app.status_message = None;
            app.screen = Screen::TodoList;
            app.normalize_table_selection();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let len = meetup_rows(app).len();
            table_select_next(&mut app.meetups_table_state, len);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            let len = meetup_rows(app).len();
            table_select_prev(&mut app.meetups_table_state, len);
        }
        KeyCode::PageDown => {
            let len = meetup_rows(app).len();
            table_page_down(
                &mut app.meetups_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::PageUp => {
            let len = meetup_rows(app).len();
            table_page_up(
                &mut app.meetups_table_state,
                len,
                app.tui_config.effective_page_size(),
            );
        }
        KeyCode::Home => {
            let len = meetup_rows(app).len();
            table_select_first(&mut app.meetups_table_state, len);
        }
        KeyCode::End => {
            let len = meetup_rows(app).len();
            table_select_last(&mut app.meetups_table_state, len);
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_meetups_list(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let rows_data = meetup_rows(app);

    let header = Paragraph::new(format!("CRM Meetups | Total: {}", rows_data.len()))
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(" CRM TUI "));
    frame.render_widget(header, chunks[0]);

    let selected_idx = app.meetups_table_state.selected();
    let selected_style = Style::default()
        .bg(Color::DarkGray)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let table_rows: Vec<Row> = rows_data
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let row = Row::new(vec![
                Cell::from(r.date.clone()),
                Cell::from(r.group.clone()),
                Cell::from(r.company_name.clone()),
            ]);
            if selected_idx == Some(idx) {
                row.style(selected_style)
            } else {
                row
            }
        })
        .collect();

    let table = Table::new(
        table_rows,
        [
            Constraint::Length(12),
            Constraint::Length(24),
            Constraint::Min(20),
        ],
    )
    .header(
        Row::new(vec!["Date", "Group", "Company"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().borders(Borders::ALL).title(" Meetups "));

    frame.render_stateful_widget(table, chunks[1], &mut app.meetups_table_state);

    let step = app.tui_config.effective_page_size();
    let footer_line = Line::from(format!(
        "↑/↓: Navigate | PgUp/PgDn: ±{step} | t/m/Tab/Esc: TODOs | h: Help | q: Quit"
    ));
    frame.render_widget(
        Paragraph::new(footer_line).wrap(Wrap { trim: true }),
        chunks[2],
    );
}
