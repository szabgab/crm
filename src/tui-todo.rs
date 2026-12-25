use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::tui::{
    highlight_matches, search_matches, table_normalize, table_page_down, table_page_up,
    table_select_first, table_select_last, table_select_next, table_select_prev, todo_date_status,
    todo_date_style_from_flags, App, DeleteTodoState, DetailState, PostponeState, Screen, TodoRow,
};
use crate::tui_item::StandaloneItemModal;
use crate::{
    company_display_name, format_birthday_task, is_company_mapped, next_birthday_info, ItemStatus,
};

pub fn due_todos(app: &App) -> Vec<TodoRow> {
    let end_date_str = app.todo_days.map(|days| {
        (app.today + chrono::Duration::days(i64::from(days)))
            .format("%Y.%m.%d")
            .to_string()
    });
    let query = app.search_query.as_str();

    let mut todo_rows = Vec::new();
    let mut people_rows = Vec::new();
    for (person_idx, person) in app.people.iter().enumerate() {
        let matches_name = query.is_empty() || search_matches(&person.name, query);
        let matches_company = !query.is_empty()
            && person
                .company
                .as_deref()
                .is_some_and(|c| search_matches(c, query));

        let company_mapped = person
            .company
            .as_deref()
            .is_some_and(|c| is_company_mapped(c, &app.companies));
        let company_str = person
            .company
            .as_deref()
            .map(|c| company_display_name(c, &app.companies))
            .unwrap_or_else(|| "-".to_string());
        let country_str = person.country.as_deref().unwrap_or("-");
        let birthday_info = person
            .birthday
            .as_deref()
            .and_then(|b| next_birthday_info(b, app.today));

        if let Some((ref bday_date, turning_age)) = birthday_info {
            let bday_text = format_birthday_task(turning_age);
            let within_days = end_date_str
                .as_ref()
                .is_none_or(|end_str| bday_date <= end_str);
            let matches_bday = query.is_empty()
                || matches_name
                || matches_company
                || search_matches(&bday_text, query);
            if within_days && matches_bday {
                let (is_overdue, is_future) = todo_date_status(bday_date, app.today);
                todo_rows.push(TodoRow {
                    person_idx,
                    todo_idx: None,
                    item_idx: None,
                    date: bday_date.clone(),
                    person_name: person.name.clone(),
                    company: company_str.to_string(),
                    company_mapped,
                    country: country_str.to_string(),
                    how: "-".to_string(),
                    text: bday_text,
                    is_overdue,
                    is_future,
                    is_birthday: true,
                });
            }
        }

        if person.todo.is_empty() && birthday_info.is_none() {
            if query.is_empty() || matches_name || matches_company {
                people_rows.push(TodoRow {
                    person_idx,
                    todo_idx: None,
                    item_idx: None,
                    date: String::new(),
                    person_name: person.name.clone(),
                    company: person
                        .company
                        .as_deref()
                        .map(|c| company_display_name(c, &app.companies))
                        .unwrap_or_default(),
                    company_mapped,
                    country: person.country.clone().unwrap_or_default(),
                    how: String::new(),
                    text: String::new(),
                    is_overdue: false,
                    is_future: false,
                    is_birthday: false,
                });
            }
            continue;
        }

        for (todo_idx, todo) in person.todo.iter().enumerate() {
            if let Some(ref end_str) = end_date_str {
                if todo.date > *end_str {
                    continue;
                }
            }
            if !query.is_empty() {
                let matches_text = search_matches(&todo.text, query);
                if !matches_name && !matches_company && !matches_text {
                    continue;
                }
            }
            let (is_overdue, is_future) = todo_date_status(&todo.date, app.today);
            todo_rows.push(TodoRow {
                person_idx,
                todo_idx: Some(todo_idx),
                item_idx: None,
                date: todo.date.clone(),
                person_name: person.name.clone(),
                company: company_str.to_string(),
                company_mapped,
                country: country_str.to_string(),
                how: todo.how.clone(),
                text: todo.text.clone(),
                is_overdue,
                is_future,
                is_birthday: false,
            });
        }
    }
    for (item_idx, item) in app.items.iter().enumerate() {
        if item.status != ItemStatus::Todo {
            continue;
        }
        if let Some(ref end_str) = end_date_str {
            if item.date > *end_str {
                continue;
            }
        }
        if !query.is_empty() && !search_matches(&item.text, query) {
            continue;
        }
        let (is_overdue, is_future) = todo_date_status(&item.date, app.today);
        todo_rows.push(TodoRow {
            person_idx: 0,
            todo_idx: None,
            item_idx: Some(item_idx),
            date: item.date.clone(),
            person_name: "-".to_string(),
            company: "-".to_string(),
            company_mapped: false,
            country: "-".to_string(),
            how: item.how.clone(),
            text: item.text.clone(),
            is_overdue,
            is_future,
            is_birthday: false,
        });
    }
    todo_rows.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then_with(|| a.person_name.cmp(&b.person_name))
            .then_with(|| a.text.cmp(&b.text))
    });
    people_rows.sort_by(|a, b| {
        a.person_name
            .cmp(&b.person_name)
            .then_with(|| a.company.cmp(&b.company))
    });
    todo_rows.extend(people_rows);
    todo_rows
}

pub fn normalize_table_selection(app: &mut App) {
    let len = due_todos(app).len();
    table_normalize(&mut app.table_state, len);
}

fn select_next_row(app: &mut App) {
    let len = due_todos(app).len();
    table_select_next(&mut app.table_state, len);
}

fn select_prev_row(app: &mut App) {
    let len = due_todos(app).len();
    table_select_prev(&mut app.table_state, len);
}

fn page_down_rows(app: &mut App) {
    let len = due_todos(app).len();
    table_page_down(
        &mut app.table_state,
        len,
        app.tui_config.effective_page_size(),
    );
}

fn page_up_rows(app: &mut App) {
    let len = due_todos(app).len();
    table_page_up(
        &mut app.table_state,
        len,
        app.tui_config.effective_page_size(),
    );
}

fn select_first_row(app: &mut App) {
    let len = due_todos(app).len();
    table_select_first(&mut app.table_state, len);
}

fn select_last_row(app: &mut App) {
    let len = due_todos(app).len();
    table_select_last(&mut app.table_state, len);
}

pub fn help_entries(page_size: usize) -> (&'static str, Vec<(&'static str, String)>) {
    let page_desc = format!("Move selection up/down {page_size} rows");
    (
        "TODOs & People Listing",
        vec![
            ("Up / k", "Move selection up one row".to_string()),
            ("Down / j", "Move selection down one row".to_string()),
            ("PageUp / PageDown", page_desc),
            ("Home / End", "Jump to first / last row".to_string()),
            (
                "Enter",
                "Open Person Detail & Edit view for selected row".to_string(),
            ),
            (
                "/",
                "Start live search (Up/Down/PgUp/PgDn navigate while typing)".to_string(),
            ),
            ("m / Tab", "Switch to Meetups listing".to_string()),
            ("Ctrl+G", "Open view switcher popup".to_string()),
            ("p", "Postpone selected TODO".to_string()),
            ("Ctrl+A", "Create a new item in items/".to_string()),
            ("d", "Delete selected TODO (with confirmation)".to_string()),
            ("h", "Show / close this help window".to_string()),
            ("q", "Quit the application".to_string()),
        ],
    )
}

fn open_new_item(app: &mut App) {
    app.status_message = None;
    app.item_modal = Some(StandaloneItemModal::for_new(app.today));
}

pub fn handle_todo_list_key(app: &mut App, key: KeyEvent) {
    app.error_message = None;
    if key.code == KeyCode::Char('a') && key.modifiers.contains(KeyModifiers::CONTROL) {
        open_new_item(app);
        return;
    }
    if app.search_active {
        match key.code {
            KeyCode::Enter => {
                app.search_active = false;
            }
            KeyCode::Esc => {
                app.search_query.clear();
                app.search_active = false;
                normalize_table_selection(app);
            }
            KeyCode::Down => {
                select_next_row(app);
            }
            KeyCode::Up => {
                select_prev_row(app);
            }
            KeyCode::PageDown => {
                page_down_rows(app);
            }
            KeyCode::PageUp => {
                page_up_rows(app);
            }
            KeyCode::Home => {
                select_first_row(app);
            }
            KeyCode::End => {
                select_last_row(app);
            }
            KeyCode::Backspace => {
                app.search_query.pop();
                normalize_table_selection(app);
            }
            KeyCode::Char(c) => {
                app.search_query.push(c);
                normalize_table_selection(app);
            }
            _ => {}
        }
        return;
    }

    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
        }
        KeyCode::Down | KeyCode::Char('j') => {
            select_next_row(app);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            select_prev_row(app);
        }
        KeyCode::PageDown => {
            page_down_rows(app);
        }
        KeyCode::PageUp => {
            page_up_rows(app);
        }
        KeyCode::Home => {
            select_first_row(app);
        }
        KeyCode::End => {
            select_last_row(app);
        }
        KeyCode::Char('/') => {
            app.search_active = true;
        }
        KeyCode::Esc if !app.search_query.is_empty() => {
            app.search_query.clear();
            app.normalize_table_selection();
        }
        KeyCode::Char('d') => {
            let rows = due_todos(app);
            if let Some(selected) = app.table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    if let Some(todo_idx) = row.todo_idx {
                        app.delete_todo_modal = Some(DeleteTodoState {
                            person_idx: Some(row.person_idx),
                            todo_idx,
                            item_idx: None,
                            text: row.text.clone(),
                        });
                    } else if let Some(item_idx) = row.item_idx {
                        app.delete_todo_modal = Some(DeleteTodoState {
                            person_idx: None,
                            todo_idx: 0,
                            item_idx: Some(item_idx),
                            text: row.text.clone(),
                        });
                    }
                }
            }
        }
        KeyCode::Char('p') => {
            let rows = due_todos(app);
            if let Some(selected) = app.table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    if let Some(todo_idx) = row.todo_idx {
                        app.postpone_modal = Some(PostponeState {
                            person_idx: Some(row.person_idx),
                            todo_idx,
                            item_idx: None,
                            selected: 0,
                            custom_days: String::new(),
                        });
                    } else if let Some(item_idx) = row.item_idx {
                        app.postpone_modal = Some(PostponeState {
                            person_idx: None,
                            todo_idx: 0,
                            item_idx: Some(item_idx),
                            selected: 0,
                            custom_days: String::new(),
                        });
                    }
                }
            }
        }
        KeyCode::Char('m') => {
            app.status_message = None;
            app.error_message = None;
            app.screen = Screen::MeetupsList;
            app.normalize_meetups_selection();
        }
        KeyCode::Tab => {
            app.error_message = None;
            app.cycle_list(true);
        }
        KeyCode::BackTab => {
            app.error_message = None;
            app.cycle_list(false);
        }
        KeyCode::Enter => {
            let rows = due_todos(app);
            if let Some(selected) = app.table_state.selected() {
                if let Some(row) = rows.get(selected) {
                    if let Some(item_idx) = row.item_idx {
                        if let Some(item) = app.items.get(item_idx) {
                            app.status_message = None;
                            app.item_modal =
                                Some(StandaloneItemModal::for_existing(item_idx, item));
                        }
                    } else {
                        let person = app.people[row.person_idx].clone();
                        let state = DetailState::for_existing(row.person_idx, person, row.todo_idx);
                        app.status_message = None;
                        app.screen = Screen::PersonDetail(Box::new(state));
                    }
                }
            }
        }
        _ => {
            app.show_unknown_key_error(key);
        }
    }
}

pub fn draw_todo_list(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(area);

    let rows_data = due_todos(app);

    // Header
    let mut overdue_count = 0usize;
    let mut today_count = 0usize;
    let mut later_count = 0usize;
    for r in &rows_data {
        if r.date.is_empty() {
            continue;
        }
        if r.is_overdue {
            overdue_count += 1;
        } else if r.is_future {
            later_count += 1;
        } else {
            today_count += 1;
        }
    }
    let search_display = if app.search_active {
        format!(" | Search: {}_", app.search_query)
    } else if !app.search_query.is_empty() {
        format!(" | Filter: '{}'", app.search_query)
    } else {
        String::new()
    };
    let header_line = Line::from(vec![
        Span::raw(format!("CRM TODOs | Showing: {} | ", rows_data.len())),
        Span::styled(
            format!("Overdue: {overdue_count}"),
            todo_date_style_from_flags(true, false),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("Today: {today_count}"),
            todo_date_style_from_flags(false, false).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("Later: {later_count}"),
            todo_date_style_from_flags(false, true).add_modifier(Modifier::BOLD),
        ),
        Span::raw(search_display),
    ]);
    let header = Paragraph::new(header_line)
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title(" CRM TUI "));
    frame.render_widget(header, chunks[0]);

    // Table
    let selected_idx = app.table_state.selected();

    let table_rows: Vec<Row> = rows_data
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let is_selected = selected_idx == Some(idx);
            let date_style = if r.date.is_empty() {
                Style::default()
            } else {
                todo_date_style_from_flags(r.is_overdue, r.is_future)
            };
            let company_cell = if r.company == "-" || r.company.is_empty() {
                Cell::from(r.company.clone())
            } else {
                let mut company_line = highlight_matches(&r.company, &app.search_query);
                if r.company_mapped {
                    company_line.spans.insert(0, Span::raw("🏢 "));
                }
                Cell::from(company_line)
            };
            let mut name_line = highlight_matches(&r.person_name, &app.search_query);
            let name_cell = if r.is_birthday {
                name_line.spans.insert(0, Span::raw("🎂 "));
                Cell::from(name_line).style(Style::default().bg(Color::Magenta).fg(Color::White))
            } else {
                Cell::from(name_line)
            };
            let row = Row::new(vec![
                Cell::from(r.date.clone()).style(date_style),
                name_cell,
                company_cell,
                Cell::from(r.country.clone()),
                Cell::from(r.how.clone()),
                Cell::from(highlight_matches(&r.text, &app.search_query)),
            ]);
            if is_selected {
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
            Constraint::Length(11),
            Constraint::Length(20),
            Constraint::Length(16),
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Min(20),
        ],
    )
    .header(
        Row::new(vec!["Date", "Person", "Company", "Country", "How", "Task"]).style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    )
    .block(Block::default().borders(Borders::ALL).title(" Due TODOs "));

    frame.render_stateful_widget(table, chunks[1], &mut app.table_state);

    // Footer
    let footer_line = if let Some(msg) = &app.status_message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else if app.search_active {
        Line::from(
            "Search mode: type to filter | ↑/↓/PgUp/PgDn: Navigate | Enter: Apply | Esc: Clear",
        )
    } else {
        let step = app.tui_config.effective_page_size();
        Line::from(format!(
            "↑/↓: Navigate | PgUp/PgDn: ±{step} | Enter: Details | /: Search | m/Tab: Meetups | Ctrl+A: New | d: Delete | h: Help | q: Quit"
        ))
    };
    let footer = Paragraph::new(footer_line).wrap(Wrap { trim: true });
    frame.render_widget(footer, chunks[2]);
}
