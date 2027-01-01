use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::NaiveDate;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::Terminal;

use crm::tui::{App, DetailItem, Screen};
use crm::{
    read_companies, read_people, save_person, slugify_company_filename, slugify_person_filename,
    validate_company_filename, validate_person, validate_person_filename, Config, Event,
    LocationsConfig, PeopleConfig, Person, Todo, TuiConfig,
};

fn test_locations() -> LocationsConfig {
    LocationsConfig {
        countries: vec![
            "Canada".to_string(),
            "Israel".to_string(),
            "The Netherlands".to_string(),
            "USA".to_string(),
        ],
        states: vec!["California".to_string(), "New York".to_string()],
        cities: vec![
            "New York".to_string(),
            "San Francisco".to_string(),
            "Tel Aviv".to_string(),
        ],
    }
}

fn test_people_config() -> PeopleConfig {
    PeopleConfig {
        languages: vec![
            "English".to_string(),
            "Hebrew".to_string(),
            "Hungarian".to_string(),
            "Spanish".to_string(),
        ],
        technologies: vec![
            "AI".to_string(),
            "Cpp".to_string(),
            "Git".to_string(),
            "Golang".to_string(),
            "Postgres".to_string(),
            "Python".to_string(),
            "Rust".to_string(),
            "TypeScript".to_string(),
        ],
        relationships: vec![
            "Client".to_string(),
            "Family".to_string(),
            "Friend".to_string(),
            "Hosting".to_string(),
            "Organizer".to_string(),
            "Speaker".to_string(),
            "Sponsor".to_string(),
            "Student".to_string(),
        ],
        channels: vec![
            "Conference".to_string(),
            "Course".to_string(),
            "Email".to_string(),
            "Facebook".to_string(),
            "LinkedIn".to_string(),
            "Meeting".to_string(),
            "Meetup".to_string(),
            "Other".to_string(),
            "Phone".to_string(),
            "Teams".to_string(),
            "Telegram".to_string(),
            "Twitter".to_string(),
            "Zoom".to_string(),
            "WhatsApp".to_string(),
        ],
        statuses: vec![
            "Active".to_string(),
            "Bad".to_string(),
            "Dormant".to_string(),
            "Scheduled".to_string(),
            "Waiting".to_string(),
        ],
    }
}

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn make_temp_cm_dir(prefix: &str) -> PathBuf {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("crm-tui-test-{prefix}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("people")).expect("create temp people dir");
    dir
}

fn copy_valid_people_to(dst_cm: &std::path::Path) {
    let src_dir = std::path::Path::new("tests/data/valid/people");
    for entry in fs::read_dir(src_dir).expect("read valid people dir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.is_file() {
            let file_name = entry.file_name();
            fs::copy(&path, dst_cm.join("people").join(file_name)).expect("copy fixture");
        }
    }
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl_key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn type_str(app: &mut App, s: &str) {
    for ch in s.chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
}

fn render_to_string(app: &mut App) -> String {
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            out.push_str(buffer[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

#[test]
fn test_slugify_and_validate_filename() {
    assert_eq!(slugify_person_filename("Alice Smith"), "alice-smith.yaml");
    assert_eq!(
        slugify_person_filename("  Jean-Luc   Picard!  "),
        "jean-luc-picard.yaml"
    );
    assert_eq!(slugify_person_filename("José García"), "jose-garcia.yaml");
    assert_eq!(slugify_person_filename("Łukasz Żółć"), "lukasz-zolc.yaml");
    assert_eq!(
        slugify_person_filename("Jürgen Müller"),
        "jurgen-muller.yaml"
    );
    assert_eq!(slugify_person_filename("12345"), "");

    assert!(validate_person_filename("alice-smith.yaml").is_ok());
    assert!(validate_person_filename("skeleton.yaml").is_err());
    assert!(validate_person_filename("Alice_Smith.yaml").is_err());
    assert!(validate_person_filename("alice.yml").is_err());

    assert_eq!(slugify_company_filename("Acme 42"), "acme-42.yaml");
    assert_eq!(slugify_company_filename("12345"), "12345.yaml");
    assert!(validate_company_filename("acme-42.yaml").is_ok());
    assert!(validate_company_filename("12345.yaml").is_ok());
    assert!(validate_company_filename("skeleton.yaml").is_err());
    assert!(validate_company_filename("Acme_42.yaml").is_err());
}

#[test]
fn test_save_and_reload_person_roundtrip() {
    let tmp = make_temp_cm_dir("roundtrip");
    let filepath = tmp.join("people").join("jane-doe.yaml");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let person = Person {
        filename: filepath.to_string_lossy().to_string(),
        name: "Jane Doe".to_string(),
        title: Some("Staff Engineer".to_string()),
        city: Some("San Francisco".to_string()),
        state: Some("California".to_string()),
        country: Some("USA".to_string()),
        company: Some("Example Inc".to_string()),
        home: Some("https://janedoe.example.com".to_string()),
        birthday: None,
        linkedin: Some("https://linkedin.com/in/janedoe".to_string()),
        github: Some("janedoe".to_string()),
        gitlab: Some("janedoe_gl".to_string()),
        crates: Some("janedoe_crates".to_string()),
        facebook: Some("https://www.facebook.com/jane.doe".to_string()),
        technologies: vec!["Rust".to_string(), "Python".to_string()],
        relationships: Some(vec!["Client".to_string()]),
        status: "Active".to_string(),
        languages: vec!["English".to_string()],
        todo: vec![Todo {
            date: "2026.11.20".to_string(),
            how: "Email".to_string(),
            text: "Send proposal".to_string(),
        }],
        events: vec![Event {
            date: "2026.11.10".to_string(),
            how: "Zoom".to_string(),
            text: "Intro call".to_string(),
        }],
        comment: Some("Great conversation".to_string()),
    };

    let locations = test_locations();
    let people_config = test_people_config();
    save_person(&person, today, &locations, &people_config).expect("save valid person");
    let saved_yaml = fs::read_to_string(&filepath).expect("read saved yaml");
    let top_level_keys: Vec<&str> = saved_yaml
        .lines()
        .filter(|line| !line.starts_with(' ') && !line.starts_with('-') && line.contains(':'))
        .map(|line| line.split(':').next().unwrap())
        .collect();
    assert_eq!(
        top_level_keys,
        vec![
            "name",
            "birthday",
            "home",
            "linkedin",
            "title",
            "company",
            "city",
            "state",
            "country",
            "github",
            "gitlab",
            "crates",
            "facebook",
            "comment",
            "technologies",
            "languages",
            "relationships",
            "events",
            "status",
            "todo",
        ]
    );
    // Verify list items are indented by 2 spaces (and nested object fields by 4 spaces)
    assert!(saved_yaml.contains("technologies:\n  - Rust\n  - Python\n"));
    assert!(saved_yaml.contains("languages:\n  - English\n"));
    assert!(saved_yaml.contains("relationships:\n  - Client\n"));
    assert!(
        saved_yaml
            .contains("events:\n  - date: '2026.11.10'\n    how: Zoom\n    text: Intro call\n"),
        "Actual YAML:\n{saved_yaml}"
    );
    assert!(
        saved_yaml
            .contains("todo:\n  - date: '2026.11.20'\n    how: Email\n    text: Send proposal\n"),
        "Actual YAML:\n{saved_yaml}"
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload saved person");
    assert_eq!(reloaded.len(), 1);
    assert_eq!(reloaded[0], person);

    // Validation errors
    let mut bad = person.clone();
    bad.country = None;
    assert!(validate_person(&bad, today, &locations, &people_config).is_err());

    let mut future_ev = person.clone();
    future_ev.events.push(Event {
        date: "2026.11.25".to_string(),
        how: "Email".to_string(),
        text: "Future event".to_string(),
    });
    assert!(validate_person(&future_ev, today, &locations, &people_config).is_err());

    let mut bad_todo_date = person.clone();
    bad_todo_date.todo[0].date = "2026-11-20".to_string();
    assert!(validate_person(&bad_todo_date, today, &locations, &people_config).is_err());

    // Unsorted events fail validation; equal dates pass
    let mut unsorted_ev = person.clone();
    unsorted_ev.events.push(Event {
        date: "2026.11.01".to_string(),
        how: "Email".to_string(),
        text: "Earlier event after later event".to_string(),
    });
    assert!(validate_person(&unsorted_ev, today, &locations, &people_config).is_err());

    let mut equal_ev = person.clone();
    equal_ev.events.push(Event {
        date: "2026.11.10".to_string(),
        how: "Email".to_string(),
        text: "Same day second event".to_string(),
    });
    assert!(validate_person(&equal_ev, today, &locations, &people_config).is_ok());

    // Unsorted todos fail validation; equal dates pass
    let mut unsorted_todo = person.clone();
    unsorted_todo.todo.push(Todo {
        date: "2026.11.15".to_string(),
        how: "Email".to_string(),
        text: "Earlier todo after later todo".to_string(),
    });
    assert!(validate_person(&unsorted_todo, today, &locations, &people_config).is_err());

    let mut equal_todo = person.clone();
    equal_todo.todo.push(Todo {
        date: "2026.11.20".to_string(),
        how: "Email".to_string(),
        text: "Same day second todo".to_string(),
    });
    assert!(validate_person(&equal_todo, today, &locations, &people_config).is_ok());

    // Unknown language fails validation
    let mut bad_lang = person.clone();
    bad_lang.languages = vec!["Klingon".to_string()];
    assert!(validate_person(&bad_lang, today, &locations, &people_config).is_err());

    // Unknown technology fails validation
    let mut bad_tech = person.clone();
    bad_tech.technologies = vec!["COBOL".to_string()];
    assert!(validate_person(&bad_tech, today, &locations, &people_config).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

fn assert_todo_list_initial_rows(app: &App) {
    let rows = app.due_todos();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].date, "2026.11.10");
    assert_eq!(rows[0].person_name, "Alice Smith");
    assert!(rows[0].is_overdue);
    assert_eq!(rows[1].date, "2026.11.20");
    assert_eq!(rows[2].date, "2026.12.01");
    assert_eq!(rows[3].todo_idx, None);
    assert_eq!(rows[3].person_name, "Bob Jones");
}

fn assert_todo_list_search_and_esc(app: &mut App) {
    // Search filter via '/'
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "workshop");
    app.handle_key_event(key(KeyCode::Enter));
    let filtered = app.due_todos();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].text, "Follow up on Rust workshop proposal");

    // Render list view to verify no panics and expected text appears
    let rendered = render_to_string(app);
    assert!(rendered.contains("Alice Smith"));
    assert!(rendered.contains("Follow up on Rust workshop proposal"));
    assert!(!rendered.contains("+/-: Days"));

    // Pressing Esc in normal TodoList mode clears the applied filter without quitting
    assert!(!app.search_active);
    assert_eq!(app.search_query, "workshop");
    app.handle_key_event(key(KeyCode::Esc));
    assert!(!app.should_quit);
    assert!(app.error_message.is_none());
    assert!(app.search_query.is_empty());
    assert_eq!(app.due_todos().len(), 4);

    // Pressing Esc again when no filter is active does NOT quit the TUI; only 'q' quits
    app.handle_key_event(key(KeyCode::Esc));
    assert!(!app.should_quit);
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error popup
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn test_tui_list_navigation_days_and_search() {
    let tmp = make_temp_cm_dir("list");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    // Default TUI (todo_days = None) loads all 3 TODOs + Bob Jones (no TODOs) = 4 rows
    let mut app = App::with_today(&tmp, people, None, today);
    assert_todo_list_initial_rows(&app);

    // '+' and '-' are not active keybindings on the listing page -> show Error popup, dismissed with Esc
    app.handle_key_event(key(KeyCode::Char('+')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('-')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    assert_eq!(app.todo_days, None);
    assert_eq!(app.due_todos().len(), 4);

    // Step down and up with Down/Up keys
    assert_eq!(app.table_state.selected(), Some(0));
    app.handle_key_event(key(KeyCode::Down));
    assert_eq!(app.table_state.selected(), Some(1));
    app.handle_key_event(key(KeyCode::Up));
    assert_eq!(app.table_state.selected(), Some(0));

    assert_todo_list_search_and_esc(&mut app);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_enter_opens_detail_edit_and_saves_on_leave() {
    let tmp = make_temp_cm_dir("edit");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    // todo_days = Some(5) shows Alice's 2026.11.10 (todo_idx 1), 2026.11.20 (todo_idx 0), and Bob Jones (no TODO)
    let mut app = App::with_today(&tmp, people, Some(5), today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());
    let rows = app.due_todos();
    assert_eq!(rows.len(), 3);
    let first_todo_idx = rows[0].todo_idx.expect("first row is a todo");

    // Press Enter on the first row
    app.handle_key_event(key(KeyCode::Enter));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.name, "Alice Smith");
            assert_eq!(st.focused_item(), Some(DetailItem::Todo(first_todo_idx)));
        }
        other => panic!("Expected PersonDetail, got {other:?}"),
    }

    // Edit the focused TODO item (text field is focused by default in ItemEditor)
    app.handle_key_event(key(KeyCode::Enter));
    let rendered_modal = render_to_string(&mut app);
    assert!(rendered_modal.contains("Edit Item"));

    type_str(&mut app, " ASAP");
    // Close edit mode with Ctrl+S -> validates and updates draft, but does NOT auto-save to YAML yet
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());

    let reloaded_before_leave = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice_before_leave = reloaded_before_leave
        .iter()
        .find(|p| p.name == "Alice Smith")
        .unwrap();
    assert_eq!(alice_before_leave.todo[first_todo_idx].text, "Send invoice");

    // Also test validation error when entering a bad date, then Esc to revert
    app.handle_key_event(key(KeyCode::Char('e')));
    // Switch from Text -> Date via Tab, Tab (Text -> Status -> Date)
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    type_str(&mut app, "bad");
    // Press Ctrl+S to attempt committing -> validation fails
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    // Press Esc to dismiss error, then Esc + 'f' ("Forget about it") to revert and close edit mode
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));

    // Leave PersonDetail with Esc -> opens "Unsaved Person" popup
    app.handle_key_event(key(KeyCode::Esc));
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Unsaved Person"));
    assert!(popup.contains("Save before closing"));
    assert!(popup.contains("Keep editing"));
    assert!(popup.contains("Forget about it"));

    // "Keep editing" (Down + Enter) returns to PersonDetail without saving
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));

    // Leave PersonDetail with '<' -> "Save before closing" (s) saves changes to YAML and returns to TodoList
    app.handle_key_event(key(KeyCode::Char('<')));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded.iter().find(|p| p.name == "Alice Smith").unwrap();
    assert_eq!(alice.todo[first_todo_idx].text, "Send invoice ASAP");
    assert_eq!(alice.todo[first_todo_idx].date, "2026.11.10");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_complete_todo_moves_to_events_and_saves() {
    let tmp = make_temp_cm_dir("complete");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, Some(1), today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());
    assert_eq!(
        app.due_todos()
            .iter()
            .filter(|r| r.todo_idx.is_some())
            .count(),
        1
    );

    // Open Alice Smith's detail view (focused on 2026.11.10 "Send invoice")
    app.handle_key_event(key(KeyCode::Enter));
    // Space must NOT complete TODO (shows unknown key error, dismissed with Esc)
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    // Press 'x' to mark TODO as completed -> moves to events keeping its date and opens Edit Mode
    app.handle_key_event(key(KeyCode::Char('x')));
    // Save and close Edit Mode with Ctrl+S
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());

    // Return to TodoListView -> prompts to save; press 's' to save and return
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    assert_eq!(
        app.due_todos()
            .iter()
            .filter(|r| r.todo_idx.is_some())
            .count(),
        0
    );

    // Verify persisted on disk (sorted ascending by event date)
    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded.iter().find(|p| p.name == "Alice Smith").unwrap();
    assert_eq!(alice.todo.len(), 1);
    let last_event = alice.events.last().expect("alice has events");
    assert_eq!(last_event.date, "2026.11.10");
    assert_eq!(last_event.text, "Send invoice");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_create_new_person_file() {
    let tmp = make_temp_cm_dir("newperson");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());
    app.screen = Screen::PeopleList;
    // Press Ctrl+A to open NewPersonView
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewPerson(_)));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("New Person"));

    // Focus is initially on Name -> press Enter, type "Dana White", press Enter
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Dana White");
    app.handle_key_event(key(KeyCode::Enter));

    // Verify filename auto-generated as "dana-white.yaml"
    if let Screen::NewPerson(st) = &app.screen {
        assert_eq!(st.draft_filename, "dana-white.yaml");
    } else {
        panic!("Expected NewPerson screen");
    }

    // Attempt Ctrl+S before filling required fields -> should show error popup, dismissed with Esc
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    let err_rendered = render_to_string(&mut app);
    assert!(err_rendered.contains("Error"));
    assert!(err_rendered.contains("Press Esc to dismiss."));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());

    // Navigate to Country and select "Canada"
    while !matches!(
        &app.screen,
        Screen::NewPerson(st) if st.focused_item() == Some(DetailItem::Country)
    ) {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "canada");
    app.handle_key_event(key(KeyCode::Enter));

    // Navigate to LinkedIn and enter URL
    while !matches!(
        &app.screen,
        Screen::NewPerson(st) if st.focused_item() == Some(DetailItem::Linkedin)
    ) {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "https://www.linkedin.com/in/danawhite");
    app.handle_key_event(key(KeyCode::Enter));

    // Press Ctrl+S to save new person
    app.handle_key_event(ctrl_key('s'));
    assert!(
        app.error_message.is_none(),
        "Unexpected error: {:?}",
        app.error_message
    );
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // Verify new file exists on disk and parses cleanly via read_people
    let expected_path = tmp.join("people").join("dana-white.yaml");
    assert!(expected_path.exists());
    let reloaded = read_people(tmp.to_str().unwrap()).expect("read people with new file");
    let dana = reloaded.iter().find(|p| p.name == "Dana White").unwrap();
    assert_eq!(dana.country.as_deref(), Some("Canada"));
    assert_eq!(
        dana.linkedin.as_deref(),
        Some("https://www.linkedin.com/in/danawhite")
    );
    assert_eq!(dana.status, "Active");

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_list_page_up_and_page_down() {
    let tmp = make_temp_cm_dir("paging");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    // Empty list handles PageDown and PageUp safely
    let mut empty_app = App::with_today(&tmp, vec![], None, today);
    empty_app.handle_key_event(key(KeyCode::PageDown));
    empty_app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(empty_app.table_state.selected(), None);

    // Build a person with 50 due TODO items
    let todos: Vec<Todo> = (0..50)
        .map(|i| Todo {
            date: "2026.11.18".to_string(),
            how: "Email".to_string(),
            text: format!("Task {i:02}"),
        })
        .collect();

    let person = Person {
        filename: tmp
            .join("people")
            .join("many-todos.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Many Todos".to_string(),
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        birthday: None,
        linkedin: Some("https://linkedin.com/in/many".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        technologies: vec!["Rust".to_string()],
        relationships: None,
        status: "Active".to_string(),
        languages: vec![],
        todo: todos,
        events: vec![],
        comment: None,
    };

    let mut app = App::with_today(&tmp, vec![person], None, today);
    assert_eq!(app.due_todos().len(), 50);
    assert_eq!(app.table_state.selected(), Some(0));

    // PageDown moves 20 lines down at a time and clamps at last index (49)
    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(20));

    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(40));

    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(49));

    // PageUp moves 20 lines up at a time and clamps at 0
    app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(app.table_state.selected(), Some(29));

    app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(app.table_state.selected(), Some(9));

    app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(app.table_state.selected(), Some(0));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("PgUp/PgDn: ±20"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_config_tui_page_size_parsing_and_paging() {
    // Missing [tui] section defaults to page_size = 20
    let cfg_default: Config = toml::from_str("").expect("parse minimal config");
    assert_eq!(cfg_default.tui.page_size, 20);
    assert_eq!(cfg_default.tui.effective_page_size(), 20);

    // Empty [tui] section defaults to page_size = 20
    let cfg_empty_tui: Config = toml::from_str("\n[tui]\n").expect("parse empty tui table");
    assert_eq!(cfg_empty_tui.tui.page_size, 20);

    // Custom page_size = 7
    let cfg_custom: Config = toml::from_str("\n[tui]\npage_size = 7\n").expect("parse custom tui");
    assert_eq!(cfg_custom.tui.page_size, 7);
    assert_eq!(cfg_custom.tui.effective_page_size(), 7);

    // Zero clamps to 1
    let cfg_zero = TuiConfig { page_size: 0 };
    assert_eq!(cfg_zero.effective_page_size(), 1);

    // Verify App uses configured page_size for PageDown, PageUp, and footer text
    let tmp = make_temp_cm_dir("custom-paging");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let todos: Vec<Todo> = (0..25)
        .map(|i| Todo {
            date: "2026.11.18".to_string(),
            how: "Email".to_string(),
            text: format!("Item {i:02}"),
        })
        .collect();
    let person = Person {
        filename: tmp
            .join("people")
            .join("custom-paging.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Custom Paging".to_string(),
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        birthday: None,
        linkedin: Some("https://linkedin.com/in/custom".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        technologies: vec!["Rust".to_string()],
        relationships: None,
        status: "Active".to_string(),
        languages: vec![],
        todo: todos,
        events: vec![],
        comment: None,
    };

    let mut app = App::with_config(&tmp, vec![person], None, today, cfg_custom.tui);
    assert_eq!(app.table_state.selected(), Some(0));

    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(7));

    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(14));

    app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(app.table_state.selected(), Some(7));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("PgUp/PgDn: ±7"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_save_person_stores_empty_fields() {
    let tmp = make_temp_cm_dir("empty-fields");
    let filepath = tmp.join("people").join("minimal-person.yaml");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let person = Person {
        filename: filepath.to_string_lossy().to_string(),
        name: "Minimal Person".to_string(),
        home: None,
        birthday: None,
        linkedin: Some("https://linkedin.com/in/minimal".to_string()),
        title: None,
        company: None,
        city: None,
        state: None,
        country: Some("Canada".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec![],
        languages: vec![],
        relationships: None,
        events: vec![Event {
            date: "2026.11.18".to_string(),
            how: "Email".to_string(),
            text: "Met online".to_string(),
        }],
        status: "Active".to_string(),
        todo: vec![],
    };

    save_person(&person, today, &test_locations(), &test_people_config())
        .expect("save minimal person");
    let saved_yaml = fs::read_to_string(&filepath).expect("read saved yaml");
    let top_level_keys: Vec<&str> = saved_yaml
        .lines()
        .filter(|line| !line.starts_with(' ') && !line.starts_with('-') && line.contains(':'))
        .map(|line| line.split(':').next().unwrap())
        .collect();

    assert_eq!(
        top_level_keys,
        vec![
            "name",
            "birthday",
            "home",
            "linkedin",
            "title",
            "company",
            "city",
            "state",
            "country",
            "github",
            "gitlab",
            "crates",
            "comment",
            "technologies",
            "languages",
            "relationships",
            "events",
            "status",
            "todo",
        ]
    );
    // Verify empty optional fields leave the value space blank (no `null`)
    assert!(!saved_yaml.contains(": null"));
    assert!(!saved_yaml.contains("facebook:"));
    assert!(saved_yaml.lines().any(|l| l == "home:"));
    assert!(saved_yaml.lines().any(|l| l == "title:"));
    assert!(saved_yaml.lines().any(|l| l == "relationships:"));
    assert!(saved_yaml.lines().any(|l| l == "    how: Email"));

    // Verify full round-trip compatibility with read_people
    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload minimal person");
    assert_eq!(reloaded.len(), 1);
    assert_eq!(reloaded[0], person);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_search_highlights_matching_text() {
    let tmp = make_temp_cm_dir("search-highlight");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    // todo_days = Some(5) shows Alice's "Follow up on Rust workshop proposal" and "Send invoice"
    let mut app = App::with_today(&tmp, people, Some(5), today);

    // Enter search mode and type "rust" (live typing before pressing Enter)
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "rust");

    let backend = TestBackend::new(120, 20);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();

    // Find the row containing "Follow up on Rust workshop proposal"
    let mut matched_row_y = None;
    let mut line_text = String::new();
    for y in 0..buffer.area.height {
        let mut row_str = String::new();
        for x in 0..buffer.area.width {
            row_str.push_str(buffer[(x, y)].symbol());
        }
        if row_str.contains("Follow up on Rust workshop proposal") {
            matched_row_y = Some(y);
            line_text = row_str;
            break;
        }
    }
    let y = matched_row_y.expect("expected matching todo row in rendered buffer");

    // Verify the letters of "Rust" are highlighted with Yellow background & Black foreground
    let rust_byte = line_text.find("Rust").expect("Rust substring");
    let rust_col = line_text[..rust_byte].chars().count();
    for offset in 0..4 {
        let cell = &buffer[((rust_col + offset) as u16, y)];
        assert_eq!(cell.bg, Color::Yellow, "expected yellow bg on matched char");
        assert_eq!(cell.fg, Color::Black, "expected black fg on matched char");
    }

    // Verify non-matching text ("Follow") on the same (selected) row has DarkGray bg, NOT Yellow
    let follow_byte = line_text.find("Follow").expect("Follow substring");
    let follow_col = line_text[..follow_byte].chars().count();
    for offset in 0..6 {
        let cell = &buffer[((follow_col + offset) as u16, y)];
        assert_eq!(
            cell.bg,
            Color::DarkGray,
            "expected selected row dark-gray bg on non-matched char"
        );
    }

    // Also verify person name / company highlight when typing "acme"
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "acme");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();
    let mut found_acme_highlight = false;
    for row_y in 0..buffer.area.height {
        let mut row_str = String::new();
        for x in 0..buffer.area.width {
            row_str.push_str(buffer[(x, row_y)].symbol());
        }
        if let Some(byte_pos) = row_str.find("Acme") {
            let col = row_str[..byte_pos].chars().count();
            if (0..4).all(|i| buffer[((col + i) as u16, row_y)].bg == Color::Yellow) {
                found_acme_highlight = true;
                break;
            }
        }
    }
    assert!(
        found_acme_highlight,
        "expected 'Acme' in company column to be highlighted"
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_search_mode_allows_up_down_and_page_navigation() {
    let tmp = make_temp_cm_dir("search-nav");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    // 30 "alpha" tasks and 10 "beta" tasks
    let mut todos = Vec::new();
    for i in 0..30 {
        todos.push(Todo {
            date: "2026.11.18".to_string(),
            how: "Email".to_string(),
            text: format!("Alpha task {i:02}"),
        });
    }
    for i in 0..10 {
        todos.push(Todo {
            date: "2026.11.18".to_string(),
            how: "Email".to_string(),
            text: format!("Beta task {i:02}"),
        });
    }

    let person = Person {
        filename: tmp
            .join("people")
            .join("search-nav.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Search Nav".to_string(),
        home: None,
        birthday: None,
        linkedin: Some("https://linkedin.com/in/searchnav".to_string()),
        title: None,
        company: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec!["Rust".to_string()],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: todos,
    };

    let mut app = App::with_config(&tmp, vec![person], None, today, TuiConfig { page_size: 10 });

    // Enter search mode and filter to the 30 "alpha" tasks
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "alpha");
    assert!(app.search_active);
    assert_eq!(app.due_todos().len(), 30);
    assert_eq!(app.table_state.selected(), Some(0));

    // Down & Up work while still in search mode
    app.handle_key_event(key(KeyCode::Down));
    assert_eq!(app.table_state.selected(), Some(1));
    assert!(app.search_active);

    app.handle_key_event(key(KeyCode::Up));
    assert_eq!(app.table_state.selected(), Some(0));
    assert!(app.search_active);

    // PageDown & PageUp use configured page_size (10) on the filtered list while in search mode
    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(10));
    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(20));
    app.handle_key_event(key(KeyCode::PageDown));
    assert_eq!(app.table_state.selected(), Some(29));
    app.handle_key_event(key(KeyCode::PageUp));
    assert_eq!(app.table_state.selected(), Some(19));
    assert!(app.search_active);

    // Continuing to type narrows the filter and clamps selection cleanly
    type_str(&mut app, " task 0");
    assert_eq!(app.due_todos().len(), 10);
    assert_eq!(app.table_state.selected(), Some(9));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_loads_all_todos_and_colors_future_items_blue() {
    let tmp = make_temp_cm_dir("all-todos-blue");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let person = Person {
        filename: tmp
            .join("people")
            .join("timeline.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Timeline Person".to_string(),
        home: None,
        birthday: None,
        linkedin: Some("https://linkedin.com/in/timeline".to_string()),
        title: None,
        company: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec!["Rust".to_string()],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: vec![
            Todo {
                date: "2026.11.17".to_string(),
                how: "Email".to_string(),
                text: "Overdue task".to_string(),
            },
            Todo {
                date: "2026.11.18".to_string(),
                how: "Email".to_string(),
                text: "Today task".to_string(),
            },
            Todo {
                date: "2026.11.19".to_string(),
                how: "Email".to_string(),
                text: "Tomorrow task".to_string(),
            },
            Todo {
                date: "2026.11.20".to_string(),
                how: "Email".to_string(),
                text: "Two days future task".to_string(),
            },
            Todo {
                date: "2027.01.15".to_string(),
                how: "Email".to_string(),
                text: "Far future task".to_string(),
            },
        ],
    };

    // Default TUI mode (todo_days = None) loads ALL 5 TODO items
    let mut app = App::with_today(&tmp, vec![person], None, today);
    let rows = app.due_todos();
    assert_eq!(rows.len(), 5);
    assert!(rows[0].is_overdue && !rows[0].is_future);
    assert!(!rows[1].is_overdue && !rows[1].is_future);
    assert!(!rows[2].is_overdue && rows[2].is_future);
    assert!(!rows[3].is_overdue && rows[3].is_future);
    assert!(!rows[4].is_overdue && rows[4].is_future);

    let backend = TestBackend::new(120, 20);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();

    let find_cell_fg = |needle: &str| -> Color {
        for y in 0..buffer.area.height {
            let mut row_str = String::new();
            for x in 0..buffer.area.width {
                row_str.push_str(buffer[(x, y)].symbol());
            }
            if let Some(byte_pos) = row_str.find(needle) {
                let col = row_str[..byte_pos].chars().count();
                return buffer[(col as u16, y)].fg;
            }
        }
        panic!("Did not find '{needle}' in rendered buffer");
    };

    // Overdue date is Red, today date is Green, future (tomorrow+) dates are Blue (task text is not Blue)
    assert_eq!(find_cell_fg("2026.11.17"), Color::Red);
    assert_eq!(find_cell_fg("2026.11.18"), Color::Green);
    assert_eq!(find_cell_fg("2026.11.19"), Color::Blue);
    assert_eq!(find_cell_fg("2026.11.20"), Color::Blue);
    assert_ne!(find_cell_fg("Two days future task"), Color::Blue);
    assert_eq!(find_cell_fg("2027.01.15"), Color::Blue);
    assert_ne!(find_cell_fg("Far future task"), Color::Blue);
    assert_ne!(find_cell_fg("Tomorrow task"), Color::Blue);

    let _ = fs::remove_dir_all(&tmp);
}

fn assert_meetups_list_navigation_and_render(app: &mut App) {
    let meetups = app.meetup_rows();
    assert_eq!(meetups.len(), 2);
    assert_eq!(
        (
            &meetups[0].date,
            &meetups[0].group,
            &meetups[0].company_name
        ),
        (
            &"2026.09.15".to_string(),
            &"Python NYC".to_string(),
            &"Acme Corp".to_string()
        )
    );
    assert_eq!(
        (
            &meetups[1].date,
            &meetups[1].group,
            &meetups[1].company_name
        ),
        (
            &"2026.10.20".to_string(),
            &"NYC Rustaceans".to_string(),
            &"Acme Corp".to_string()
        )
    );

    assert_eq!(app.meetups_table_state.selected(), Some(0));
    for (code, expected) in [
        (KeyCode::Down, Some(1)),
        (KeyCode::Up, Some(0)),
        (KeyCode::PageDown, Some(1)),
        (KeyCode::PageUp, Some(0)),
    ] {
        app.handle_key_event(key(code));
        assert_eq!(app.meetups_table_state.selected(), expected);
    }

    let rendered = render_to_string(app);
    for text in [
        "CRM Meetups | Total: 2",
        "Python NYC",
        "NYC Rustaceans",
        "Acme Corp",
    ] {
        assert!(rendered.contains(text));
    }
}

fn assert_tab_cycle_from_todo(app: &mut App) {
    let cycle = [
        Screen::MeetupsList,
        Screen::CompaniesList,
        Screen::EventsList,
        Screen::PeopleList,
        Screen::GoogleContactsList,
        Screen::TodoList,
    ];
    for expected in &cycle {
        app.handle_key_event(key(KeyCode::Tab));
        assert_eq!(
            std::mem::discriminant(&app.screen),
            std::mem::discriminant(expected)
        );
    }
}

#[test]
fn test_tui_meetups_view_and_switching() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app =
        App::with_today("tests/data/valid", people, None, today).with_companies(companies);
    assert!(matches!(app.screen, Screen::TodoList));

    app.handle_key_event(key(KeyCode::Char('m')));
    assert!(matches!(app.screen, Screen::MeetupsList));
    assert_meetups_list_navigation_and_render(&mut app);

    app.handle_key_event(key(KeyCode::Char('t')));
    assert!(matches!(app.screen, Screen::TodoList));

    assert_tab_cycle_from_todo(&mut app);

    app.handle_key_event(key(KeyCode::Char('m')));
    assert!(matches!(app.screen, Screen::MeetupsList));
    app.handle_key_event(key(KeyCode::Char('t')));
    assert!(matches!(app.screen, Screen::TodoList));
}

#[test]
fn test_tui_lists_and_searches_people_without_todos() {
    let tmp = make_temp_cm_dir("people-no-todos");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let make_person = |slug: &str, name: &str, company: Option<&str>, todos: Vec<Todo>| Person {
        filename: tmp
            .join("people")
            .join(format!("{slug}.yaml"))
            .to_string_lossy()
            .to_string(),
        name: name.to_string(),
        home: None,
        birthday: None,
        linkedin: Some(format!("https://linkedin.com/in/{slug}")),
        title: None,
        company: company.map(str::to_string),
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec!["Rust".to_string()],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: todos,
    };

    let people = vec![
        make_person("zoe-clark", "Zoe Clark", Some("Zephyr Labs"), vec![]),
        make_person(
            "alice-smith",
            "Alice Smith",
            Some("Acme Corp"),
            vec![Todo {
                date: "2026.11.18".to_string(),
                how: "Email".to_string(),
                text: "Send update".to_string(),
            }],
        ),
        make_person("bob-jones", "Bob Jones", None, vec![]),
    ];

    let mut app = App::with_today(&tmp, people, None, today);
    let rows = app.due_todos();

    // Order: TODO rows first (Alice), then people without TODOs sorted by name (Bob, Zoe)
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].person_name, "Alice Smith");
    assert_eq!(rows[0].todo_idx, Some(0));

    assert_eq!(rows[1].person_name, "Bob Jones");
    assert_eq!(rows[1].todo_idx, None);
    assert_eq!(rows[1].date, "");
    assert_eq!(rows[1].company, "");
    assert_eq!(rows[1].how, "");
    assert_eq!(rows[1].text, "");

    assert_eq!(rows[2].person_name, "Zoe Clark");
    assert_eq!(rows[2].todo_idx, None);
    assert_eq!(rows[2].date, "");
    assert_eq!(rows[2].company, "Zephyr Labs");
    assert_eq!(rows[2].how, "");
    assert_eq!(rows[2].text, "");

    // Search by company matches Zoe Clark (who has no TODOs)
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "zephyr");
    let filtered = app.due_todos();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].person_name, "Zoe Clark");
    assert_eq!(filtered[0].company, "Zephyr Labs");

    // Highlighting also works on matched no-TODO person row
    let backend = TestBackend::new(120, 20);
    let mut terminal = Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();
    let mut found_highlight = false;
    for y in 0..buffer.area.height {
        let mut row_str = String::new();
        for x in 0..buffer.area.width {
            row_str.push_str(buffer[(x, y)].symbol());
        }
        if let Some(byte_pos) = row_str.find("Zephyr") {
            let col = row_str[..byte_pos].chars().count();
            if (0..6).all(|i| buffer[((col + i) as u16, y)].bg == Color::Yellow) {
                found_highlight = true;
                break;
            }
        }
    }
    assert!(
        found_highlight,
        "expected 'Zephyr' in no-TODO person row to be highlighted"
    );

    // Exit search mode with Enter, then press Enter on Zoe Clark to open PersonDetail
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.name, "Zoe Clark");
        }
        other => panic!("Expected PersonDetail for Zoe Clark, got {other:?}"),
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_help_popup_on_h() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app =
        App::with_today("tests/data/valid", people, None, today).with_companies(companies);
    assert!(!app.show_help);

    // Pressing 'h' in TodoList opens the Help popup
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(app.show_help);
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Help — Keybindings"));
    assert!(rendered.contains("TODOs & People Listing"));
    assert!(rendered.contains("Switch to Meetups listing"));
    assert!(rendered.contains("Quit the application"));

    // Pressing 'q' while help is open closes help without quitting the app
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(!app.show_help);
    assert!(!app.should_quit);

    // Pressing 'h' in search mode types 'h' into the search query instead of opening help
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(!app.show_help);
    assert_eq!(app.search_query, "h");
    app.handle_key_event(key(KeyCode::Esc));

    // Pressing 'h' in MeetupsList shows Meetups help and closes on Esc
    app.handle_key_event(key(KeyCode::Char('m')));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(app.show_help);
    let rendered_meetups = render_to_string(&mut app);
    assert!(rendered_meetups.contains("Meetups Listing"));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(!app.show_help);
    assert!(matches!(app.screen, Screen::MeetupsList));

    // Pressing 'h' in PersonDetail shows Person Detail help and closes on 'h'
    app.handle_key_event(key(KeyCode::Char('t')));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(app.show_help);
    let rendered_detail = render_to_string(&mut app);
    assert!(rendered_detail.contains("Person Detail & Edit View"));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(!app.show_help);
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
}

#[test]
fn test_tui_detail_tab_add_edit_and_delete_todo() {
    let tmp = make_temp_cm_dir("detail-todo-ops");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");
    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let mut app = App::new(
        tmp.clone(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Open Alice Smith's detail view
    app.handle_key_event(key(KeyCode::Enter));
    let initial_todos = match &app.screen {
        Screen::PersonDetail(st) => st.draft.todo.len(),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };

    // Tab and BackTab cycle through detail sections
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::Up));

    // Press 'a' to add a new Todo and open ItemEditor
    app.handle_key_event(ctrl_key('a'));
    for ch in "Follow up".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(key(KeyCode::BackTab)); // Text -> How
    app.handle_key_event(key(KeyCode::Down)); // Select Conference
    app.handle_key_event(ctrl_key('s'));

    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.todo.len(), initial_todos + 1);
            assert!(st.draft.todo.iter().any(|t| t.text == "Follow up"));
        }
        other => panic!("Expected PersonDetail after adding todo, got {other:?}"),
    }

    // Press 'Del' then 'n' to cancel delete
    app.handle_key_event(key(KeyCode::Delete));
    let confirm_rendered = render_to_string(&mut app);
    assert!(confirm_rendered.contains("Confirm Delete") || confirm_rendered.contains("Delete"));
    app.handle_key_event(key(KeyCode::Char('n')));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.todo.len(), initial_todos + 1);
        }
        other => panic!("Expected PersonDetail after cancelling delete, got {other:?}"),
    }

    // Press 'Del' then 'y' to confirm delete
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.todo.len(), initial_todos);
        }
        other => panic!("Expected PersonDetail after deleting todo, got {other:?}"),
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_detail_modals_text_enums_and_event_editor() {
    let tmp = make_temp_cm_dir("detail-modals");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");

    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let mut app = App::new(
        tmp.clone(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Open Alice Smith's detail view
    app.handle_key_event(key(KeyCode::Enter));

    // 1. Text modal on Title: Home, End, Left, Right, Delete, Backspace, Char, Enter
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Title);
    }
    app.handle_key_event(key(KeyCode::Enter));
    let rendered_text = render_to_string(&mut app);
    assert!(rendered_text.contains("Title"));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Char('X')));
    app.handle_key_event(key(KeyCode::Esc));

    // 2. SingleEnum modal on City: Down, Up, filter typing, Backspace, Enter
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::City);
    }
    app.handle_key_event(key(KeyCode::Enter));
    let rendered_single = render_to_string(&mut app);
    assert!(rendered_single.contains("City"));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::Char('T')));
    app.handle_key_event(key(KeyCode::Char('e')));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter));

    // SingleEnum Esc cancel on Country
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Country);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // 3. MultiEnum modal on Technologies and Relationships
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Technologies);
    }
    app.handle_key_event(key(KeyCode::Enter));
    let rendered_multi = render_to_string(&mut app);
    assert!(rendered_multi.contains("Technologies"));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    if let Screen::PersonDetail(st) = &app.screen {
        if let Some(crm::tui::EditModal::MultiEnum { selected, .. }) = st.edit_modal.as_ref() {
            assert_eq!(*selected, 7);
        }
    }
    app.handle_key_event(key(KeyCode::PageUp));
    if let Screen::PersonDetail(st) = &app.screen {
        if let Some(crm::tui::EditModal::MultiEnum { selected, .. }) = st.edit_modal.as_ref() {
            assert_eq!(*selected, 0);
        }
    }
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Relationships);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    // 4. Add Event via 'a' on Event(0) + ItemEditor field cycling (Status, Date, How, Text) + channel cycling
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    let initial_events = match &app.screen {
        Screen::PersonDetail(st) => st.draft.events.len(),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };
    app.handle_key_event(ctrl_key('a'));
    // Currently on Text: type text, Tab -> Date, Tab -> How, BackTab -> Date, BackTab -> Text, BackTab -> How
    app.handle_key_event(key(KeyCode::Char('H')));
    app.handle_key_event(key(KeyCode::Char('i')));
    app.handle_key_event(key(KeyCode::Backspace));
    for ch in "i there".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(key(KeyCode::Tab)); // Status
    app.handle_key_event(key(KeyCode::Tab)); // Date
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Char('8')));
    app.handle_key_event(key(KeyCode::Tab)); // How
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Char('e')));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::BackTab)); // Date
    app.handle_key_event(key(KeyCode::BackTab)); // Status
    app.handle_key_event(key(KeyCode::BackTab)); // Text
    let rendered_item = render_to_string(&mut app);
    assert!(rendered_item.contains("Edit Item"));
    app.handle_key_event(ctrl_key('s'));

    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.events.len(), initial_events + 1);
            assert!(st.draft.events.iter().any(|e| e.text == "Hi there"));
        }
        other => panic!("Expected PersonDetail after adding event, got {other:?}"),
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_detail_all_fields_save_and_error_paths() {
    let tmp = make_temp_cm_dir("detail-all-fields");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");

    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let mut app = App::new(
        tmp.clone(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Open Meetups view with no companies to cover empty-meetups rendering
    app.handle_key_event(key(KeyCode::Char('m')));
    let empty_meetups = render_to_string(&mut app);
    assert!(empty_meetups.contains("Meetups"));
    app.handle_key_event(key(KeyCode::Char('t')));

    // Open Alice Smith's detail view
    app.handle_key_event(key(KeyCode::Enter));

    // Open & commit/cancel remaining detail fields
    for item in [
        DetailItem::Home,
        DetailItem::Company,
        DetailItem::Linkedin,
        DetailItem::Github,
        DetailItem::Gitlab,
        DetailItem::Crates,
        DetailItem::Comment,
        DetailItem::State,
        DetailItem::Todo(0),
        DetailItem::Event(0),
    ] {
        if let Screen::PersonDetail(st) = &mut app.screen {
            st.focus_item(item);
        }
        app.handle_key_event(key(KeyCode::Enter));
        let _ = render_to_string(&mut app);
        app.handle_key_event(key(KeyCode::Esc));
    }

    // Status SingleEnum
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Status);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));

    // Languages MultiEnum
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Languages);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    // Delete an Event
    let events_before = match &app.screen {
        Screen::PersonDetail(st) => st.draft.events.len(),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };
    if events_before > 0 {
        if let Screen::PersonDetail(st) = &mut app.screen {
            st.focus_item(DetailItem::Event(0));
        }
        app.handle_key_event(key(KeyCode::Delete));
        app.handle_key_event(key(KeyCode::Char('y')));
        if let Screen::PersonDetail(st) = &app.screen {
            assert_eq!(st.draft.events.len(), events_before - 1);
        }
    }

    // Ctrl+S valid save -> saves and exits to TodoList
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(app.error_message.is_none());
    assert!(app.status_message.is_none());
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    let saved_footer = render_to_string(&mut app);
    assert!(!saved_footer.contains("Saved changes to YAML."));

    // Re-open PersonDetail, then test navigation key hints and Ctrl+S invalid save (empty name)
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    app.handle_key_event(key(KeyCode::Down));
    assert!(app.status_message.is_none());
    let hints_footer = render_to_string(&mut app);
    assert!(hints_footer.contains("↑/↓: Navigate"));

    // Ctrl+S invalid save (empty name) -> stays on PersonDetail with error popup
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.name = String::new();
    }
    app.handle_key_event(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Cannot save:")));

    // Dismiss error popup -> restore valid name -> leave detail -> open NewPerson -> test duplicate filename error
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.name = "Alice Smith".to_string();
    }
    app.handle_key_event(key(KeyCode::Esc));
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    if let Screen::NewPerson(st) = &mut app.screen {
        st.draft.name = "Alice Smith".to_string();
        st.draft_filename = "alice-smith.yaml".to_string();
    }
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("already exists")));

    // Ctrl+C does NOT quit the app
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(!app.should_quit);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_new_person_help_filename_and_validation_revert() {
    let tmp = make_temp_cm_dir("new-person-help-and-revert");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");

    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let mut app = App::new(
        tmp.clone(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Open NewPerson form and press 'h' for help popup
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(app.show_help);
    let rendered_help = render_to_string(&mut app);
    assert!(rendered_help.contains("New Person Form"));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(!app.show_help);

    // Focus DetailItem::Filename and edit it, then test invalid filename error on Ctrl+S
    if let Screen::NewPerson(st) = &mut app.screen {
        st.focus_item(DetailItem::Filename);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Char('!')));
    app.handle_key_event(key(KeyCode::Enter));

    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());

    // Dismiss error popup -> leave NewPerson via Esc -> 'f' ("Forget about it") -> open Alice Smith
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    app.handle_key_event(key(KeyCode::Enter));

    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.city = None;
        st.draft.state = None;
        st.focus_item(DetailItem::City);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::State);
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // Trigger validation error on Name (clear name -> Enter -> error -> Esc reverts)
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Name);
    }
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..20 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    app.handle_key_event(key(KeyCode::Esc));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.draft.name, "Alice Smith");
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_edge_navigation_and_search_backspace() {
    let tmp = make_temp_cm_dir("edge-nav");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");

    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let companies = read_companies("tests/data/valid");
    let mut app = App::new(
        tmp.clone(),
        people,
        companies,
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Search Backspace and ignored key
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Char('a')));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Backspace));
    assert_eq!(app.search_query, "");
    app.handle_key_event(key(KeyCode::Esc));

    // MeetupsList navigation clamping, PageUp/PageDown, and 'q'
    app.handle_key_event(key(KeyCode::Char('m')));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));

    // PersonDetail: Tab from Fields -> Todos, BackTab from Events -> Todos -> Fields
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Name);
    }
    app.handle_key_event(key(KeyCode::Tab)); // Fields -> Todos
    app.handle_key_event(key(KeyCode::Tab)); // Todos -> Events
    app.handle_key_event(key(KeyCode::BackTab)); // Events -> Todos
    app.handle_key_event(key(KeyCode::BackTab)); // Todos -> Fields

    // 'Del' on non-item is a no-op; 'a' on Event(0) adds Event; ConfirmDelete for Event
    app.handle_key_event(key(KeyCode::Delete));
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::BackTab)); // Text -> How
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Tab)); // How -> Text
    for ch in "Met up".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(ctrl_key('s'));

    // ConfirmDelete popup for Event
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    app.handle_key_event(key(KeyCode::Delete));
    let del_ev = render_to_string(&mut app);
    assert!(del_ev.contains("Event"));
    app.handle_key_event(key(KeyCode::Esc));

    // Enter on Todo(0) opens ItemEditor; Esc with no changes exits without confirmation
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Todo(0));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
    }

    // Leave PersonDetail -> prompts to save; press 'f' to discard and return to TodoList
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    app.handle_key_event(key(KeyCode::Char('m')));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_list_home_and_end_navigation() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app =
        App::with_today("tests/data/valid", people, None, today).with_companies(companies);

    let total_todos = app.due_todos().len();
    assert!(total_todos >= 2);
    assert_eq!(app.table_state.selected(), Some(0));

    // Normal mode End / Home in TodoList
    app.handle_key_event(key(KeyCode::End));
    assert_eq!(app.table_state.selected(), Some(total_todos - 1));
    app.handle_key_event(key(KeyCode::Home));
    assert_eq!(app.table_state.selected(), Some(0));

    // Search mode End / Home in TodoList
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Char('a')));
    let filtered_len = app.due_todos().len();
    assert!(filtered_len >= 2);
    app.handle_key_event(key(KeyCode::End));
    assert_eq!(app.table_state.selected(), Some(filtered_len - 1));
    app.handle_key_event(key(KeyCode::Home));
    assert_eq!(app.table_state.selected(), Some(0));
    app.handle_key_event(key(KeyCode::Esc));

    // End / Home in MeetupsList
    app.handle_key_event(key(KeyCode::Char('m')));
    let total_meetups = app.meetup_rows().len();
    assert!(total_meetups >= 2);
    app.handle_key_event(key(KeyCode::End));
    assert_eq!(app.meetups_table_state.selected(), Some(total_meetups - 1));
    app.handle_key_event(key(KeyCode::Home));
    assert_eq!(app.meetups_table_state.selected(), Some(0));
}

#[test]
fn test_tui_item_editor_requires_min_visible_chars() {
    let tmp = make_temp_cm_dir("min-visible-chars");
    fs::copy(
        "tests/data/valid/people/alice-smith.yaml",
        tmp.join("people").join("alice-smith.yaml"),
    )
    .expect("copy alice-smith.yaml");

    let people = read_people(&tmp.to_string_lossy()).expect("read seeded people");
    let mut app = App::new(
        tmp.clone(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    // Open Alice Smith's detail view
    app.handle_key_event(key(KeyCode::Enter));
    let (initial_todos, initial_events) = match &app.screen {
        Screen::PersonDetail(st) => (st.draft.todo.len(), st.draft.events.len()),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };

    // 1. Add Todo with whitespace + fewer than 5 visible chars -> Enter shows error, Esc discards
    app.handle_key_event(ctrl_key('a'));
    for ch in "  a b c  ".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("at least 5 visible characters")));
    // Still in ItemEditor
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_some());
    }
    // First Esc dismisses the error popup; second Esc + 'f' reverts without saving
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert!(st.edit_modal.is_none());
            assert_eq!(st.draft.todo.len(), initial_todos);
        }
        other => panic!("Expected PersonDetail, got {other:?}"),
    }

    // 2. Add Event with < 5 visible chars -> immediate Esc cancels without saving
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    app.handle_key_event(ctrl_key('a'));
    for ch in "hey".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert!(st.edit_modal.is_none());
            assert_eq!(st.draft.events.len(), initial_events);
        }
        other => panic!("Expected PersonDetail, got {other:?}"),
    }

    // 3. Add Event with >= 5 visible chars but missing How -> Enter shows error, Esc cancels
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    app.handle_key_event(ctrl_key('a'));
    for ch in "Met at conf".chars() {
        app.handle_key_event(key(KeyCode::Char(ch)));
    }
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("select a channel for 'How'")));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert!(st.edit_modal.is_none());
            assert_eq!(st.draft.events.len(), initial_events);
        }
        other => panic!("Expected PersonDetail, got {other:?}"),
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_detail_page_and_home_end_navigation() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_config(
        "tests/data/valid",
        people,
        None,
        today,
        TuiConfig { page_size: 5 },
    );

    // Open Alice Smith's PersonDetail view
    app.handle_key_event(key(KeyCode::Enter));
    let total_items = match &app.screen {
        Screen::PersonDetail(st) => st.items().len(),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };
    assert!(total_items > 10);

    // Home jumps to index 0; End jumps to last item
    app.handle_key_event(key(KeyCode::Home));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.focus_idx, 0);
    }

    app.handle_key_event(key(KeyCode::PageDown));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.focus_idx, 5);
    }

    app.handle_key_event(key(KeyCode::PageUp));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.focus_idx, 0);
    }

    app.handle_key_event(key(KeyCode::End));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.focus_idx, total_items - 1);
    }

    // Also test Home / End / PageUp / PageDown on NewPerson
    app.handle_key_event(key(KeyCode::Esc));
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    let new_total = match &app.screen {
        Screen::NewPerson(st) => st.items().len(),
        other => panic!("Expected NewPerson, got {other:?}"),
    };
    app.handle_key_event(key(KeyCode::End));
    if let Screen::NewPerson(st) = &app.screen {
        assert_eq!(st.focus_idx, new_total - 1);
    }
    app.handle_key_event(key(KeyCode::PageUp));
    if let Screen::NewPerson(st) = &app.screen {
        assert_eq!(st.focus_idx, (new_total - 1).saturating_sub(5));
    }
    app.handle_key_event(key(KeyCode::Home));
    if let Screen::NewPerson(st) = &app.screen {
        assert_eq!(st.focus_idx, 0);
    }
}

#[test]
fn test_tui_item_editor_status_todo_and_done_saves_to_events() {
    let tmp = make_temp_cm_dir("item-status");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Alice Smith's detail view
    app.handle_key_event(key(KeyCode::Enter));
    let (initial_todos, initial_events) = match &app.screen {
        Screen::PersonDetail(st) => (st.draft.todo.len(), st.draft.events.len()),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };

    // Press 'a' -> opens unified Edit Item window defaulting Status to TODO
    app.handle_key_event(ctrl_key('a'));
    let modal_default = render_to_string(&mut app);
    assert!(modal_default.contains("Edit Item"));
    assert!(modal_default.contains("TODO"));

    type_str(&mut app, "Done via status");
    let modal_text_cursor = render_to_string(&mut app);
    assert!(modal_text_cursor.contains("Done via status"));
    app.handle_key_event(key(KeyCode::Home));
    let modal_text_home = render_to_string(&mut app);
    assert!(modal_text_home.contains("Done via status"));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::BackTab)); // Text -> How
    app.handle_key_event(key(KeyCode::Down)); // Select Conference
    app.handle_key_event(key(KeyCode::Tab)); // How -> Text
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    app.handle_key_event(key(KeyCode::Char(' '))); // Toggle TODO -> DONE
    let modal_done = render_to_string(&mut app);
    assert!(modal_done.contains("DONE"));

    // Enter on Status must NOT save/close; Ctrl+S saves and closes
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_some());
    }
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());

    // Item must be saved in events (and NOT in todo)
    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.todo.len(), initial_todos);
            assert_eq!(st.draft.events.len(), initial_events + 1);
            assert!(st.draft.events.iter().any(|e| e.text == "Done via status"));
        }
        other => panic!("Expected PersonDetail, got {other:?}"),
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_detail_multiline_and_wrapped_items_align_indent() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today("tests/data/valid", people, None, today);
    app.handle_key_event(key(KeyCode::Enter));

    // Set a multiline TODO and a long wrapping Event on Alice Smith
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.todo[0].text = "First line\nSecond line".to_string();
        st.draft.events[0].text =
            "Met at RustConf and discussed async runtime architecture, zero-copy parsing, and Rust training workshops for Q1 and Q2"
                .to_string();
    }

    let rendered = render_to_string(&mut app);
    let lines: Vec<&str> = rendered.lines().collect();

    let todo_first = lines
        .iter()
        .position(|l| l.contains("[TODO]") && l.contains("First line"))
        .expect("find first line of TODO");
    let todo_first_col = lines[todo_first]
        .find("First line")
        .expect("col of First line");
    let todo_second_col = lines[todo_first + 1]
        .find("Second line")
        .expect("Second line on next row");
    assert_eq!(todo_first_col, todo_second_col);

    let event_first = lines
        .iter()
        .position(|l| l.contains("[EVENT]") && l.contains("Met at RustConf"))
        .expect("find first line of Event");
    let event_first_col = lines[event_first]
        .find("Met at RustConf")
        .expect("col of Event text");
    // Second wrapped line of Event must start at the exact same column
    let event_second_line = lines[event_first + 1];
    let first_non_space = event_second_line
        .find(|c: char| !c.is_whitespace() && c != '│')
        .expect("wrapped text on second Event row");
    assert_eq!(event_first_col, first_non_space);

    // Date after [TODO] and [EVENT] must start at the exact same column
    let todo_date_col = lines[todo_first].find("2026.").expect("date on TODO row");
    let event_date_col = lines[event_first].find("2026.").expect("date on EVENT row");
    assert_eq!(todo_date_col, event_date_col);
}

#[test]
fn test_tui_detail_colors_todo_dates() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today("tests/data/valid", people, None, today);
    app.handle_key_event(key(KeyCode::Enter));

    // Seed Alice Smith's todos with overdue (2026.11.17), today (2026.11.18), and 2+ days future (2026.11.20)
    // and move focus off Todo(0) so highlight background/fg doesn't override date color.
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.todo = vec![
            Todo {
                date: "2026.11.17".to_string(),
                how: "Email".to_string(),
                text: "Overdue item".to_string(),
            },
            Todo {
                date: "2026.11.18".to_string(),
                how: "Email".to_string(),
                text: "Today item".to_string(),
            },
            Todo {
                date: "2026.11.20".to_string(),
                how: "Email".to_string(),
                text: "Future item".to_string(),
            },
        ];
        st.focus_item(DetailItem::Name);
    }

    let backend = TestBackend::new(120, 35);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer().clone();

    let find_cell_fg = |needle: &str| -> Color {
        for y in 0..buf.area.height {
            let row_str: String = (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect();
            if let Some(x) = row_str.find(needle) {
                return buf[(x as u16, y)].fg;
            }
        }
        panic!("Did not find '{needle}' in rendered buffer");
    };

    assert_eq!(find_cell_fg("2026.11.17"), Color::Red);
    assert_eq!(find_cell_fg("2026.11.18"), Color::Green);
    assert_eq!(find_cell_fg("2026.11.20"), Color::Blue);
}

#[test]
fn test_tui_detail_sorts_events_and_todos_together_oldest_first() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today("tests/data/valid", people, None, today);
    app.handle_key_event(key(KeyCode::Enter));

    // Seed interleaved event and todo dates on Alice Smith
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.draft.events = vec![
            Event {
                date: "2026.09.01".to_string(),
                how: "Email".to_string(),
                text: "First event".to_string(),
            },
            Event {
                date: "2026.10.15".to_string(),
                how: "Email".to_string(),
                text: "Second event".to_string(),
            },
        ];
        st.draft.todo = vec![
            Todo {
                date: "2026.10.01".to_string(),
                how: "Email".to_string(),
                text: "Middle todo".to_string(),
            },
            Todo {
                date: "2026.11.20".to_string(),
                how: "Email".to_string(),
                text: "Last todo".to_string(),
            },
        ];

        let timeline: Vec<DetailItem> = st
            .items()
            .into_iter()
            .filter(|it| matches!(it, DetailItem::Todo(_) | DetailItem::Event(_)))
            .collect();
        assert_eq!(
            timeline,
            vec![
                DetailItem::Event(0), // 2026.09.01
                DetailItem::Todo(0),  // 2026.10.01
                DetailItem::Event(1), // 2026.10.15
                DetailItem::Todo(1),  // 2026.11.20
            ]
        );
    } else {
        panic!("Expected PersonDetail");
    }
}

#[test]
fn test_tui_postpone_todo_preset_and_custom_days() {
    let tmp = make_temp_cm_dir("postpone");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // First row in TodoList is Alice Smith's overdue TODO: 2026.11.10 "Send invoice"
    assert_eq!(app.due_todos()[0].date, "2026.11.10");

    // 1. Press 'p' -> Esc cancels without changing date
    app.handle_key_event(key(KeyCode::Char('p')));
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Postpone TODO"));
    assert!(rendered.contains("Tomorrow (+1 day)"));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.postpone_modal.is_none());
    assert_eq!(app.due_todos()[0].date, "2026.11.10");

    // 2. Press 'p' then Enter (default preset: +1 day from max(today=2026.11.18, 2026.11.10) => 2026.11.19)
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    assert_eq!(
        app.status_message.as_deref(),
        Some("Postponed TODO to 2026.11.19.")
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded.iter().find(|p| p.name == "Alice Smith").unwrap();
    assert!(alice
        .todo
        .iter()
        .any(|t| t.text == "Send invoice" && t.date == "2026.11.19"));

    // 3. Open PersonDetail on Alice's future TODO (2026.11.20) and postpone by custom 10 days => 2026.11.30
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &mut app.screen {
        let future_idx = st
            .draft
            .todo
            .iter()
            .position(|t| t.date == "2026.11.20")
            .expect("find 2026.11.20 todo");
        st.focus_item(DetailItem::Todo(future_idx));
    }
    app.handle_key_event(key(KeyCode::Char('p')));
    type_str(&mut app, "10");
    let custom_rendered = render_to_string(&mut app);
    assert!(custom_rendered.contains("10|"));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    assert_eq!(
        app.status_message.as_deref(),
        Some("Postponed TODO to 2026.11.30.")
    );

    let reloaded2 = read_people(tmp.to_str().unwrap()).expect("reload people again");
    let alice2 = reloaded2.iter().find(|p| p.name == "Alice Smith").unwrap();
    assert!(alice2.todo.iter().any(|t| t.date == "2026.11.30"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_invalid_key_shows_error_popup() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app =
        App::with_today("tests/data/valid", people, None, today).with_companies(companies);

    // Invalid key in TodoList shows Error popup
    app.handle_key_event(key(KeyCode::Char('á')));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Unknown key 'á'")));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());

    // Invalid key in MeetupsList shows Error popup
    app.handle_key_event(key(KeyCode::Char('m')));
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Unknown key 'z'")));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('t')));

    // Pressing 'q' in PersonDetail (not mapped there) shows Error popup instead of quitting
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(!app.should_quit);
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Unknown key 'q'")));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.error_message.is_none());
}

#[test]
fn test_tui_new_person_esc_confirm_popup() {
    let tmp = make_temp_cm_dir("new-person-esc-confirm");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // 1. Open NewPerson -> Esc opens "Unsaved New Person" popup -> "Keep editing" (Down + Enter)
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Esc));
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Unsaved New Person"));
    assert!(popup.contains("Save before closing"));
    assert!(popup.contains("Keep editing"));
    assert!(popup.contains("Forget about it"));

    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::NewPerson(_)));

    // 2. "Forget about it" (Down, Down + Enter) discards draft and returns to PeopleList
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // 3. Open NewPerson, fill required fields, press Esc -> "Save before closing" (Enter on option 0)
    app.handle_key_event(ctrl_key('a'));
    if let Screen::NewPerson(st) = &mut app.screen {
        st.draft.name = "Eve Stone".to_string();
        st.draft_filename = "eve-stone.yaml".to_string();
        st.draft.country = Some("USA".to_string());
        st.draft.linkedin = None;
    }
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    assert!(tmp.join("people").join("eve-stone.yaml").exists());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_item_editor_multiline_text_and_roundtrip() {
    let tmp = make_temp_cm_dir("item-multiline");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Alice Smith -> add a new TODO with multi-line text using Enter
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Line one");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line two");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line three");

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Line one"));
    assert!(rendered.contains("Line two"));
    assert!(rendered.contains("Line three"));

    // Up moves to "Line two" so we can edit it directly
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::End));
    type_str(&mut app, "!");

    app.handle_key_event(key(KeyCode::BackTab)); // Text -> How
    app.handle_key_event(key(KeyCode::Down)); // Select Conference
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());

    // Leave PersonDetail to persist changes to disk (Esc -> 's' Save before closing)
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded.iter().find(|p| p.name == "Alice Smith").unwrap();
    assert!(alice
        .todo
        .iter()
        .any(|t| t.text == "Line one\nLine two!\nLine three"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_item_editor_esc_confirm_popup() {
    let tmp = make_temp_cm_dir("item-esc-confirm");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Alice Smith -> edit Todo(0)
    app.handle_key_event(key(KeyCode::Enter));
    let original_text = match &app.screen {
        Screen::PersonDetail(st) => st.draft.todo[0].text.clone(),
        other => panic!("Expected PersonDetail, got {other:?}"),
    };
    // 0. Esc without any changes closes ItemEditor immediately without confirmation popup
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
    }

    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " extra");

    // 1. Esc opens "Unsaved Item" popup; "Keep editing" (Down + Enter) returns to ItemEditor
    app.handle_key_event(key(KeyCode::Esc));
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Unsaved Item"));
    assert!(popup.contains("Save before closing"));
    assert!(popup.contains("Keep editing"));
    assert!(popup.contains("Forget about it"));

    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(matches!(
            st.edit_modal,
            Some(crm::tui::EditModal::ItemEditor { .. })
        ));
    }

    // 2. Esc -> "Forget about it" ('f') discards changes
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
        assert_eq!(st.draft.todo[0].text, original_text);
    }

    // 3. Edit again, Esc -> "Save before closing" (Enter on option 0) saves changes
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " saved");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
        assert_eq!(st.draft.todo[0].text, format!("{original_text} saved"));
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_person_birthday_edit_and_validation() {
    let tmp = make_temp_cm_dir("person-birthday");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Alice Smith and move focus to DetailItem::Birthday (index 1: Name -> Birthday)
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Down));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.items()[st.focus_idx], crm::tui::DetailItem::Birthday);
    } else {
        panic!("Expected PersonDetail");
    }

    // Invalid birthday format shows an error popup and does not save
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "1990.05.14");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Esc)); // cancel modal

    // Valid YYYY-MM-DD birthday updates draft (does not auto-save to YAML yet)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "1990-05-14");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.draft.birthday.as_deref(), Some("1990-05-14"));
    }
    let reloaded_before_leave = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice_before_leave = reloaded_before_leave
        .iter()
        .find(|p| p.name == "Alice Smith")
        .expect("find Alice Smith");
    assert_eq!(alice_before_leave.birthday, None);

    // Valid MM-DD birthday also updates draft, and saves to YAML when leaving PersonDetail
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..10 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "05-14");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.draft.birthday.as_deref(), Some("05-14"));
    }

    // Leave PersonDetail -> prompts to save -> 's' saves to YAML
    app.handle_key_event(key(KeyCode::Esc));
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Unsaved Person"));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded
        .iter()
        .find(|p| p.name == "Alice Smith")
        .expect("find Alice Smith");
    assert_eq!(alice.birthday.as_deref(), Some("05-14"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_search_deunicode_ascii_letters() {
    use crm::tui::{highlight_matches, search_matches};
    use ratatui::style::Color;

    assert!(search_matches("José García", "jose"));
    assert!(search_matches("José García", "garcia"));
    assert!(search_matches("Łukasz Żółć", "lukasz"));
    assert!(search_matches("Große Straße", "strasse"));
    assert!(search_matches("José García", "josé"));
    assert!(!search_matches("Jose Garcia", "josé"));

    let line = highlight_matches("José García", "jose");
    assert_eq!(line.spans.len(), 2);
    assert_eq!(line.spans[0].content.as_ref(), "José");
    assert_eq!(line.spans[0].style.bg, Some(Color::Yellow));
    assert_eq!(line.spans[1].content.as_ref(), " García");
    assert_eq!(line.spans[1].style.bg, None);

    let tmp = make_temp_cm_dir("search-deunicode");
    let people = vec![Person {
        filename: tmp
            .join("people/jose-garcia.yaml")
            .to_string_lossy()
            .to_string(),
        name: "José García".to_string(),
        birthday: None,
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: Some("Café Müller".to_string()),
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        technologies: vec![],
        relationships: None,
        status: "Active".to_string(),
        languages: vec![],
        todo: vec![Todo {
            date: "2026.11.20".to_string(),
            how: "Email".to_string(),
            text: "Send résumé draft".to_string(),
        }],
        events: vec![],
        comment: None,
    }];
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Search by ASCII name
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "jose");
    app.handle_key_event(key(KeyCode::Enter));
    assert_eq!(app.due_todos().len(), 1);
    assert!(render_to_string(&mut app).contains("José García"));

    // Search by ASCII company
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "muller");
    app.handle_key_event(key(KeyCode::Enter));
    assert_eq!(app.due_todos().len(), 1);

    // Search by ASCII todo text
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "resume");
    app.handle_key_event(key(KeyCode::Enter));
    assert_eq!(app.due_todos().len(), 1);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_shows_birthdays_among_todo_items() {
    let tmp = make_temp_cm_dir("birthdays-in-todos");
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let people = vec![
        Person {
            filename: tmp
                .join("people/alice-smith.yaml")
                .to_string_lossy()
                .to_string(),
            name: "Alice Smith".to_string(),
            birthday: Some("1990-11-22".to_string()),
            title: None,
            city: None,
            state: None,
            country: Some("USA".to_string()),
            company: Some("Acme".to_string()),
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            technologies: vec![],
            relationships: None,
            status: "Active".to_string(),
            languages: vec![],
            todo: vec![Todo {
                date: "2026.11.25".to_string(),
                how: "Email".to_string(),
                text: "Send follow up".to_string(),
            }],
            events: vec![],
            comment: None,
        },
        Person {
            filename: tmp
                .join("people/bob-jones.yaml")
                .to_string_lossy()
                .to_string(),
            name: "Bob Jones".to_string(),
            birthday: Some("1985-11-21".to_string()),
            title: None,
            city: None,
            state: None,
            country: Some("USA".to_string()),
            company: None,
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            technologies: vec![],
            relationships: None,
            status: "Active".to_string(),
            languages: vec![],
            todo: vec![],
            events: vec![],
            comment: None,
        },
    ];

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    let rows = app.due_todos();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].date, "2026.11.21");
    assert_eq!(rows[0].person_name, "Bob Jones");
    assert_eq!(rows[0].text, "Birthday (turning 41)");
    assert!(rows[0].todo_idx.is_none());
    assert!(rows[0].is_birthday);
    assert!(!rows[0].is_future);

    assert_eq!(rows[1].date, "2026.11.22");
    assert_eq!(rows[1].person_name, "Alice Smith");
    assert_eq!(rows[1].text, "Birthday (turning 36)");
    assert!(rows[1].is_birthday);
    assert!(rows[1].is_future);

    assert_eq!(rows[2].date, "2026.11.25");
    assert_eq!(rows[2].person_name, "Alice Smith");
    assert_eq!(rows[2].text, "Send follow up");
    assert!(rows[2].todo_idx.is_some());
    assert!(!rows[2].is_birthday);
    assert!(rows[2].is_future);

    let backend = ratatui::backend::TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).expect("create test terminal");
    terminal.draw(|frame| app.draw(frame)).expect("draw frame");
    let buffer = terminal.backend().buffer();
    let mut rendered = String::new();
    let mut found_magenta_bob = false;
    for y in 0..buffer.area.height {
        let mut row_str = String::new();
        for x in 0..buffer.area.width {
            let cell = &buffer[(x, y)];
            row_str.push_str(cell.symbol());
            if cell.symbol() == "B"
                && cell.bg == ratatui::style::Color::Magenta
                && cell.fg == ratatui::style::Color::White
            {
                found_magenta_bob = true;
            }
        }
        rendered.push_str(&row_str);
        rendered.push('\n');
    }
    assert!(
        found_magenta_bob,
        "expected birthday name with White text on Magenta background"
    );
    assert!(rendered.contains("🎂"));
    assert!(rendered.contains("Bob Jones"));
    assert!(rendered.contains("Birthday (turning 41)"));
    assert!(rendered.contains("Alice Smith"));
    assert!(rendered.contains("Birthday (turning 36)"));

    // Filtering by "birthday" shows only the two birthday rows
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "birthday");
    app.handle_key_event(key(KeyCode::Enter));
    assert_eq!(app.due_todos().len(), 2);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_person_detail_less_than_returns_to_list() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today("tests/data/valid", people, None, today);

    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));

    app.handle_key_event(key(KeyCode::Char('<')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
}

#[test]
fn test_tui_todo_list_shows_country_column() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today("tests/data/valid", people, None, today);

    let rows = app.due_todos();
    assert!(rows.iter().any(|r| r.country == "USA"));
    assert!(rows.iter().any(|r| r.country == "Israel"));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Country"));
    assert!(rendered.contains("USA"));
    assert!(rendered.contains("Israel"));
}

#[test]
fn test_tui_comment_multiline_textarea() {
    let tmp = make_temp_cm_dir("comment-textarea");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Alice Smith and focus Comment
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Comment);
    }

    // Open Comment editor and press Esc immediately with no changes -> closes without popup
    app.handle_key_event(key(KeyCode::Enter));
    let _ = render_to_string(&mut app);
    app.handle_key_event(key(KeyCode::Esc));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
    }

    // Open Comment editor, add newline + text, move Up to first line, edit first line, test Ctrl+C copy, Ctrl+S save
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter)); // newline
    type_str(&mut app, "Second line");
    // Select "line" with Shift+Left and press Ctrl+C -> passes through to TextArea (does not quit)
    for _ in 0..4 {
        app.handle_key_event(KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT));
    }
    app.handle_key_event(ctrl_key('c'));
    assert!(!app.should_quit);
    if let Screen::PersonDetail(st) = &app.screen {
        if let Some(crm::tui::EditModal::MultiLineText { textarea, .. }) = st.edit_modal.as_ref() {
            assert_eq!(textarea.yank_text(), "line");
        } else {
            panic!("Expected MultiLineText modal");
        }
    }
    assert_eq!(app.clipboard, "line");
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::End));
    type_str(&mut app, " (edited)");
    app.handle_key_event(ctrl_key('s'));

    assert!(app.error_message.is_none());
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.edit_modal.is_none());
        let comment = st.draft.comment.as_deref().unwrap_or("");
        assert!(comment.contains("(edited)\nSecond line"));
    }
    let detail_rendered = render_to_string(&mut app);
    assert!(detail_rendered.contains("Comment       : "));
    assert!(detail_rendered.contains(&format!("{}Second line", " ".repeat(16))));

    // Open an Event's ItemEditor TextArea and paste ("Ctrl+Y") the text copied from Comment
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Event(0));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::End));
    type_str(&mut app, " ");
    app.handle_key_event(ctrl_key('y'));
    app.handle_key_event(ctrl_key('s'));
    if let Screen::PersonDetail(st) = &app.screen {
        assert!(st.draft.events[0].text.ends_with(" line"));
    }

    // Leave PersonDetail to persist changes to disk (Esc -> 's' Save before closing)
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    let alice = reloaded
        .iter()
        .find(|p| p.name == "Alice Smith")
        .expect("find Alice Smith");
    assert!(alice
        .comment
        .as_deref()
        .unwrap_or("")
        .contains("(edited)\nSecond line"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_delete_person_requires_explicit_confirmation() {
    let tmp = make_temp_cm_dir("delete-person");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read people");
    let initial_count = people.len();
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());
    app.screen = Screen::PeopleList;
    crm::tui_people::normalize_people_selection(&mut app);

    let people_rows = crm::tui_people::people_rows(&app);
    let first_row_name = people_rows[0].name.clone();
    let first_row_file = app.people[people_rows[0].person_idx].filename.clone();

    // Pressing 'Del' opens Confirm Delete Person popup
    app.handle_key_event(key(KeyCode::Delete));
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Confirm Delete Person"));
    assert!(popup.contains(&first_row_name));
    assert!(app.delete_person_modal.is_some());

    // Pressing Enter or Space has no default action (keeps popup open and does not delete)
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.delete_person_modal.is_some());
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.delete_person_modal.is_some());
    assert!(std::path::Path::new(&first_row_file).exists());

    // Pressing 'n' cancels without deleting
    app.handle_key_event(key(KeyCode::Char('n')));
    assert!(app.delete_person_modal.is_none());
    assert_eq!(app.people.len(), initial_count);
    assert!(std::path::Path::new(&first_row_file).exists());

    // Pressing 'Del' then 'y' deletes the person from memory and removes the YAML file
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));
    assert!(app.delete_person_modal.is_none());
    assert!(app.error_message.is_none());
    assert_eq!(app.people.len(), initial_count - 1);
    assert!(!std::path::Path::new(&first_row_file).exists());
    assert_eq!(
        app.status_message.as_deref(),
        Some(format!("Deleted {first_row_name}.").as_str())
    );

    let reloaded = read_people(tmp.to_str().unwrap()).expect("reload people");
    assert_eq!(reloaded.len(), initial_count - 1);
    assert!(!reloaded.iter().any(|p| p.name == first_row_name));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_todo_list_header_shows_overdue_today_later_counts() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let people = vec![
        Person {
            filename: "alice.yaml".to_string(),
            name: "Alice".to_string(),
            birthday: None,
            title: None,
            company: None,
            status: "Active".to_string(),
            city: None,
            state: None,
            country: Some("USA".to_string()),
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            technologies: vec![],
            relationships: None,
            languages: vec![],
            comment: None,
            todo: vec![
                Todo {
                    date: "2026.11.10".to_string(),
                    how: "Email".to_string(),
                    text: "Overdue task 1".to_string(),
                },
                Todo {
                    date: "2026.11.17".to_string(),
                    how: "Email".to_string(),
                    text: "Overdue task 2".to_string(),
                },
                Todo {
                    date: "2026.11.18".to_string(),
                    how: "Email".to_string(),
                    text: "Today task".to_string(),
                },
            ],
            events: vec![],
        },
        Person {
            filename: "bob.yaml".to_string(),
            name: "Bob".to_string(),
            birthday: None,
            title: None,
            company: None,
            status: "Active".to_string(),
            city: None,
            state: None,
            country: Some("USA".to_string()),
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            technologies: vec![],
            relationships: None,
            languages: vec![],
            comment: None,
            todo: vec![
                Todo {
                    date: "2026.11.19".to_string(),
                    how: "Email".to_string(),
                    text: "Later task 1".to_string(),
                },
                Todo {
                    date: "2026.11.25".to_string(),
                    how: "Email".to_string(),
                    text: "Later task 2".to_string(),
                },
                Todo {
                    date: "2026.12.01".to_string(),
                    how: "Email".to_string(),
                    text: "Later task 3".to_string(),
                },
            ],
            events: vec![],
        },
        Person {
            filename: "charlie.yaml".to_string(),
            name: "Charlie".to_string(),
            birthday: None,
            title: None,
            company: None,
            status: "Active".to_string(),
            city: None,
            state: None,
            country: Some("USA".to_string()),
            home: None,
            linkedin: None,
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            technologies: vec![],
            relationships: None,
            languages: vec![],
            comment: None,
            todo: vec![],
            events: vec![],
        },
    ];

    let mut app = App::with_today("tests/data/valid", people, None, today);
    let rendered = render_to_string(&mut app);
    assert!(
        rendered.contains("CRM TODOs | Showing: 7 | Overdue: 2 | Today: 1 | Later: 3"),
        "unexpected header in:\n{rendered}"
    );

    // Search filter updates the counts to match the filtered rows
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "Bob");
    app.handle_key_event(key(KeyCode::Enter));
    let filtered = render_to_string(&mut app);
    assert!(
        filtered
            .contains("CRM TODOs | Showing: 3 | Overdue: 0 | Today: 0 | Later: 3 | Filter: 'Bob'"),
        "unexpected filtered header in:\n{filtered}"
    );
}

fn people_list_test_fixtures() -> Vec<Person> {
    use crm::Event;

    let base = |filename: &str, name: &str, status: &str, country: &str| Person {
        filename: filename.to_string(),
        name: name.to_string(),
        birthday: None,
        title: None,
        company: None,
        status: status.to_string(),
        city: None,
        state: None,
        country: Some(country.to_string()),
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        technologies: vec![],
        relationships: None,
        languages: vec![],
        comment: None,
        todo: vec![],
        events: vec![],
    };

    let mut alice = base("alice.yaml", "Alice", "Active", "Germany");
    alice.birthday = Some("1990-05-14".to_string());
    alice.company = Some("Acme Corp".to_string());
    alice.facebook = Some("https://www.facebook.com/alice".to_string());
    alice.todo = vec![
        Todo {
            date: "2026.12.01".to_string(),
            how: "Email".to_string(),
            text: "Later todo".to_string(),
        },
        Todo {
            date: "2026.11.20".to_string(),
            how: "Phone".to_string(),
            text: "Next todo".to_string(),
        },
    ];
    alice.events = vec![Event {
        date: "2026.10.01".to_string(),
        how: "Email".to_string(),
        text: "Old event".to_string(),
    }];

    let mut bob = base("bob.yaml", "Bob", "Dormant", "France");
    bob.birthday = Some("03-21".to_string());
    bob.company = Some("Beta LLC".to_string());
    bob.linkedin = Some("https://www.linkedin.com/in/bob".to_string());
    bob.events = vec![
        Event {
            date: "2026.09.01".to_string(),
            how: "Email".to_string(),
            text: "Earlier event".to_string(),
        },
        Event {
            date: "2026.11.15".to_string(),
            how: "LinkedIn".to_string(),
            text: "Latest event".to_string(),
        },
    ];

    let charlie = base("charlie.yaml", "Charlie", "Active", "Germany");
    vec![alice, bob, charlie]
}

fn assert_people_list_columns_and_render(app: &mut App) {
    use crm::tui_people::people_rows;

    let rows = people_rows(app);
    assert_eq!(rows.len(), 3);

    let expected = [
        (
            "Alice",
            "Acme Corp",
            "Germany",
            "Active",
            "Phone",
            true,
            true,
            false,
        ),
        (
            "Bob", "Beta LLC", "France", "Dormant", "LinkedIn", true, false, true,
        ),
        ("Charlie", "-", "Germany", "Active", "", false, false, false),
    ];
    for (row, (name, company, country, status, how, bday, fb, li)) in rows.iter().zip(expected) {
        assert_eq!(row.name, name);
        assert_eq!(row.company, company);
        assert_eq!(row.country, country);
        assert_eq!(row.status, status);
        assert_eq!(row.how, how);
        assert_eq!(row.has_birthday, bday);
        assert_eq!(row.has_facebook, fb);
        assert_eq!(row.has_linkedin, li);
    }

    let rendered = render_to_string(app);
    assert!(rendered.contains("CRM People | Showing: 3"));
    assert!(rendered.contains("FB"));
    assert!(rendered.contains("LI"));
    assert!(rendered.contains("Status"));

    let find_line = |name: &str| {
        rendered
            .lines()
            .find(|l| l.contains(name))
            .unwrap_or_else(|| panic!("{name} row"))
    };
    let alice_line = find_line("Alice");
    assert!(alice_line.contains("🎂") && alice_line.contains("✓") && alice_line.contains("Active"));
    let bob_line = find_line("Bob");
    assert!(bob_line.contains("🎂") && bob_line.contains("✓") && bob_line.contains("Dormant"));
    let charlie_line = find_line("Charlie");
    assert!(!charlie_line.contains("🎂") && !charlie_line.contains("✓"));

    let char_col = |line: &str, needle: &str| line[..line.find(needle).unwrap()].chars().count();
    assert!(char_col(alice_line, "✓") < char_col(bob_line, "✓"));
    assert_eq!(char_col(alice_line, "Alice"), char_col(bob_line, "Bob"));
    assert_eq!(
        char_col(alice_line, "Alice"),
        char_col(charlie_line, "Charlie")
    );
    for text in ["Acme Corp", "Germany", "Phone", "LinkedIn"] {
        assert!(rendered.contains(text));
    }
}

fn assert_people_list_filters_and_help(app: &mut App) {
    use crm::tui_people::people_rows;

    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "germ");
    let typing = render_to_string(app);
    assert!(typing.contains("CRM People | Showing: 2 | Name/Country/Status Search: germ_"));
    assert_eq!(people_rows(app).len(), 2);

    app.handle_key_event(key(KeyCode::Enter));
    let applied = render_to_string(app);
    assert!(applied.contains("CRM People | Showing: 2 | Name/Country/Status: 'germ'"));

    app.handle_key_event(key(KeyCode::Char('h')));
    let help = render_to_string(app);
    assert!(help.contains("People Listing"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(people_rows(app).len(), 3);
    assert!(matches!(app.screen, Screen::PeopleList));

    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "dorm");
    let status_typing = render_to_string(app);
    assert!(status_typing.contains("CRM People | Showing: 1 | Name/Country/Status Search: dorm_"));
    let status_rows = people_rows(app);
    assert_eq!(status_rows.len(), 1);
    assert_eq!(status_rows[0].name, "Bob");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(people_rows(app).len(), 3);

    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "alic");
    let name_typing = render_to_string(app);
    assert!(name_typing.contains("CRM People | Showing: 1 | Name/Country/Status Search: alic_"));
    let name_rows = people_rows(app);
    assert_eq!(name_rows.len(), 1);
    assert_eq!(name_rows[0].name, "Alice");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(people_rows(app).len(), 3);
}

fn assert_people_list_navigation_and_new_person(app: &mut App) {
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::PeopleList));

    app.handle_key_event(key(KeyCode::Char('a')));
    assert!(matches!(app.screen, Screen::PeopleList));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Unknown key 'a'")));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewPerson(_)));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(matches!(app.screen, Screen::PeopleList));

    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    app.handle_key_event(ctrl_key('a'));
    assert!(app.item_modal.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.item_modal.is_none());
}

#[test]
fn test_tui_people_list_columns_how_and_country_filter() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
    let mut app = App::with_today("tests/data/valid", people_list_test_fixtures(), None, today);

    // Shift+Tab twice from TodoList opens PeopleList (Todo -> GoogleContacts -> People)
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::PeopleList));

    assert_people_list_columns_and_render(&mut app);
    assert_people_list_filters_and_help(&mut app);
    assert_people_list_navigation_and_new_person(&mut app);
}

#[test]
fn test_tui_new_person_checks_existing_filename_and_allows_viewing() {
    let tmp = make_temp_cm_dir("new-person-existing");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read temp people");
    let today = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open NewPerson form and enter an existing person's name ("Alice Smith" -> alice-smith.yaml)
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewPerson(_)));

    app.handle_key_event(key(KeyCode::Enter)); // edit Name
    type_str(&mut app, "Alice Smith");
    app.handle_key_event(key(KeyCode::Enter)); // commits Name, computes filename, detects existing file

    let popup = render_to_string(&mut app);
    assert!(popup.contains("Person Already Exists"));
    assert!(popup.contains("people/alice-smith.yaml"));
    assert!(popup.contains("View existing person"));

    // Pressing Esc keeps editing the new person
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::NewPerson(_)));
    if let Screen::NewPerson(st) = &app.screen {
        assert!(st.edit_modal.is_none());
    }

    // Re-trigger via Filename field and choose "View existing person" (Enter on default option 0)
    app.handle_key_event(key(KeyCode::Down)); // focus Filename
    app.handle_key_event(key(KeyCode::Enter)); // open Filename modal (already alice-smith.yaml)
    app.handle_key_event(key(KeyCode::Enter)); // commits Filename -> triggers popup again
    app.handle_key_event(key(KeyCode::Enter)); // selects "View existing person"

    match &app.screen {
        Screen::PersonDetail(st) => {
            assert_eq!(st.draft.name, "Alice Smith");
        }
        other => panic!("Expected PersonDetail for existing person, got {other:?}"),
    }

    // Leaving PersonDetail returns back to NewPerson
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::NewPerson(_)));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_config_editor_and_renames() {
    let tmp = make_temp_cm_dir("config-editor");
    copy_valid_people_to(&tmp);
    let people = read_people(tmp.to_str().unwrap()).expect("read temp people");
    let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Switch to PeopleList, then open Config with Alt+c
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::PeopleList));

    let alt_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT);
    app.handle_key_event(alt_c);
    assert!(matches!(app.screen, Screen::Config(_)));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("tui.page_size"));
    assert!(rendered.contains("locations.countries"));

    // Unchanged Esc returns immediately to PeopleList
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::PeopleList));

    // Open Config again
    app.handle_key_event(alt_c);
    assert!(matches!(app.screen, Screen::Config(_)));

    // Edit tui.page_size (index 0): invalid value shows error, valid value updates draft
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    type_str(&mut app, "0");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Backspace));
    type_str(&mut app, "15");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_none());

    // Open locations.countries list editor (index 1)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    let list_view = render_to_string(&mut app);
    assert!(list_view.contains("Editing locations.countries"));

    // Adding duplicate "Canada" is rejected
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Canada");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("already exists")));
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Esc)); // cancel modal

    // Add "Brazil"
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Brazil");
    app.handle_key_event(key(KeyCode::Enter));

    // Delete "Brazil" (unused -> allowed)
    app.handle_key_event(key(KeyCode::Delete));

    // Filter for "USA" (used by valid people fixtures) and try to delete -> blocked!
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "USA");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Cannot remove 'USA'") && m.contains("used by")));
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error

    // Rename "USA" -> "United States"
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "United States");
    app.handle_key_event(key(KeyCode::Enter));

    // Close filter, close list editor
    app.handle_key_event(key(KeyCode::Esc)); // clears filter
    app.handle_key_event(key(KeyCode::Esc)); // back to Config overview

    // Esc with unsaved changes opens ConfirmClose; 'Esc' keeps editing
    app.handle_key_event(key(KeyCode::Esc));
    let confirm = render_to_string(&mut app);
    assert!(confirm.contains("Unsaved Config"));
    app.handle_key_event(key(KeyCode::Esc)); // Keep editing

    // Save with Ctrl+S -> returns to PeopleList, writes config.toml and updates people/*.yaml
    app.handle_key_event(ctrl_key('s'));
    assert!(matches!(app.screen, Screen::PeopleList));
    assert_eq!(app.tui_config.page_size, 15);
    assert!(app
        .locations
        .countries
        .contains(&"United States".to_string()));
    assert!(!app.locations.countries.contains(&"USA".to_string()));

    let saved_cfg = crm::read_app_config(tmp.to_str().unwrap()).expect("reload config.toml");
    assert_eq!(saved_cfg.tui.page_size, 15);
    assert!(saved_cfg
        .locations
        .countries
        .contains(&"United States".to_string()));

    let reloaded_people = read_people(tmp.to_str().unwrap()).expect("reload people");
    assert!(reloaded_people
        .iter()
        .any(|p| p.country.as_deref() == Some("United States")));
    assert!(!reloaded_people
        .iter()
        .any(|p| p.country.as_deref() == Some("USA")));

    let _ = fs::remove_dir_all(&tmp);
}

fn assert_companies_list_rows_and_render(app: &mut App) {
    use crm::tui_companies::company_rows;

    let rows = company_rows(app);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "Acme Corp");
    assert_eq!(rows[0].url, "https://acme.example.com");
    assert_eq!(rows[0].address, "123 Main St, New York, NY");
    assert_eq!(rows[0].meetups_count, 2);
    assert_eq!(rows[0].comments, "Main enterprise client");

    assert_eq!(rows[1].name, "Beta Systems");
    assert_eq!(rows[1].url, "https://betasystems.example.com");
    assert_eq!(rows[1].address, "-");
    assert_eq!(rows[1].meetups_count, 0);
    assert_eq!(rows[1].comments, "");

    let rendered = render_to_string(app);
    assert!(rendered.contains("CRM Companies | Showing: 2"));
    assert!(rendered.contains("Acme Corp"));
    assert!(rendered.contains("Beta Systems"));
    assert!(rendered.contains("Meetups"));
}

fn assert_companies_list_navigation_and_filter(app: &mut App) {
    use crm::tui_companies::company_rows;

    // Navigation
    app.handle_key_event(key(KeyCode::Down));
    assert_eq!(app.companies_table_state.selected(), Some(1));
    app.handle_key_event(key(KeyCode::Home));
    assert_eq!(app.companies_table_state.selected(), Some(0));
    app.handle_key_event(key(KeyCode::End));
    assert_eq!(app.companies_table_state.selected(), Some(1));
    app.handle_key_event(key(KeyCode::Up));
    assert_eq!(app.companies_table_state.selected(), Some(0));

    // Help popup
    app.handle_key_event(key(KeyCode::Char('h')));
    let help = render_to_string(app);
    assert!(help.contains("Companies Listing"));
    app.handle_key_event(key(KeyCode::Esc));

    // Filter with '/'
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "enterprise");
    let typing = render_to_string(app);
    assert!(typing.contains("CRM Companies | Showing: 1 | Search: enterprise_"));
    assert_eq!(company_rows(app).len(), 1);
    app.handle_key_event(key(KeyCode::Enter));
    let applied = render_to_string(app);
    assert!(applied.contains("CRM Companies | Showing: 1 | Filter: 'enterprise'"));

    // '/' -> Esc clears filter; Tab cycles back to TodoList
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(company_rows(app).len(), 2);
    assert!(matches!(app.screen, Screen::CompaniesList));
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::Char('t')));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
}

#[test]
fn test_tui_companies_list_columns_navigation_and_filter() {
    use crm::read_companies;

    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
    let mut app =
        App::with_today("tests/data/valid", vec![], None, today).with_companies(companies);

    // Tab twice from TodoList -> MeetupsList -> CompaniesList
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::MeetupsList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::CompaniesList));

    assert_companies_list_rows_and_render(&mut app);
    assert_companies_list_navigation_and_filter(&mut app);
}

#[test]
fn test_tui_company_detail_create_and_edit() {
    use crm::read_companies;
    use crm::tui_companies::company_rows;

    let tmp = make_temp_cm_dir("company-detail");
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::copy(
        "tests/data/valid/companies/acme-corp.yaml",
        tmp.join("companies/acme-corp.yaml"),
    )
    .unwrap();

    let companies = read_companies(tmp.to_str().unwrap());
    let today = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
    let mut app = App::with_today(&tmp, vec![], None, today).with_companies(companies);

    // Go to CompaniesList (Tab -> MeetupsList -> CompaniesList)
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Ctrl+A opens NewCompany
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewCompany(_)));

    // Edit Name* -> auto-derives gamma-42-labs.yaml
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Gamma 42 Labs");
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::NewCompany(st) = &app.screen {
        assert_eq!(st.draft_filename, "gamma-42-labs.yaml");
    }

    // Edit URL* (Name -> Filename -> URL)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "https://gamma.example.com");
    app.handle_key_event(key(KeyCode::Enter));

    // Edit Address
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Berlin");
    app.handle_key_event(key(KeyCode::Enter));

    // Add a meetup via 'a' (default field is Group*)
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Berlin Rust");
    app.handle_key_event(key(KeyCode::Tab)); // Group -> Comments (tui-textarea)
    type_str(&mut app, "Hosted monthly");
    app.handle_key_event(key(KeyCode::Enter)); // newline inside meetup Comments
    type_str(&mut app, "Line two");
    app.handle_key_event(ctrl_key('s'));

    // Save with Ctrl+S -> returns to CompaniesList
    app.handle_key_event(ctrl_key('s'));
    assert!(matches!(app.screen, Screen::CompaniesList));
    assert_eq!(company_rows(&app).len(), 2);
    assert!(tmp.join("companies/gamma-42-labs.yaml").exists());

    // Open Gamma Labs with Enter (index 1 after Acme Corp)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::CompanyDetail(_)));
    let detail_rendered = render_to_string(&mut app);
    assert!(detail_rendered.contains("Company Details"));
    if let Screen::CompanyDetail(st) = &app.screen {
        assert_eq!(
            st.draft.meetups[0].comments.as_deref(),
            Some("Hosted monthly\nLine two")
        );
    }

    // Edit multiline Comments, then press Esc -> Unsaved Company -> 'f' discards
    app.handle_key_event(key(KeyCode::Down)); // URL
    app.handle_key_event(key(KeyCode::Down)); // Address
    app.handle_key_event(key(KeyCode::Down)); // Comments
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Temp note");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Temp line two");
    app.handle_key_event(ctrl_key('s'));
    let rendered_multiline = render_to_string(&mut app);
    let cmt_line1 = rendered_multiline
        .lines()
        .find(|l| l.contains("Temp note"))
        .expect("Temp note line");
    let cmt_line2 = rendered_multiline
        .lines()
        .find(|l| l.contains("Temp line two"))
        .expect("Temp line two");
    assert_eq!(cmt_line1.find("Temp note"), cmt_line2.find("Temp line two"));
    app.handle_key_event(key(KeyCode::Esc));
    let confirm = render_to_string(&mut app);
    assert!(confirm.contains("Unsaved Company"));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Re-open Gamma Labs, delete meetup, edit multiline Comments, and save with Ctrl+S
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::End)); // Meetup(0)
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));
    app.handle_key_event(key(KeyCode::End)); // Comments
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Updated note");
    app.handle_key_event(key(KeyCode::Enter)); // newline inside company Comments
    type_str(&mut app, "Second line");
    app.handle_key_event(ctrl_key('s'));
    app.handle_key_event(ctrl_key('s'));
    assert!(matches!(app.screen, Screen::CompaniesList));

    let reloaded = read_companies(tmp.to_str().unwrap());
    let gamma = reloaded
        .iter()
        .find(|c| c.name == "Gamma 42 Labs")
        .expect("Gamma 42 Labs saved");
    assert_eq!(gamma.url, "https://gamma.example.com");
    assert_eq!(gamma.address.as_deref(), Some("Berlin"));
    assert_eq!(gamma.comments.as_deref(), Some("Updated note\nSecond line"));
    assert!(gamma.meetups.is_empty());

    let _ = fs::remove_dir_all(&tmp);
}

fn open_alice_company_picker(app: &mut App) {
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &mut app.screen {
        st.focus_item(DetailItem::Company);
    }
    app.handle_key_event(key(KeyCode::Enter));
}

fn assert_company_picker_selects_acme(app: &mut App) {
    open_alice_company_picker(app);
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    let modal = render_to_string(app);
    assert!(modal.contains("Acme Corp (acme-corp.yaml)"));
    for _ in 0..9 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(app, "acme");
    app.handle_key_event(key(KeyCode::Enter));
    let Screen::PersonDetail(st) = &app.screen else {
        panic!("Expected PersonDetail");
    };
    assert_eq!(st.draft.company.as_deref(), Some("acme-corp.yaml"));
    let detail_rendered = render_to_string(app);
    let company_line = detail_rendered
        .lines()
        .find(|l| l.contains("Company       :"))
        .expect("Company line in PersonDetail");
    assert!(
        company_line.contains("🏢")
            && company_line.contains("Acme Corp (https://acme.example.com)")
    );
    assert!(!detail_rendered.contains("Company       : acme-corp.yaml"));

    app.handle_key_event(ctrl_key('s'));
    assert!(matches!(app.screen, Screen::TodoList));
    let todo_rendered = render_to_string(app);
    let alice_todo_line = todo_rendered
        .lines()
        .find(|l| l.contains("Alice Smith"))
        .expect("Alice Smith row in TodoList");
    assert!(alice_todo_line.contains("🏢") && alice_todo_line.contains("Acme Corp"));
    assert!(!todo_rendered.contains("acme-corp.yaml"));

    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::PeopleList));
    let people_rendered = render_to_string(app);
    let alice_people_line = people_rendered
        .lines()
        .find(|l| l.contains("Alice Smith"))
        .expect("Alice Smith row in PeopleList");
    assert!(alice_people_line.contains("🏢") && alice_people_line.contains("Acme Corp"));
    assert!(!people_rendered.contains("acme-corp.yaml"));
}

fn assert_company_picker_free_text(app: &mut App) {
    open_alice_company_picker(app);
    type_str(app, "Custom Startup");
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::PersonDetail(st) = &app.screen {
        assert_eq!(st.draft.company.as_deref(), Some("Custom Startup"));
    }
    assert!(render_to_string(app).contains("Company       : Custom Startup"));

    app.handle_key_event(ctrl_key('s'));
    assert!(matches!(app.screen, Screen::PeopleList));
    let people_free = render_to_string(app);
    let alice_line = people_free
        .lines()
        .find(|l| l.contains("Alice Smith"))
        .expect("Alice Smith row in PeopleList");
    assert!(alice_line.contains("Custom Startup") && !alice_line.contains("🏢"));

    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::TodoList));
    let todo_free = render_to_string(app);
    assert!(todo_free.contains("Custom Startup") && !todo_free.contains("🏢 Custom Startup"));
}

fn assert_company_picker_creates_new_company(app: &mut App) {
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    open_alice_company_picker(app);
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewCompany(_)));

    app.handle_key_event(key(KeyCode::Enter));
    type_str(app, "Delta Co");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(app, "https://delta.example.com");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));

    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    assert!(render_to_string(app).contains("Delta Co (delta-co.yaml)"));
    app.handle_key_event(key(KeyCode::Enter));
    let Screen::PersonDetail(st) = &app.screen else {
        panic!("Expected PersonDetail");
    };
    assert_eq!(st.draft.company.as_deref(), Some("delta-co.yaml"));
    assert!(st.edit_modal.is_none());
}

#[test]
fn test_tui_person_company_picker_filename_and_free_text() {
    let tmp = make_temp_cm_dir("person-company-picker");
    copy_valid_people_to(&tmp);
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::copy(
        "tests/data/valid/companies/acme-corp.yaml",
        tmp.join("companies/acme-corp.yaml"),
    )
    .unwrap();

    let people = read_people(tmp.to_str().unwrap()).expect("read temp people");
    let companies = crm::read_companies(tmp.to_str().unwrap());
    let today = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();

    let mut app = App::with_today(&tmp, people, None, today)
        .with_companies(companies)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    assert_company_picker_selects_acme(&mut app);
    assert_company_picker_free_text(&mut app);
    assert_company_picker_creates_new_company(&mut app);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_view_jump_popup_ctrl_g() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let today = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
    let mut app =
        App::with_today("tests/data/valid", people, None, today).with_companies(companies);

    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // Ctrl+G opens Go to View popup with all 5 list views and hotkeys
    app.handle_key_event(ctrl_key('g'));
    assert!(app.view_jump_modal.is_some());
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Go to View"));
    assert!(popup.contains("[t] TODOs"));
    assert!(popup.contains("[m] Meetups"));
    assert!(popup.contains("[c] Companies"));
    assert!(popup.contains("[e] Events"));
    assert!(popup.contains("[p] People"));
    assert!(popup.contains("[g] Google Contacts"));

    // Down twice -> Companies -> Enter switches to CompaniesList
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.view_jump_modal.is_none());
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Ctrl+G on CompaniesList starts on Companies (index 2); Down -> Events -> Enter switches to EventsList
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::EventsList));

    // Hotkey 'm' in popup switches directly to MeetupsList
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('m')));
    assert!(app.view_jump_modal.is_none());
    assert!(matches!(app.screen, Screen::MeetupsList));

    // Ctrl+G then Esc cancels without switching
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.view_jump_modal.is_none());
    assert!(matches!(app.screen, Screen::MeetupsList));
}

#[test]
fn test_tui_company_coverage_modals_and_validation() {
    let tmp = make_temp_cm_dir("company-cov");
    fs::create_dir_all(tmp.join("companies")).unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let company_yaml = "name: Acme Corp\nurl: https://acme.example.com\nmeetups:\n- date: 2026.12.01\n  group: Rust\n";
    fs::write(tmp.join("companies/acme-corp.yaml"), company_yaml).unwrap();
    let companies = read_companies(tmp.to_str().unwrap());

    let mut app = App::with_today(&tmp, vec![], Some(2), today)
        .with_locations(test_locations())
        .with_companies(companies);

    // Switch to CompaniesList (Tab -> MeetupsList -> CompaniesList) -> NewCompany
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewCompany(_)));

    // Help popup on NewCompany
    app.handle_key_event(key(KeyCode::Char('h')));
    let help_new = render_to_string(&mut app);
    assert!(help_new.contains("New Company Form"));
    app.handle_key_event(key(KeyCode::Esc));

    // Validation errors on NewCompany: invalid filename, existing filename, empty name/url
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // Enter Name modal, exercise cursor keys (Left, Right, Home, End, Delete), submit empty -> error
    app.handle_key_event(key(KeyCode::Enter));
    let text_modal = render_to_string(&mut app);
    assert!(text_modal.contains("Edit Name"));
    type_str(&mut app, "ab");
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    type_str(&mut app, "Acme Corp");
    app.handle_key_event(key(KeyCode::Enter));

    // Filename is acme-corp.yaml -> saving reports already exists
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|e| e.contains("already exists")));
    app.handle_key_event(key(KeyCode::Esc));

    // Edit Filename manually to invalid -> error, then valid -> ok
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..14 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "Bad_File.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    for _ in 0..13 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "acme-2.yaml");
    app.handle_key_event(key(KeyCode::Enter));

    // Empty URL -> error on save, then set URL
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter)); // empty URL error
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    type_str(&mut app, "https://acme2.example.com");
    app.handle_key_event(key(KeyCode::Enter));

    // Add meetup via Ctrl+A, exercise full Tab/BackTab/Up/Down cycle, empty errors on Enter/Ctrl+S, then valid Enter save
    app.handle_key_event(ctrl_key('a'));
    // Group* is empty -> Enter and Ctrl+S give error
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    // Cycle Tab/BackTab through all 3 fields (Group -> Comments -> Date -> Group)
    app.handle_key_event(key(KeyCode::Tab)); // Group -> Comments
    app.handle_key_event(key(KeyCode::Tab)); // Comments -> Date
    app.handle_key_event(key(KeyCode::BackTab)); // Date -> Comments
    app.handle_key_event(key(KeyCode::BackTab)); // Comments -> Group
    app.handle_key_event(key(KeyCode::BackTab)); // Group -> Date
                                                 // Clear Date* -> Enter gives error
    for _ in 0..10 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    // Fill Date* and Group*, save with Enter on Date*, then delete meetup with 'd' + 'y'
    type_str(&mut app, "2026.12.15");
    app.handle_key_event(key(KeyCode::Down)); // Date -> Group
    type_str(&mut app, "Temp Meetup");
    let meetup_modal = render_to_string(&mut app);
    assert!(meetup_modal.contains("Edit Meetup"));
    app.handle_key_event(key(KeyCode::Up)); // Group -> Date
    app.handle_key_event(key(KeyCode::Enter)); // saves meetup
    app.handle_key_event(ctrl_key('a')); // open another new meetup and Esc to cancel
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));

    // Esc on NewCompany -> ConfirmClose popup: render, navigate, Keep editing, then Forget
    app.handle_key_event(key(KeyCode::Esc));
    let confirm_view = render_to_string(&mut app);
    assert!(confirm_view.contains("Save before closing"));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // Keep editing
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Open Acme Corp detail -> help, navigation, edit existing meetup, delete cancel, multiline render
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::CompanyDetail(_)));
    app.handle_key_event(key(KeyCode::Char('h')));
    let help_detail = render_to_string(&mut app);
    assert!(help_detail.contains("Company Detail & Edit View"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    // Edit existing meetup
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " Updated");
    app.handle_key_event(ctrl_key('s'));
    // Delete meetup -> cancel with 'n'
    app.handle_key_event(key(KeyCode::Delete));
    let del_view = render_to_string(&mut app);
    assert!(del_view.contains("Delete Meetup"));
    app.handle_key_event(key(KeyCode::Char('n')));

    // Comments multiline render
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Down)); // URL
    app.handle_key_event(key(KeyCode::Down)); // Address
    app.handle_key_event(key(KeyCode::Down)); // Comments
    app.handle_key_event(key(KeyCode::Enter));
    let ml_view = render_to_string(&mut app);
    assert!(ml_view.contains("Edit Comments"));
    app.handle_key_event(key(KeyCode::Esc));

    // Save via ConfirmClose 's'
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(matches!(app.screen, Screen::CompaniesList));

    let _ = fs::remove_dir_all(&tmp);
}

fn make_person(
    tmp: &std::path::Path,
    file: &str,
    name: &str,
    events: Vec<Event>,
    todo: Vec<Todo>,
) -> Person {
    Person {
        filename: tmp.join("people").join(file).to_string_lossy().to_string(),
        name: name.to_string(),
        birthday: None,
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        technologies: vec![],
        relationships: None,
        status: "Active".to_string(),
        languages: vec!["English".to_string()],
        todo,
        events,
        comment: None,
    }
}

#[test]
fn test_tui_people_and_companies_list_navigation_and_filter_keys() {
    let tmp = make_temp_cm_dir("list-nav-keys");
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::write(
        tmp.join("companies/alpha.yaml"),
        "name: Alpha\nurl: https://alpha.example.com\nmeetups: []\n",
    )
    .unwrap();
    fs::write(
        tmp.join("companies/beta.yaml"),
        "name: Beta\nurl: https://beta.example.com\nmeetups: []\n",
    )
    .unwrap();
    let companies = read_companies(tmp.to_str().unwrap());

    let p1 = make_person(&tmp, "alice.yaml", "Alice", vec![], vec![]);
    let p2 = make_person(&tmp, "bob.yaml", "Bob", vec![], vec![]);
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, vec![p1, p2], Some(1), today).with_companies(companies);

    // Go to PeopleList (BackTab twice from TodoList)
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::PeopleList));

    // Normal mode navigation on PeopleList
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));

    // Filter mode navigation on PeopleList
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "u");
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter));

    // Switch to CompaniesList via Ctrl+G -> 'c'
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Normal mode navigation on CompaniesList
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));

    // Filter mode navigation on CompaniesList
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "a");
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter));

    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_postpone_and_confirm_close_edge_branches() {
    let tmp = make_temp_cm_dir("tui-edges");
    let mut alice = make_person(
        &tmp,
        "alice.yaml",
        "Alice",
        vec![Event {
            date: "2026.11.01".to_string(),
            how: "Email".to_string(),
            text: "Past event".to_string(),
        }],
        vec![Todo {
            date: "2026.11.21".to_string(),
            how: "Email".to_string(),
            text: "Follow up".to_string(),
        }],
    );
    save_person(
        &alice,
        NaiveDate::from_ymd_opt(2026, 11, 21).unwrap(),
        &test_locations(),
        &test_people_config(),
    )
    .unwrap();
    let existing = alice.clone();
    alice.filename = tmp.join("people/alice.yaml").to_string_lossy().to_string();

    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, vec![existing], None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Postpone modal: Up/Down, digit + Backspace, '0' error, then 'w' preset
    app.handle_key_event(key(KeyCode::Char('p')));
    assert!(app.postpone_modal.is_some());
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Char('0')));
    app.handle_key_event(key(KeyCode::Char('5')));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter)); // '0' -> error
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Char('c'))); // 7-day preset
    assert!(app.postpone_modal.is_none());

    // Open PersonDetail: edit Comment multiline -> Esc -> ConfirmClose -> 's' Save, and 'f' Discard
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Up)); // Event(0)
    app.handle_key_event(key(KeyCode::Up)); // Comment
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Note");
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose for MultiLineText
    app.handle_key_event(key(KeyCode::Char('s'))); // Save comment

    // Edit Comment again and discard with 'f'
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " discarded");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));

    // Edit Event(0), toggle status from Done -> Todo, save
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Up)); // Event(0) (older than postponed Todo)
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::BackTab)); // Date -> Status
    app.handle_key_event(key(KeyCode::Char(' '))); // Done -> Todo
    app.handle_key_event(ctrl_key('s'));

    // Save PersonDetail and return to TodoList, then NewPerson -> duplicate filename -> DiscardNewPerson ('f')
    app.handle_key_event(ctrl_key('s'));
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, err={:?}",
        app.error_message
    );
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Alice");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Char('v')));
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    app.handle_key_event(key(KeyCode::Esc)); // returns to NewPerson
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // Unknown key formatting in ConfigScreen overview (PageUp, PageDown, Tab, BackTab, Insert, Delete, Backspace, Left, Right)
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    for code in [
        KeyCode::PageUp,
        KeyCode::PageDown,
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::F(1),
        KeyCode::Insert,
        KeyCode::Delete,
        KeyCode::Backspace,
        KeyCode::Left,
        KeyCode::Right,
    ] {
        app.handle_key_event(key(code));
        assert!(app.error_message.is_some());
        app.handle_key_event(key(KeyCode::Esc));
    }
    app.handle_key_event(key(KeyCode::Esc));

    // NewPerson: add a TODO with Ctrl+A (Status -> Todo), postpone it with 'p' -> 'a', then discard ('f')
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(ctrl_key('a')); // opens ItemEditor (starts on Date, or Status)
    app.handle_key_event(key(KeyCode::BackTab)); // Date -> Status
    app.handle_key_event(key(KeyCode::Char(' '))); // Done -> Todo
    app.handle_key_event(key(KeyCode::Tab)); // Status -> Date
    type_str(&mut app, "2026.11.25");
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    type_str(&mut app, "Check in");
    app.handle_key_event(ctrl_key('s'));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Char('a'))); // +1 day in NewPerson
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));

    // NewPerson -> PersonAlreadyExists from disk (unloaded valid & corrupt files)
    let mut disk_person = make_person(
        &tmp,
        "disk-only.yaml",
        "Disk Only",
        vec![Event {
            date: "2026.11.01".to_string(),
            how: "Email".to_string(),
            text: "x".repeat(120), // triggers char-wrap in wrap_text_lines
        }],
        vec![],
    );
    disk_person.facebook = Some("https://www.facebook.com/diskonly".to_string());
    save_person(
        &disk_person,
        today,
        &test_locations(),
        &test_people_config(),
    )
    .unwrap();
    fs::write(tmp.join("people/corrupt-file.yaml"), "name: [unclosed").unwrap();

    // Load disk-only.yaml via PersonAlreadyExists ('v')
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Disk Only");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter)); // selected == 0 -> ViewExistingPerson from disk
    assert!(matches!(app.screen, Screen::PersonDetail(_)));
    let detail_wrap = render_to_string(&mut app);
    assert!(detail_wrap.contains("Facebook"));
    // Edit Facebook field (idx 13: Name, Birthday, Title, Company, Status, City, State, Country, Home, Linkedin, GitHub, GitLab, Crates, Facebook)
    for _ in 0..13 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // back to NewPerson

    // Corrupt file on disk -> PersonAlreadyExists -> 'v' sets error_message, then 'f' DiscardNewPerson
    app.handle_key_event(key(KeyCode::Down)); // Filename
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..16 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "corrupt-file.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('v')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f'))); // DiscardNewPerson
    assert!(
        matches!(app.screen, Screen::PeopleList),
        "expected PeopleList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_config_coverage_lists_filter_and_help() {
    let tmp = make_temp_cm_dir("config-cov");
    let config_toml = r#"[tui]
page_size = 5

[locations]
countries = ["USA", "Canada"]
states = ["California", "New York"]
cities = ["San Francisco", "Berlin"]

[people]
languages = ["English", "German"]
technologies = ["Rust", "Python"]
statuses = ["Active", "Dormant"]
"#;
    fs::write(tmp.join("config.toml"), config_toml).unwrap();
    let cfg: Config = toml::from_str(config_toml).unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut alice = make_person(&tmp, "alice.yaml", "Alice", vec![], vec![]);
    alice.state = Some("California".to_string());
    alice.city = Some("San Francisco".to_string());
    alice.languages = vec!["English".to_string()];
    alice.technologies = vec!["Rust".to_string()];
    save_person(&alice, today, &cfg.locations, &cfg.people).unwrap();

    let mut app = App::with_today(
        &tmp,
        vec![alice],
        Some(cfg.tui.effective_page_size() as u8),
        today,
    )
    .with_locations(cfg.locations)
    .with_people_config(cfg.people);

    // Open ConfigScreen with Alt+c
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    assert!(matches!(app.screen, Screen::Config(_)));

    // Render PageSizeInput modal, test invalid ('0') and Esc
    app.handle_key_event(key(KeyCode::Enter));
    let ps_view = render_to_string(&mut app);
    assert!(ps_view.contains("Edit tui.page_size"));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Char('0')));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // close PageSizeInput

    // Help popup on Config overview
    app.handle_key_event(key(KeyCode::Char('h')));
    let help_cfg = render_to_string(&mut app);
    assert!(help_cfg.contains("Config Editor (config.toml)"));
    app.handle_key_event(key(KeyCode::Esc));

    // Navigate End / Home / Down to States (idx 2) and open list editor
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Down)); // Countries
    app.handle_key_event(key(KeyCode::Down)); // States
    app.handle_key_event(key(KeyCode::Enter));

    // Help popup inside ConfigListEditor
    app.handle_key_event(key(KeyCode::Char('h')));
    let help_list = render_to_string(&mut app);
    assert!(help_list.contains("Config List Editor"));
    app.handle_key_event(key(KeyCode::Esc));

    // Filter mode in ConfigListEditor: '/', type unmatched to render empty, Backspace, Up/Down/PageUp/PageDown/Home/End, Enter, Esc
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "zzzz");
    let empty_filter_view = render_to_string(&mut app);
    assert!(empty_filter_view.contains("zzzz"));
    for _ in 0..4 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "cal");
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));

    // Rename a state, add & delete an unused state, exit list editor, open Cities/Languages/Technologies
    app.handle_key_event(key(KeyCode::Enter));
    let rename_view = render_to_string(&mut app);
    assert!(rename_view.contains("Rename"));
    type_str(&mut app, " North");
    app.handle_key_event(key(KeyCode::Enter));

    // Add a new state with Ctrl+A, exercise empty error and cursor keys, then delete it with 'd'
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter)); // empty value error
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    let add_view = render_to_string(&mut app);
    assert!(add_view.contains("Add"));
    type_str(&mut app, "Texass");
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Delete));

    // Normal mode navigation inside ConfigListEditor
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Esc)); // back to Config overview

    app.handle_key_event(key(KeyCode::Down)); // Cities
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete)); // blocked: San Francisco in use
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter)); // rename San Francisco
    type_str(&mut app, " Bay");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Down)); // Languages
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete)); // blocked: English in use
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " US");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Down)); // Technologies
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete)); // blocked: Rust in use
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " Lang");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // Esc with unsaved changes -> ConfirmClose popup: render, Keep editing, then Save (Enter on 0)
    app.handle_key_event(key(KeyCode::Esc));
    let confirm_cfg = render_to_string(&mut app);
    assert!(confirm_cfg.contains("Save before closing"));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // Keep editing
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter)); // Save before closing (selected == 0)
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // Re-open Config, edit page_size, Esc -> ConfirmClose -> Down twice -> Enter (Forget about it)
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "1");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // DiscardAndClose
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    let _ = fs::remove_dir_all(&tmp);
}

fn google_contacts_test_fixtures() -> Vec<crm::GoogleContact> {
    vec![
        crm::GoogleContact {
            first_name: "Éva".to_string(),
            middle_name: "Katalin".to_string(),
            last_name: "Nagy".to_string(),
            ..Default::default()
        },
        crm::GoogleContact {
            first_name: "Alice".to_string(),
            middle_name: "Marie".to_string(),
            last_name: "Smith".to_string(),
            organization_name: "Acme Corp".to_string(),
            organization_title: "Engineer".to_string(),
            email_1_label: "Work".to_string(),
            email_1_value: "alice@acme.example".to_string(),
            phone_1_label: "Mobile".to_string(),
            phone_1_value: "+1-555-0100".to_string(),
            address_1_label: "Home".to_string(),
            address_1_city: "Berlin".to_string(),
            address_1_country: "Germany".to_string(),
            notes: "First line\nSecond line".to_string(),
            ..Default::default()
        },
        crm::GoogleContact {
            first_name: "Bob".to_string(),
            middle_name: String::new(),
            last_name: "Jones".to_string(),
            ..Default::default()
        },
    ]
}

fn assert_google_contacts_list_nav_and_search(app: &mut App) {
    let rendered = render_to_string(app);
    for text in [
        "CRM Google Contacts | Showing: 3",
        "First Name",
        "Middle Name",
        "Last Name",
        "Alice",
        "Marie",
        "Smith",
    ] {
        assert!(rendered.contains(text));
    }

    for (code, expected) in [
        (KeyCode::Down, Some(1)),
        (KeyCode::Up, Some(0)),
        (KeyCode::End, Some(2)),
        (KeyCode::Home, Some(0)),
    ] {
        app.handle_key_event(key(code));
        assert_eq!(app.google_contacts_table_state.selected(), expected);
    }
    for code in [
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::Char('j'),
        KeyCode::Char('k'),
    ] {
        app.handle_key_event(key(code));
    }

    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(app, "eva");
    let typing = render_to_string(app);
    assert!(typing.contains("CRM Google Contacts | Showing: 1 | Search: eva_"));
    assert!(typing.contains("Nagy"));

    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(app, "marie");
    for code in [
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::End,
        KeyCode::Home,
        KeyCode::Enter,
    ] {
        app.handle_key_event(key(code));
    }
    assert!(render_to_string(app).contains("CRM Google Contacts | Showing: 1 | Search: 'marie'"));

    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(render_to_string(app).contains("Google Contacts Listing"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(crm::tui_google::google_contact_rows(app).len(), 3);

    app.handle_key_event(key(KeyCode::Char('x')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
}

fn assert_google_contact_detail_nav_and_exit(app: &mut App) {
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::GoogleContactDetail(_)));
    let detail = render_to_string(app);
    for text in [
        "Google Contact: Alice Marie Smith | Read-Only",
        "Organization: Acme Corp",
        "Title: Engineer",
        "E-mail 1 (Work): alice@acme.example",
        "Phone 1 (Mobile): +1-555-0100",
        "Address 1 (Home): Berlin, Germany",
        "Notes: First line",
        "Second line",
    ] {
        assert!(detail.contains(text));
    }

    for code in [
        KeyCode::Down,
        KeyCode::Char('j'),
        KeyCode::Up,
        KeyCode::Char('k'),
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::End,
        KeyCode::Home,
    ] {
        app.handle_key_event(key(code));
    }
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(render_to_string(app).contains("Google Contact Details (Read-Only)"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Char('x')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('<')));
    assert!(matches!(app.screen, Screen::GoogleContactsList));

    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::GoogleContactDetail(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::GoogleContactsList));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn test_tui_google_contacts_list_navigation_and_search() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
    let mut app = App::with_today("tests/data/valid", vec![], None, today)
        .with_google_contacts(google_contacts_test_fixtures());

    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('g')));
    assert!(matches!(app.screen, Screen::GoogleContactsList));

    assert_google_contacts_list_nav_and_search(&mut app);
    assert_google_contact_detail_nav_and_exit(&mut app);
}

#[test]
fn test_tui_esc_clears_applied_search_in_list_views() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let companies = read_companies("tests/data/valid");
    let contacts = vec![
        crm::GoogleContact {
            first_name: "Alice".to_string(),
            last_name: "Smith".to_string(),
            ..Default::default()
        },
        crm::GoogleContact {
            first_name: "Bob".to_string(),
            last_name: "Jones".to_string(),
            ..Default::default()
        },
    ];
    let today = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
    let mut app = App::with_today("tests/data/valid", people, None, today)
        .with_companies(companies)
        .with_google_contacts(contacts);

    // 1. TodoList: '/' -> type -> Enter -> Esc clears filter
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "alice");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(!app.search_active);
    assert_eq!(app.search_query, "alice");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(app.search_query, "");
    assert!(app.error_message.is_none());

    // 2. CompaniesList: '/' -> type -> Enter -> Esc clears filter
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "acme");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(!app.companies_filter_active);
    assert_eq!(app.companies_filter, "acme");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(app.companies_filter, "");
    assert!(app.error_message.is_none());

    // 3. PeopleList: '/' -> type -> Enter -> Esc clears filter
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "germany");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(!app.people_filter_active);
    assert_eq!(app.people_country_filter, "germany");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(app.people_country_filter, "");
    assert!(app.error_message.is_none());

    // 4. GoogleContactsList: '/' -> type -> Enter -> Esc clears filter
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('g')));
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "alice");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(!app.google_contacts_filter_active);
    assert_eq!(app.google_contacts_filter, "alice");
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(app.google_contacts_filter, "");
    assert_eq!(crm::tui_google::google_contact_rows(&app).len(), 2);
    assert!(app.error_message.is_none());
}

#[test]
fn test_coverage_google_detail_and_empty_contact() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let contacts = vec![crm::GoogleContact::default()];
    let mut app =
        App::with_today("tests/data/valid", vec![], None, today).with_google_contacts(contacts);

    // Switch to GoogleContactsList and open detail on empty contact
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('g')));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::GoogleContactDetail(_)));

    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("No contact fields available."));

    // Unknown key, scroll keys, and quit
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('j')));
    app.handle_key_event(key(KeyCode::Char('k')));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);

    // Out-of-bounds contact index renders fallback cleanly
    app.should_quit = false;
    app.screen = Screen::GoogleContactDetail(Box::new(crm::tui_google::GoogleContactDetailState {
        contact_idx: 99,
        scroll_offset: 0,
    }));
    let missing_rendered = render_to_string(&mut app);
    assert!(missing_rendered.contains("(Missing Contact)"));
    assert!(missing_rendered.contains("Contact not found."));
}

#[test]
fn test_coverage_config_relationships_channels_statuses_and_confirm_close() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_cfg_{unique}"));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let cfg = crm::Config {
        tui: crm::TuiConfig::default(),
        locations: crm::LocationsConfig {
            countries: vec!["USA".to_string()],
            states: vec![],
            cities: vec![],
        },
        people: crm::PeopleConfig {
            languages: vec![],
            technologies: vec![],
            relationships: vec!["Colleague".to_string()],
            channels: vec!["Email".to_string()],
            statuses: vec!["Active".to_string()],
        },
    };
    crm::save_app_config(&dir, &cfg).unwrap();

    let person_path = dir.join("people/alice.yaml");
    let person = Person {
        filename: person_path.to_string_lossy().to_string(),
        name: "Alice".to_string(),
        birthday: None,
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        languages: vec![],
        technologies: vec![],
        relationships: Some(vec!["Colleague".to_string()]),
        status: "Active".to_string(),
        comment: None,
        todo: vec![Todo {
            date: "2026.12.01".to_string(),
            how: "Email".to_string(),
            text: "Follow up".to_string(),
        }],
        events: vec![Event {
            date: "2026.11.01".to_string(),
            how: "Email".to_string(),
            text: "Initial chat".to_string(),
        }],
    };
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    crm::save_person(&person, today, &cfg.locations, &cfg.people).unwrap();

    let mut app = App::with_today(dir.to_str().unwrap(), vec![person], None, today)
        .with_locations(cfg.locations.clone())
        .with_people_config(cfg.people.clone());

    // Open Config screen via Alt+c
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    assert!(matches!(app.screen, Screen::Config(_)));

    // Navigate to Relationships (index 6), open, rename "Colleague" -> "Peer", Esc back
    for _ in 0..6 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..9 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "Peer");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // Navigate to Channels (index 7), open, rename "Email" -> "Mail", Esc back
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..5 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "Mail");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // Navigate to Statuses (index 8), open, rename "Active" -> "Warm", Esc back
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..6 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "Warm");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));

    // Test ConfirmClose modal: Esc opens it, j/k navigate, Esc closes modal, Esc reopens, 's' saves & closes
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::Config(_)));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(!matches!(app.screen, Screen::Config(_)));
    assert_eq!(app.people[0].relationships, Some(vec!["Peer".to_string()]));
    assert_eq!(app.people[0].todo[0].how, "Mail");
    assert_eq!(app.people[0].events[0].how, "Mail");
    assert_eq!(app.people[0].status, "Warm");

    // Reopen Config, set page_size to 0 -> Enter shows error, Esc closes modal, then rename country and Esc -> 'f' discards
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    type_str(&mut app, "0");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::Config(_)));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Canada");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(!matches!(app.screen, Screen::Config(_)));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_company_detail_confirm_close_and_keys() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_comp_{unique}"));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let company_path = dir.join("companies/acme.yaml");
    let company = crm::Company {
        filename: company_path.to_string_lossy().to_string(),
        name: "Acme".to_string(),
        url: "https://acme.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    crm::save_company(&company).unwrap();

    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app =
        App::with_today(dir.to_str().unwrap(), vec![], None, today).with_companies(vec![company]);

    // Switch to CompaniesList and open Acme
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::CompanyDetail(_)));

    // Esc with no changes returns immediately
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Reopen, edit comments (MultiLineText modal -> exercises is_textarea_active), Esc to ConfirmClose
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('k')));
    app.handle_key_event(key(KeyCode::Char('j')));
    app.handle_key_event(key(KeyCode::Char('j')));
    app.handle_key_event(key(KeyCode::Char('j')));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "A note");
    app.handle_key_event(ctrl_key('s'));

    // Esc opens ConfirmClose; test j/k, Esc, reopen + 'f' discard
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::CompanyDetail(_)));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(matches!(app.screen, Screen::CompaniesList));

    // Reopen, edit comments, Esc -> Enter on option 0 (Save & Close)
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Saved note");
    app.handle_key_event(ctrl_key('s'));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::CompaniesList));
    assert_eq!(app.companies[0].comments.as_deref(), Some("Saved note"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_config_and_person_edge_branches() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today("tests/data/valid", vec![], None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open Config, press 'k' at top, press 'q' to quit
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    assert!(matches!(app.screen, Screen::Config(_)));
    app.handle_key_event(key(KeyCode::Char('k')));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn test_coverage_company_meetup_editor_and_config_list_edges() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_edges_{unique}"));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let company_path = dir.join("companies/acme.yaml");
    let company = crm::Company {
        filename: company_path.to_string_lossy().to_string(),
        name: "Acme".to_string(),
        url: "https://acme.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    crm::save_company(&company).unwrap();

    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(dir.to_str().unwrap(), vec![], None, today)
        .with_companies(vec![company])
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // Open CompaniesList -> Acme -> Ctrl+A to add meetup -> test Up/Down & empty date/group validation
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('a'));

    // Starts on Group -> Up to Date, clear prefilled date -> Ctrl+S error
    app.handle_key_event(key(KeyCode::Up));
    for _ in 0..10 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("date cannot be empty"));
    app.handle_key_event(key(KeyCode::Esc));

    // Type date, Down to Group, Down to Comments, Tab to Date, Up to Comments, Tab to Date, Down to Group
    type_str(&mut app, "2026.12.01");
    app.handle_key_event(key(KeyCode::Down)); // Group
    app.handle_key_event(key(KeyCode::Up)); // Date
    app.handle_key_event(key(KeyCode::Up)); // Comments
    app.handle_key_event(key(KeyCode::Tab)); // Date
    app.handle_key_event(key(KeyCode::Down)); // Group
                                              // Empty group -> Ctrl+S error
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("group cannot be empty"));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down)); // Comments
    app.handle_key_event(key(KeyCode::Esc)); // Cancel new meetup
    app.handle_key_event(key(KeyCode::Esc)); // Back to CompaniesList

    // Open Config -> Countries list editor -> test filter Down/unknown, list Down/unknown, text edit unknown
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    app.handle_key_event(key(KeyCode::Down)); // Countries
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Char('z'))); // unknown key in list
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Tab)); // unknown key in filter mode
    app.handle_key_event(key(KeyCode::Enter)); // apply filter
    app.handle_key_event(key(KeyCode::Enter)); // open ListItemInput
    app.handle_key_event(key(KeyCode::Tab)); // unknown key in handle_text_edit_key
    app.handle_key_event(key(KeyCode::Esc));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_config_save_no_people_and_validation_fail() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_cfg_save_{unique}"));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let cfg = crm::Config {
        tui: crm::TuiConfig::default(),
        locations: crm::LocationsConfig {
            countries: vec!["USA".to_string()],
            states: vec![],
            cities: vec![],
        },
        people: crm::PeopleConfig {
            languages: vec![],
            technologies: vec!["Rust".to_string()],
            relationships: vec![],
            channels: vec![],
            statuses: vec!["Active".to_string()],
        },
    };
    crm::save_app_config(&dir, &cfg).unwrap();

    // Person with empty name so validate_person fails if a rename touches them
    let bad_person = Person {
        filename: dir.join("people/bad.yaml").to_string_lossy().to_string(),
        name: "   ".to_string(),
        birthday: None,
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        languages: vec![],
        technologies: vec!["Rust".to_string()],
        relationships: None,
        status: "Active".to_string(),
        comment: None,
        todo: vec![],
        events: vec![],
    };
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(dir.to_str().unwrap(), vec![bad_person], None, today)
        .with_locations(cfg.locations.clone())
        .with_people_config(cfg.people.clone());

    // 1. Edit page_size to 25 (no renames) -> Ctrl+S saves with "Saved config.toml."
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    type_str(&mut app, "25");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));
    assert_eq!(app.status_message.as_deref(), Some("Saved config.toml."));
    assert_eq!(app.tui_config.page_size, 25);

    // 2. Rename "Rust" -> "RustLang" -> Ctrl+S fails validation on bad_person
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    for _ in 0..5 {
        app.handle_key_event(key(KeyCode::Down)); // Technologies
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Lang");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("failed validation"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_config_delete_in_use_and_company_text_edges() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_del_{unique}"));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let cfg = crm::Config {
        tui: crm::TuiConfig::default(),
        locations: crm::LocationsConfig {
            countries: vec!["USA".to_string()],
            states: vec![],
            cities: vec![],
        },
        people: crm::PeopleConfig {
            languages: vec![],
            technologies: vec![],
            relationships: vec!["Mentor".to_string()],
            channels: vec!["Email".to_string(), "Phone".to_string()],
            statuses: vec!["Active".to_string()],
        },
    };
    let person = Person {
        filename: dir.join("people/alice.yaml").to_string_lossy().to_string(),
        name: "Alice".to_string(),
        birthday: None,
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        linkedin: None,
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        languages: vec![],
        technologies: vec![],
        relationships: Some(vec!["Mentor".to_string()]),
        status: "Active".to_string(),
        comment: None,
        todo: vec![Todo {
            date: "2026.12.01".to_string(),
            how: "Email".to_string(),
            text: "Ping".to_string(),
        }],
        events: vec![Event {
            date: "2026.11.01".to_string(),
            how: "Phone".to_string(),
            text: "Call".to_string(),
        }],
    };
    let company = crm::Company {
        filename: dir
            .join("companies/acme.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Acme".to_string(),
        url: "https://acme.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    crm::save_company(&company).unwrap();

    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(dir.to_str().unwrap(), vec![person], None, today)
        .with_companies(vec![company])
        .with_locations(cfg.locations.clone())
        .with_people_config(cfg.people.clone());

    // 1. Config: try deleting in-use Relationships, Channels (todo & event), Statuses
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT));
    for _ in 0..6 {
        app.handle_key_event(key(KeyCode::Down)); // Relationships
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("people.relationships"));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Down)); // Channels
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete)); // Email (in todo)
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("people.channels"));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down)); // Phone (in events)
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("people.channels"));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Down)); // Statuses
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("people.statuses"));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // Exit Config

    // 2. CompanyDetail: unknown key, Text modal Tab & Esc, Ctrl+S status_message render
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter)); // Name modal
    app.handle_key_event(key(KeyCode::Tab)); // ignored key in handle_text_edit_key
    app.handle_key_event(key(KeyCode::Esc)); // close Text modal
    app.status_message = Some("Saved test.".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Saved test."));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_coverage_gaps_lists_and_events() {
    let dir = make_temp_cm_dir("cov_gaps_tui");
    let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();

    // People with same name/company/country to exercise sorting tie-breakers,
    // plus one with empty country ("-") and no todos.
    let make_p = |fname: &str, company: Option<&str>, country: Option<&str>| Person {
        filename: dir.join("people").join(fname).to_string_lossy().to_string(),
        name: "Same Name".to_string(),
        birthday: None,
        home: None,
        linkedin: None,
        title: None,
        company: company.map(str::to_string),
        city: None,
        state: None,
        country: country.map(str::to_string),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec![],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: vec![],
    };
    let p1 = make_p("a1.yaml", Some("Beta"), Some("USA"));
    let p2 = make_p("a2.yaml", Some("Alpha"), Some("Canada"));
    let p3 = make_p("a3.yaml", Some("Alpha"), None);

    // Companies with same meetup date/group/company_name tie-breakers
    let c1 = crm::Company {
        filename: dir.join("companies/b.yaml").to_string_lossy().to_string(),
        name: "Beta Co".to_string(),
        url: "https://beta.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![
            crm::Meetup {
                date: "2026.12.20".to_string(),
                group: "Group B".to_string(),
                comments: None,
            },
            crm::Meetup {
                date: "2026.12.20".to_string(),
                group: "Group A".to_string(),
                comments: None,
            },
        ],
    };
    let c2 = crm::Company {
        filename: dir.join("companies/a.yaml").to_string_lossy().to_string(),
        name: "Alpha Co".to_string(),
        url: "https://alpha.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![crm::Meetup {
            date: "2026.12.20".to_string(),
            group: "Group A".to_string(),
            comments: None,
        }],
    };

    // Google contacts with same first/middle/last name tie-breakers
    let g1 = crm::GoogleContact {
        first_name: "Ada".to_string(),
        middle_name: "B".to_string(),
        last_name: "Zed".to_string(),
        ..Default::default()
    };
    let g2 = crm::GoogleContact {
        first_name: "Ada".to_string(),
        middle_name: "A".to_string(),
        last_name: "Yel".to_string(),
        ..Default::default()
    };
    let g3 = crm::GoogleContact {
        first_name: "Ada".to_string(),
        middle_name: "A".to_string(),
        last_name: "Ant".to_string(),
        ..Default::default()
    };

    let mut app = App::with_config(
        dir.clone(),
        vec![p1, p2, p3],
        None,
        today,
        TuiConfig::default(),
    )
    .with_companies(vec![c1, c2])
    .with_google_contacts(vec![g1, g2, g3])
    .with_locations(test_locations())
    .with_people_config(test_people_config());

    // TodoList: status_message render & sorting tie-breaker
    app.status_message = Some("Todo status".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Todo status"));
    app.status_message = None;

    // MeetupsList: sorting tie-breakers
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('m')));
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Alpha Co"));

    // PeopleList: unknown key in filter mode, "-" country, status_message render
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Tab)); // ignored in filter mode
    app.handle_key_event(key(KeyCode::Enter));
    app.status_message = Some("People status".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("People status"));
    app.status_message = None;

    // GoogleContactsList: unknown key in filter mode, status_message render
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('g')));
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Tab)); // ignored in filter mode
    app.handle_key_event(key(KeyCode::Enter));
    app.status_message = Some("Google status".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Google status"));
    app.status_message = None;

    // Events: NewEvent, text modal keys, ConfirmClose modal, Speakers modal (no matching people), persist error
    app.event_tasks_config = crm::events::EventTasksConfig {
        tasks: vec![crm::events::EventTask {
            title: "Prep".to_string(),
            steps: vec!["Book venue".to_string()],
        }],
    };
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('e')));
    app.handle_key_event(ctrl_key('a')); // NewEvent

    // Edit Title (index 0) -> type, Left, Right, Home, End, Backspace, Delete, Tab (ignored), Esc (revert)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "My Event");
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Esc));

    // Edit Filename (index 1) -> invalid filename error
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "INVALID.txt");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error popup
    app.handle_key_event(key(KeyCode::Esc)); // close filename modal

    // Edit Notes (index 6 in NewEvent) -> multiline Enter, Esc -> ConfirmClose (Down, Up, j, k, Esc)
    for _ in 0..5 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line 1");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line 2");
    app.handle_key_event(key(KeyCode::Esc)); // opens ConfirmClose
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Char('j')));
    app.handle_key_event(key(KeyCode::Char('k')));
    app.handle_key_event(key(KeyCode::Esc)); // Keep editing (choice 1)
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose again
    app.handle_key_event(key(KeyCode::Char('f'))); // Forget changes (choice 2)

    // Speakers modal (index 3 in NewEvent): filter with no matches
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Up));
    }
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "zzzznonexistent");
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("(No matching people)"));
    app.handle_key_event(key(KeyCode::Esc)); // close speakers modal

    // Empty people -> "(No people loaded)"
    app.people.clear();
    app.handle_key_event(key(KeyCode::Enter));
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("(No people loaded)"));
    app.handle_key_event(key(KeyCode::Esc));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_coverage_gaps_round_two() {
    let dir = make_temp_cm_dir("cov_gaps_r2");
    let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();

    let company_no_url = crm::Company {
        filename: dir
            .join("companies/no-url.yaml")
            .to_string_lossy()
            .to_string(),
        name: "NoUrl Co".to_string(),
        url: String::new(),
        address: None,
        comments: None,
        meetups: vec![crm::Meetup {
            date: "2026.12.20".to_string(),
            group: "Meetup Group".to_string(),
            comments: None,
        }],
    };
    let person = Person {
        filename: dir.join("people/alice.yaml").to_string_lossy().to_string(),
        name: "Alice".to_string(),
        birthday: None,
        home: None,
        linkedin: None,
        title: None,
        company: Some("no-url.yaml".to_string()),
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec![],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: vec![],
    };

    let event = crm::events::OrganizedEvent {
        filename: dir.join("events/ev.yaml").to_string_lossy().to_string(),
        title: "Sample Event".to_string(),
        date: Some("2026.12.20".to_string()),
        speakers: vec!["alice.yaml".to_string()],
        url: Some("https://example.com".to_string()),
        permalink: Some("sample-event".to_string()),
        notes: Some("Initial notes".to_string()),
        done_tasks: vec![],
    };
    std::fs::create_dir_all(dir.join("events")).unwrap();
    crm::events::save_organized_event(
        &event,
        std::slice::from_ref(&person),
        &crm::events::EventTasksConfig::default(),
    )
    .unwrap();

    let mut app = App::with_config(dir.clone(), vec![person], None, today, TuiConfig::default())
        .with_companies(vec![company_no_url])
        .with_events(
            vec![event],
            crm::events::EventTasksConfig {
                tasks: vec![crm::events::EventTask {
                    title: "Prep".to_string(),
                    steps: vec!["Book venue".to_string()],
                }],
            },
        )
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // 1. PersonDetail with company that has empty URL (tui-person.rs:1065)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Enter));
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("NoUrl Co"));
    app.handle_key_event(key(KeyCode::Esc));

    // 2. CompaniesList: filter ignored key, unknown key, status_message render (tui-companies.rs:155, 216, 306)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Char('/')));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.status_message = Some("Company status".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Company status"));
    app.status_message = None;

    // 3. CompanyDetail: save error (empty URL), Comments MultiLineText, MeetupEditor Tab/Up/Down (tui-company.rs)
    app.handle_key_event(key(KeyCode::Enter)); // CompanyDetail
    app.handle_key_event(ctrl_key('s')); // fails validation because URL is empty (line 323)
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    // Open Comments (index 3: Name=0, Url=1, Address=2, Comments=3)
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter)); // MultiLineText modal
    assert!(crm::tui_company::is_textarea_active(&app.screen));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(!crm::tui_company::is_textarea_active(&app.screen));
    // Open MeetupEditor (index 4)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Tab)); // Date -> Group
    app.handle_key_event(key(KeyCode::Down)); // Group -> Comments
    app.handle_key_event(key(KeyCode::Tab)); // Comments -> Date
    app.handle_key_event(key(KeyCode::BackTab)); // Date -> Comments
    app.handle_key_event(key(KeyCode::BackTab)); // Comments -> Group
    app.handle_key_event(key(KeyCode::Up)); // Group -> Date
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // leave CompanyDetail

    // 4. EventDetail: Title Ctrl+S, Url clear (None), Notes clear (None), ConfirmClose Enter, persist error
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('e')));
    app.handle_key_event(key(KeyCode::Enter)); // EventDetail (index 0: Title)
    app.handle_key_event(key(KeyCode::Enter)); // Title modal
    app.handle_key_event(ctrl_key('s')); // SaveText via Ctrl+S (line 592)

    // Clear Url (index 3: Title=0, Date=1, Speakers=2, Url=3)
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..25 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(key(KeyCode::Enter)); // opt(value) -> None (line 890)

    // Clear Notes (index 5: Permalink=4, Notes=5) -> Ctrl+S -> notes becomes None (line 911)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..20 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(ctrl_key('s'));

    // Open Notes, type text, Esc -> ConfirmClose -> Enter (choice 0: Save & Close, line 737)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Updated notes");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Enter));

    // Empty Title -> persist_existing_event fails & commit_event_modal_change rolls back (lines 754-757, 930-931)
    for _ in 0..5 {
        app.handle_key_event(key(KeyCode::Up));
    }
    app.handle_key_event(key(KeyCode::Enter)); // Title modal
    for _ in 0..20 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Esc)); // close Title modal

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_coverage_gaps_round_three() {
    let dir = make_temp_cm_dir("cov_gaps_r3");
    let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();

    let person = Person {
        filename: dir.join("people/alice.yaml").to_string_lossy().to_string(),
        name: "Alice".to_string(),
        birthday: None,
        home: None,
        linkedin: None,
        title: None,
        company: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec![],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: vec![Todo {
            date: "2026.12.11".to_string(),
            how: "Email".to_string(),
            text: "Ping Alice".to_string(),
        }],
    };
    save_person(&person, today, &test_locations(), &test_people_config()).unwrap();

    let mut app = App::with_config(dir.clone(), vec![person], None, today, TuiConfig::default())
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // 1. ItemEditor: handle_item_status_key 't' and 'd' (tui.rs:1873-1876)
    app.handle_key_event(key(KeyCode::Enter)); // PersonDetail
                                               // Focus Todo item (Tab jumps to Todos)
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Enter)); // ItemEditor (field 0 = Date)
                                               // Move to Status field (field 3: Date=0, How=1, Text=2, Status=3)
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Tab));
    }
    app.handle_key_event(key(KeyCode::Char('d'))); // ItemKind::Event
    app.handle_key_event(key(KeyCode::Char('t'))); // ItemKind::Todo
    app.handle_key_event(key(KeyCode::Char('x'))); // ignored char in status
    app.handle_key_event(key(KeyCode::Esc));

    // ConfirmClose on PersonDetail: Up/Left/Esc (tui.rs:1906-1907, 1917)
    // First make a change so Esc opens ConfirmClose
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Enter)); // Name modal
    type_str(&mut app, " B");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc)); // opens ConfirmClose
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::Esc)); // KeepEditing
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose again
    app.handle_key_event(key(KeyCode::Char('f'))); // DiscardConfirmedClose

    // 2. NewPerson ConfirmExistingPerson: Enter on choice 1 (CancelDelete) & choice 2 (DiscardNewPerson) (tui.rs:1955-1956)
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl_key('a')); // NewPerson
    app.handle_key_event(key(KeyCode::Enter)); // Name modal
    type_str(&mut app, "Alice");
    app.handle_key_event(key(KeyCode::Enter)); // triggers ConfirmExistingPerson for alice.yaml
    app.handle_key_event(key(KeyCode::Down)); // choice 1: Cancel
    app.handle_key_event(key(KeyCode::Enter));
    // Trigger again and select choice 2: DiscardNewPerson
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));

    // 3. format_key_code branches via show_unknown_key_error on TodoList (tui.rs:2572-2573)
    app.handle_key_event(key(KeyCode::Null));
    app.handle_key_event(key(KeyCode::Insert));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // 4. Config view: applied filter render ("Filter: '...'"), status_message render, ConfirmClose unknown key (tui-config.rs:920, 960, 984)
    app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT)); // Config
    app.status_message = Some("Config status".to_string());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Config status"));
    app.status_message = None;

    app.handle_key_event(key(KeyCode::Down)); // Countries
    app.handle_key_event(key(KeyCode::Enter)); // ListEditor
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "USA");
    app.handle_key_event(key(KeyCode::Enter)); // apply filter
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("Filter: 'USA'"));
    app.handle_key_event(key(KeyCode::Esc)); // exit ListEditor

    // Make Config dirty (PageSize -> 25) so Esc opens ConfirmClose
    app.handle_key_event(key(KeyCode::Up)); // PageSize
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Backspace));
    type_str(&mut app, "25");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::Char('z'))); // ignored key in ConfirmClose (line 920)
    app.handle_key_event(key(KeyCode::Char('f'))); // Discard

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_coverage_gaps_round_four() {
    let dir = make_temp_cm_dir("cov_gaps_r4");
    let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();

    let person = Person {
        filename: dir.join("people/alice.yaml").to_string_lossy().to_string(),
        name: "Alice".to_string(),
        birthday: None,
        home: None,
        linkedin: None,
        title: None,
        company: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        github: None,
        gitlab: None,
        crates: None,
        facebook: None,
        comment: None,
        technologies: vec![],
        languages: vec![],
        relationships: None,
        events: vec![],
        status: "Active".to_string(),
        todo: vec![Todo {
            date: "2026.12.11".to_string(),
            how: "Email".to_string(),
            text: "Ping Alice".to_string(),
        }],
    };
    save_person(&person, today, &test_locations(), &test_people_config()).unwrap();

    let mut app = App::with_config(dir.clone(), vec![person], None, today, TuiConfig::default())
        .with_locations(test_locations())
        .with_people_config(test_people_config());

    // 1. format_key_code: CapsLock on TodoList (tui.rs:2573), Enter on MeetupsList (tui.rs:2557)
    app.handle_key_event(key(KeyCode::CapsLock));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("CapsLock"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('m'))); // MeetupsList
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.as_deref().unwrap_or("").contains("Enter"));
    app.handle_key_event(key(KeyCode::Esc));

    // Back to TodoList -> open PersonDetail
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('t')));
    app.handle_key_event(key(KeyCode::Enter)); // PersonDetail

    // 2. ItemEditor Status field is field 0: 'd', 't', ' ', 'x' (tui.rs:1870, 1873-1876)
    app.handle_key_event(key(KeyCode::Tab)); // focus Todo item
    app.handle_key_event(key(KeyCode::Enter)); // ItemEditor (field 0 = Status)
    app.handle_key_event(key(KeyCode::Char('d'))); // ItemKind::Event
    app.handle_key_event(key(KeyCode::Char('t'))); // ItemKind::Todo
    app.handle_key_event(key(KeyCode::Char(' '))); // toggle -> ItemKind::Event
    app.handle_key_event(key(KeyCode::Char('t'))); // back to ItemKind::Todo
    app.handle_key_event(key(KeyCode::Char('x'))); // ignored
    app.handle_key_event(key(KeyCode::Esc));

    // 3. PersonDetail: State (index 6), Relationships (index 15), Languages (index 16) (tui.rs:2723, 2746-2751)
    app.handle_key_event(key(KeyCode::Home)); // index 0 (Name)
    for _ in 0..6 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter)); // State modal
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));

    for _ in 0..9 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter)); // Relationships modal
    let _ = render_to_string(&mut app);
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // Languages modal
    let _ = render_to_string(&mut app);
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_coverage_gaps_round_five() {
    use crossterm::event::KeyEventKind;

    let dir = make_temp_cm_dir("round-five");
    copy_valid_people_to(&dir);
    fs::create_dir_all(dir.join("companies")).unwrap();
    fs::create_dir_all(dir.join("events")).unwrap();
    fs::write(
        dir.join("companies/acme-corp.yaml"),
        "name: Acme Corp\nurl: https://acme.example.com\nmeetups: []\n",
    )
    .unwrap();
    fs::write(
        dir.join("events/rust-meetup.yaml"),
        "title: Rust Meetup\ndate: \"2026.12.20\"\nspeakers:\n  - alice-smith.yaml\n",
    )
    .unwrap();

    let mut people = read_people(dir.to_str().unwrap()).unwrap();
    people.sort_by(|a, b| a.name.cmp(&b.name));
    people[0].birthday = Some("1990-12-15".to_string());
    let companies = read_companies(dir.to_str().unwrap());
    let events = crm::events::read_organized_events(dir.to_str().unwrap()).unwrap();
    let event_tasks = crm::events::read_event_tasks_config(dir.to_str().unwrap()).unwrap();

    // 1. TodoList with todo_days=Some(10) and a birthday (tui-todo.rs:53)
    let mut app = App::new(
        dir.to_str().unwrap(),
        people,
        companies,
        Some(10),
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    )
    .with_events(events, event_tasks);
    app.today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
    let _ = render_to_string(&mut app);

    // 2. Non-Press key event and Ctrl+C outside textarea are ignored (tui.rs:777, 783)
    let mut release_key = key(KeyCode::Char('q'));
    release_key.kind = KeyEventKind::Release;
    app.handle_key_event(release_key);
    assert!(!app.should_quit);
    app.handle_key_event(ctrl_key('c'));
    assert!(!app.should_quit);

    // 3. View jump unknown key stays open (tui.rs:1181)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::F(1)));
    assert!(app.view_jump_modal.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // 4. Postpone modal error branches (tui.rs:1250-1257, 1262)
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::F(1))); // unknown key
    app.handle_key_event(key(KeyCode::Char('0')));
    app.handle_key_event(key(KeyCode::Enter)); // Postpone days must be at least 1
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("at least 1"));
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Char('p')));
    for _ in 0..25 {
        app.handle_key_event(key(KeyCode::Char('9')));
    }
    app.handle_key_event(key(KeyCode::Enter)); // Invalid number of days (overflow)
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("Invalid number of days"));
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error

    // 5. Delete person failure when file already removed (from PeopleList)
    app.screen = Screen::PeopleList;
    crm::tui_people::normalize_people_selection(&mut app);
    let people_rows = crm::tui_people::people_rows(&app);
    let target_file = app.people[people_rows[0].person_idx].filename.clone();
    let _ = fs::remove_file(&target_file);
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));
    assert!(app
        .error_message
        .as_deref()
        .unwrap_or("")
        .contains("Failed to delete person"));
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.screen = Screen::TodoList;

    // 6. ItemEditor: Date field rendering + Status 'd'/'t' + How unknown key + Event->Todo (tui.rs:2206, 2222, 1899, 2858-2864)
    app.handle_key_event(key(KeyCode::Char('/')));
    for c in "Alice".chars() {
        app.handle_key_event(key(KeyCode::Char(c)));
    }
    app.handle_key_event(key(KeyCode::Enter)); // apply search for Alice
    app.handle_key_event(key(KeyCode::Enter)); // PersonDetail (Alice Smith)
    app.handle_key_event(key(KeyCode::Home)); // meta start (Name)
    app.handle_key_event(key(KeyCode::Tab)); // timeline start (Event 0)
    app.handle_key_event(key(KeyCode::Enter)); // ItemEditor (starts on Text)
    app.handle_key_event(key(KeyCode::Tab)); // Status
    app.handle_key_event(key(KeyCode::Tab)); // Date
    let _ = render_to_string(&mut app); // covers Date field cursor rendering
    app.handle_key_event(key(KeyCode::Tab)); // How
    app.handle_key_event(key(KeyCode::F(1))); // unknown key in How
    app.handle_key_event(key(KeyCode::Esc)); // unchanged -> closes
    app.handle_key_event(key(KeyCode::Enter)); // reopen ItemEditor for Event 0
    app.handle_key_event(key(KeyCode::Tab)); // Status
    app.handle_key_event(key(KeyCode::Char('t'))); // change Event -> Todo
    app.handle_key_event(ctrl_key('s')); // saves Event->Todo conversion
    assert_eq!(app.error_message, None);
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::F(1))); // unknown key in ConfirmClose (tui.rs:1923)
    app.handle_key_event(key(KeyCode::Char('f'))); // discard and leave PersonDetail
    assert!(
        matches!(app.screen, Screen::TodoList),
        "expected TodoList, got {:?}",
        std::mem::discriminant(&app.screen)
    );

    // 7. PeopleList 'q' quits (tui-people.rs:201)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('p')));
    app.handle_key_event(key(KeyCode::Char('q')));
    assert!(app.should_quit);
    app.should_quit = false;

    // 8. CompanyDetail MeetupEditor field cycling, rendering, and ConfirmClose option 2 (tui-company.rs:262, 708, 724, 731, 790, 822-824, 827, 1029, 1036, 1079)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('c')));
    app.handle_key_event(key(KeyCode::Enter)); // CompanyDetail
    app.handle_key_event(ctrl_key('a')); // Add Meetup -> MeetupEditor (starts on Group)
    app.handle_key_event(key(KeyCode::Char('G')));
    let _ = render_to_string(&mut app); // Group focused
    app.handle_key_event(key(KeyCode::BackTab)); // Date
    for c in "2026.12.15".chars() {
        app.handle_key_event(key(KeyCode::Char(c)));
    }
    let _ = render_to_string(&mut app); // Date focused
    app.handle_key_event(key(KeyCode::Down)); // Group
    app.handle_key_event(key(KeyCode::Down)); // Comments
    let _ = render_to_string(&mut app); // Comments focused
    app.handle_key_event(key(KeyCode::Tab)); // Date
    app.handle_key_event(key(KeyCode::Tab)); // Group
    app.handle_key_event(key(KeyCode::Up)); // Date
    app.handle_key_event(key(KeyCode::Up)); // Comments
    app.handle_key_event(key(KeyCode::Char('H')));
    app.handle_key_event(key(KeyCode::Char('i')));
    app.handle_key_event(ctrl_key('s')); // save meetup
    app.handle_key_event(key(KeyCode::Enter)); // reopen MeetupEditor with non-empty comments (line 262)
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Delete)); // ConfirmDelete
    app.handle_key_event(key(KeyCode::F(1))); // unknown key in ConfirmDelete (line 790)
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::F(1))); // unknown key in ConfirmClose (line 827)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // option 2: Discard and close (lines 822-824)

    // 9. EventsList & EventDetail & NewEvent & Speakers & ConfirmClose (tui-events.rs)
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('e'))); // EventsList
    assert!(
        matches!(app.screen, Screen::EventsList),
        "expected EventsList, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    app.handle_key_event(key(KeyCode::Enter)); // EventDetail
    app.handle_key_event(key(KeyCode::Char(' '))); // space on non-task -> error (line 404)
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::F(1))); // unknown key -> error (line 426)
    app.handle_key_event(key(KeyCode::Esc)); // dismiss error
    app.handle_key_event(key(KeyCode::Home));
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Down)); // Speakers
    }
    app.handle_key_event(key(KeyCode::Enter)); // Speakers modal
    let _ = render_to_string(&mut app); // covers [x] rendering (line 1280)
    app.handle_key_event(key(KeyCode::F(1))); // unknown key in Speakers (line 708)
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Esc)); // back to EventsList
    assert!(
        matches!(app.screen, Screen::EventsList),
        "expected EventsList before NewEvent, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    app.handle_key_event(ctrl_key('a')); // NewEvent (starts on Title)
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char('X')));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::F(1))); // unknown key (line 737)
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // option 2: discard NewEvent (lines 835-838)
    assert!(
        matches!(app.screen, Screen::EventsList),
        "expected EventsList after discard, got {:?}",
        std::mem::discriminant(&app.screen)
    );
    app.handle_key_event(key(KeyCode::Char('q'))); // quit from EventsList (line 276)
    assert!(app.should_quit);
    app.should_quit = false;

    // 10. search_matches empty query (tui.rs:2465)
    assert!(crm::tui::search_matches("anything", ""));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_run_event_loop_with_test_backend() {
    use crossterm::event::Event as CEvent;
    use std::collections::VecDeque;

    let dir = make_temp_cm_dir("run_event_loop");
    copy_valid_people_to(&dir);
    let people = read_people(dir.to_str().unwrap()).unwrap();
    let mut app = App::new(
        dir.to_str().unwrap(),
        people,
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );
    app.today = NaiveDate::from_ymd_opt(2026, 3, 10).unwrap();

    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();

    let mut events = VecDeque::from([
        None,
        Some(CEvent::FocusGained),
        Some(CEvent::Key(key(KeyCode::Char('h')))),
        Some(CEvent::Key(key(KeyCode::Esc))),
        Some(CEvent::Key(key(KeyCode::Char('q')))),
    ]);

    crm::tui::run_event_loop(&mut terminal, &mut app, |_| {
        Ok(events.pop_front().flatten())
    })
    .unwrap();

    assert!(app.should_quit);
    assert!(events.is_empty());

    let mut app_err = App::new(
        dir.to_str().unwrap(),
        vec![],
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );
    let mut terminal_err = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let err = crm::tui::run_event_loop(&mut terminal_err, &mut app_err, |_| {
        Err(anyhow::anyhow!("simulated poll failure"))
    });
    assert!(err.is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_build_app_loads_events_and_errors() {
    let dir = make_temp_cm_dir("build_app");
    copy_valid_people_to(&dir);
    let people = read_people(dir.to_str().unwrap()).unwrap();
    let expected_people = people.len();

    fs::create_dir_all(dir.join("events")).unwrap();
    fs::write(
        dir.join("events/2026-05-01-meetup.yaml"),
        "title: Spring Meetup\ndate: 2026-05-01\n",
    )
    .unwrap();

    let app = crm::tui::build_app(
        dir.to_str().unwrap(),
        people,
        vec![],
        vec![],
        Some(7),
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    )
    .unwrap();

    assert_eq!(app.people.len(), expected_people);
    assert_eq!(app.events.len(), 1);
    assert_eq!(app.events[0].title, "Spring Meetup");
    assert_eq!(app.todo_days, Some(7));

    fs::write(dir.join("events/bad.txt"), "not yaml").unwrap();
    let err = crm::tui::build_app(
        dir.to_str().unwrap(),
        vec![],
        vec![],
        vec![],
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );
    assert!(err.is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_fixes_meetups_and_todo() {
    let tmp = std::path::Path::new("/tmp/cm");
    let today = chrono::Local::now().date_naive();
    let plus5 = today + chrono::Duration::days(5);
    let plus10 = today + chrono::Duration::days(10);

    let mut p_bday_in = make_person(tmp, "bday-in.yaml", "Alpha", vec![], vec![]);
    p_bday_in.birthday = Some(plus5.format("1990-%m-%d").to_string());
    p_bday_in.company = Some("Acme Corp".to_string());

    let mut p_bday_out = make_person(tmp, "bday-out.yaml", "Gamma", vec![], vec![]);
    p_bday_out.birthday = Some(plus10.format("1990-%m-%d").to_string());

    let mut p_no_todo_co = make_person(tmp, "no-todo-co.yaml", "Delta", vec![], vec![]);
    p_no_todo_co.company = Some("Acme Corp".to_string());

    let p_todo_exact = make_person(
        tmp,
        "todo-exact.yaml",
        "Epsilon",
        vec![],
        vec![Todo {
            date: plus5.format("%Y.%m.%d").to_string(),
            how: "Email".to_string(),
            text: "Exact boundary".to_string(),
        }],
    );

    let companies = vec![crm::Company {
        filename: "/tmp/cm/companies/acme.yaml".to_string(),
        name: "Acme Corp".to_string(),
        url: "https://acme.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![
            crm::Meetup {
                date: "2026.01.01".to_string(),
                group: "Rust".to_string(),
                comments: None,
            },
            crm::Meetup {
                date: "2026.02.01".to_string(),
                group: "Python".to_string(),
                comments: None,
            },
        ],
    }];

    let mut app = App::new(
        "/tmp/cm",
        vec![p_bday_in, p_bday_out, p_no_todo_co, p_todo_exact],
        companies,
        Some(5),
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    );

    let rows = crm::tui_todo::due_todos(&app);
    assert!(rows
        .iter()
        .any(|r| r.person_name == "Alpha" && r.is_birthday));
    assert!(!rows
        .iter()
        .any(|r| r.person_name == "Gamma" && r.is_birthday));
    assert!(rows
        .iter()
        .any(|r| r.person_name == "Epsilon" && !r.is_birthday));

    app.search_query = "turning".to_string();
    let bday_search = crm::tui_todo::due_todos(&app);
    assert!(bday_search
        .iter()
        .any(|r| r.person_name == "Alpha" && r.is_birthday));

    app.search_query = "Acme".to_string();
    let co_search = crm::tui_todo::due_todos(&app);
    assert!(co_search
        .iter()
        .any(|r| r.person_name == "Alpha" && r.is_birthday));
    assert!(co_search.iter().any(|r| r.person_name == "Delta"));
    let out = render_to_string(&mut app);
    assert!(out.contains("Delta"));
    app.search_query.clear();

    // TodoList: "-" company cell is not highlighted when searching "-"
    let mut p_dash_todo = make_person(
        tmp,
        "dash-todo.yaml",
        "Zeta",
        vec![],
        vec![Todo {
            date: plus5.format("%Y.%m.%d").to_string(),
            how: "Email".to_string(),
            text: "Task-dash".to_string(),
        }],
    );
    p_dash_todo.company = None;
    app.people.push(p_dash_todo);
    app.search_query = "-".to_string();
    let backend = ratatui::backend::TestBackend::new(100, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("Task-dash") {
            for x in 0..100 {
                if buf[(x, y)].symbol() == "-" && buf[(x, y)].bg == ratatui::style::Color::Yellow {
                    // Only "Task-dash" may be highlighted, not the standalone "-" company cell
                    let ctx: String = (x.saturating_sub(2)..(x + 3).min(100))
                        .map(|cx| buf[(cx, y)].symbol())
                        .collect();
                    assert!(ctx.contains("k-d"), "unexpected yellow '-' in {ctx:?}");
                }
            }
        }
    }
    app.search_query.clear();

    app.screen = Screen::MeetupsList;
    app.meetups_table_state.select(Some(0));
    let backend = ratatui::backend::TestBackend::new(80, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut row0_bg = None;
    let mut row1_bg = None;
    for y in 0..12 {
        let line: String = (0..80).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("2026.01.01") {
            row0_bg = Some(buf[(2, y)].bg);
        } else if line.contains("2026.02.01") {
            row1_bg = Some(buf[(2, y)].bg);
        }
    }
    assert_eq!(row0_bg, Some(ratatui::style::Color::DarkGray));
    assert_eq!(row1_bg, Some(ratatui::style::Color::Reset));
}

fn make_list_mutation_app() -> App {
    let tmp = std::path::Path::new("/tmp/cm");
    let mut p1 = make_person(tmp, "p1.yaml", "Alice", vec![], vec![]);
    p1.country = None;
    let mut p2 = make_person(tmp, "p2.yaml", "Bob", vec![], vec![]);
    p2.country = Some("US-A".to_string());
    let mut p3 = make_person(tmp, "p3.yaml", "Carol", vec![], vec![]);
    p3.country = Some("Canada".to_string());

    let companies = vec![
        crm::Company {
            filename: "/tmp/cm/companies/a.yaml".to_string(),
            name: "Alpha Co".to_string(),
            url: "https://unique-url.example.com".to_string(),
            address: None,
            comments: None,
            meetups: vec![],
        },
        crm::Company {
            filename: "/tmp/cm/companies/b.yaml".to_string(),
            name: "Beta Co".to_string(),
            url: "https://beta.example.com".to_string(),
            address: Some("123-Main".to_string()),
            comments: None,
            meetups: vec![],
        },
        crm::Company {
            filename: "/tmp/cm/companies/c.yaml".to_string(),
            name: "Gamma Co".to_string(),
            url: "https://gamma.example.com".to_string(),
            address: None,
            comments: None,
            meetups: vec![],
        },
    ];

    let contacts = vec![
        crm::GoogleContact {
            first_name: "G1".to_string(),
            last_name: "One".to_string(),
            organization_name: "Org".to_string(),
            organization_title: "Title".to_string(),
            email_1_label: "Work".to_string(),
            email_1_value: "g1@example.com".to_string(),
            phone_1_label: "Mobile".to_string(),
            phone_1_value: "+1-555-0100".to_string(),
            address_1_label: "Home".to_string(),
            address_1_formatted: "123 Main St".to_string(),
            notes: "Line 1\nLine 2\nLine 3\nLine 4".to_string(),
            ..Default::default()
        },
        crm::GoogleContact {
            first_name: "G2".to_string(),
            last_name: "Two".to_string(),
            ..Default::default()
        },
        crm::GoogleContact {
            first_name: "G3".to_string(),
            last_name: "Three".to_string(),
            ..Default::default()
        },
    ];

    App::new(
        "/tmp/cm",
        vec![p1, p2, p3],
        companies,
        None,
        TuiConfig::default(),
        test_locations(),
        test_people_config(),
    )
    .with_google_contacts(contacts)
}

#[test]
fn test_mutation_fixes_companies_list() {
    let mut app = make_list_mutation_app();

    // 1. CompaniesList: filter by URL, filter-active navigation + Backspace, empty Esc error, draw highlight
    app.screen = Screen::CompaniesList;
    app.companies_filter = "unique-url".to_string();
    assert_eq!(crm::tui_companies::company_rows(&app).len(), 1);
    app.companies_filter.clear();
    app.handle_key_event(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.error_message.is_some());
    app.error_message = None;

    app.companies_filter_active = true;
    app.companies_table_state.select(Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(1));
    app.handle_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
    assert_eq!(app.companies_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE));
    assert_eq!(app.companies_filter, "a");
    app.handle_key_event(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(app.companies_filter, "");
    app.companies_filter_active = false;

    app.companies_filter.clear();
    app.companies_table_state.select(Some(0));
    let backend = ratatui::backend::TestBackend::new(100, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut co0_bg = None;
    let mut co1_bg = None;
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("Alpha Co") {
            co0_bg = Some(buf[(2, y)].bg);
        } else if line.contains("Beta Co") {
            co1_bg = Some(buf[(2, y)].bg);
        }
    }
    assert_eq!(co0_bg, Some(ratatui::style::Color::DarkGray));
    assert_eq!(co1_bg, Some(ratatui::style::Color::Reset));

    app.companies_filter = "-".to_string();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut saw_yellow_dash_in_beta = false;
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("Alpha Co") {
            for x in 1..99 {
                if buf[(x, y)].symbol() == "-"
                    && buf[(x - 1, y)].symbol() == " "
                    && buf[(x + 1, y)].symbol() == " "
                {
                    assert_ne!(buf[(x, y)].bg, ratatui::style::Color::Yellow);
                }
            }
        } else if line.contains("Beta Co") {
            for x in 0..100 {
                if buf[(x, y)].symbol() == "-" && buf[(x, y)].bg == ratatui::style::Color::Yellow {
                    saw_yellow_dash_in_beta = true;
                }
            }
        }
    }
    assert!(saw_yellow_dash_in_beta);
    app.companies_filter.clear();
}

#[test]
fn test_mutation_fixes_people_list() {
    let mut app = make_list_mutation_app();
    let backend = ratatui::backend::TestBackend::new(100, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();

    // 2. PeopleList: filter-active navigation + Backspace, empty Esc error, draw highlight & "-" country
    app.screen = Screen::PeopleList;
    app.handle_key_event(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.error_message.is_some());
    app.error_message = None;

    app.people_filter_active = true;
    app.people_table_state.select(Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(1));
    app.handle_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
    assert_eq!(app.people_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE));
    assert_eq!(app.people_country_filter, "u");
    app.handle_key_event(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(app.people_country_filter, "");
    app.people_filter_active = false;

    app.people_country_filter.clear();
    app.people_table_state.select(Some(0));
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut p0_bg = None;
    let mut p1_bg = None;
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("Alice") {
            p0_bg = Some(buf[(2, y)].bg);
            for x in 0..100 {
                if buf[(x, y)].symbol() == "-" {
                    assert_ne!(buf[(x, y)].fg, ratatui::style::Color::Yellow);
                }
            }
        } else if line.contains("Bob") {
            p1_bg = Some(buf[(2, y)].bg);
        }
    }
    assert_eq!(p0_bg, Some(ratatui::style::Color::DarkGray));
    assert_eq!(p1_bg, Some(ratatui::style::Color::Reset));

    app.people_country_filter = "-".to_string();
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut saw_yellow_dash_in_bob = false;
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("Bob") {
            for x in 0..100 {
                if buf[(x, y)].symbol() == "-" && buf[(x, y)].bg == ratatui::style::Color::Yellow {
                    saw_yellow_dash_in_bob = true;
                }
            }
        }
    }
    assert!(saw_yellow_dash_in_bob);
    app.people_country_filter.clear();
}

#[test]
fn test_mutation_fixes_google_list() {
    let mut app = make_list_mutation_app();
    let backend = ratatui::backend::TestBackend::new(100, 12);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();

    // 3. GoogleContactsList & GoogleContactDetail: filter-active nav, empty Esc error, draw highlight, detail scroll
    app.screen = Screen::GoogleContactsList;
    app.handle_key_event(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.error_message.is_some());
    app.error_message = None;

    app.google_contacts_filter_active = true;
    app.google_contacts_table_state.select(Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(1));
    app.handle_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(0));
    app.handle_key_event(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(2));
    app.handle_key_event(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
    assert_eq!(app.google_contacts_table_state.selected(), Some(0));
    app.google_contacts_filter_active = false;

    app.google_contacts_table_state.select(Some(0));
    terminal.draw(|f| app.draw(f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut g0_bg = None;
    let mut g1_bg = None;
    for y in 0..12 {
        let line: String = (0..100).map(|x| buf[(x, y)].symbol()).collect();
        if line.contains("G1") {
            g0_bg = Some(buf[(2, y)].bg);
        } else if line.contains("G2") {
            g1_bg = Some(buf[(2, y)].bg);
        }
    }
    assert_eq!(g0_bg, Some(ratatui::style::Color::DarkGray));
    assert_eq!(g1_bg, Some(ratatui::style::Color::Reset));

    // GoogleContactDetail scrolling: Down boundary, PageDown addition
    app.tui_config.page_size = 3;
    app.screen = Screen::GoogleContactDetail(Box::new(crm::tui_google::GoogleContactDetailState {
        contact_idx: 0,
        scroll_offset: 0,
    }));
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    app.handle_key_event(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
    if let Screen::GoogleContactDetail(ref st) = app.screen {
        assert_eq!(st.scroll_offset, 5);
    } else {
        panic!("expected GoogleContactDetail");
    }
    app.handle_key_event(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
    let end_offset = match app.screen {
        Screen::GoogleContactDetail(ref st) => st.scroll_offset,
        _ => panic!("expected GoogleContactDetail"),
    };
    assert!(end_offset > 5);
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    if let Screen::GoogleContactDetail(ref st) = app.screen {
        assert_eq!(st.scroll_offset, end_offset);
    }
}

#[test]
fn test_copy_cut_paste_and_bracketed_paste_across_edit_boxes() {
    use crossterm::event::Event as CEvent;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    let dir = make_temp_cm_dir("copy_cut_paste");
    let today = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
    let mut app = App::with_config(
        dir.to_string_lossy().to_string(),
        vec![],
        None,
        today,
        TuiConfig::default(),
    )
    .with_locations(test_locations())
    .with_people_config(test_people_config());

    let ctrl = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
    let alt = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT);

    // 1. NewPerson "Edit name" modal: Ctrl+V on empty clipboard does NOT insert 'v',
    //    Ctrl+C copies, Ctrl+X cuts, Ctrl+V / Ctrl+Y paste, Alt/other Ctrl keys ignored.
    app.screen = Screen::PeopleList;
    app.handle_key_event(ctrl('a')); // NewPerson
    app.handle_key_event(key(KeyCode::Enter)); // Edit name modal
    app.handle_key_event(ctrl('v')); // empty clipboard -> no 'v' inserted
    app.handle_key_event(ctrl('z')); // other Ctrl key -> ignored
    app.handle_key_event(alt('v')); // Alt key -> ignored
    type_str(&mut app, "Alice");
    app.handle_key_event(ctrl('c'));
    assert_eq!(app.clipboard, "Alice");
    app.handle_key_event(ctrl('x'));
    assert_eq!(app.clipboard, "Alice");
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(ctrl('y'));
    app.handle_key_event(key(KeyCode::Enter)); // save Name -> "Alice Alice"
    if let Screen::NewPerson(ref st) = app.screen {
        assert_eq!(st.draft.name, "Alice Alice");
    } else {
        panic!("expected NewPerson");
    }

    // 2. Bracketed paste via run_event_loop on NewPerson EditModal::Text (normalizes newlines)
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    app.handle_key_event(key(KeyCode::Enter)); // Edit name modal again
    let mut loop_events = vec![
        Some(CEvent::FocusGained),
        Some(CEvent::Paste("Jane\r\nDoe".to_string())),
        Some(CEvent::Key(key(KeyCode::Enter))),
        Some(CEvent::Key(key(KeyCode::Esc))),
        Some(CEvent::Key(key(KeyCode::Char('f')))),
        Some(CEvent::Key(key(KeyCode::Char('q')))),
    ]
    .into_iter();
    crm::tui::run_event_loop(&mut terminal, &mut app, |_| {
        Ok(loop_events.next().unwrap_or(None))
    })
    .unwrap();
    assert!(app.should_quit);
    app.should_quit = false;

    // 3. PersonDetail: MultiLineText Ctrl+V & ItemEditor Date/Text copy/cut/paste + handle_paste_event
    app.handle_key_event(ctrl('a')); // NewPerson
                                     // Move to Comment (MultiLineText)
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Enter)); // Edit name
    app.handle_key_event(ctrl('x')); // clear if any
    app.clipboard = "Hello\nWorld".to_string();
    app.handle_key_event(ctrl('v')); // single-line normalizes \n -> space
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::NewPerson(ref st) = app.screen {
        assert_eq!(st.draft.name, "Hello World");
    }
    // Open MultiLineText (Comment)
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl('v')); // TextArea Ctrl+V pastes from app.clipboard
    app.handle_key_event(ctrl('s'));
    if let Screen::NewPerson(ref st) = app.screen {
        assert_eq!(st.draft.comment.as_deref(), Some("Hello\nWorld"));
    }
    // Open ItemEditor via Ctrl+A
    app.handle_key_event(ctrl('a')); // ItemEditor on Date field
    app.handle_key_event(ctrl('c')); // copy Date
    app.handle_key_event(ctrl('x')); // cut Date
    app.handle_key_event(ctrl('v')); // paste Date back
    app.handle_key_event(key(KeyCode::Tab)); // How
    app.handle_key_event(key(KeyCode::Tab)); // Text (TextArea)
    app.handle_key_event(ctrl('v')); // paste Date into TextArea
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f'))); // discard ItemEditor
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f'))); // discard NewPerson -> TodoList

    // 4. Company edit boxes: CompanyModal::Text & CompanyModal::MeetupEditor
    app.handle_key_event(ctrl('g'));
    app.handle_key_event(key(KeyCode::Char('c'))); // CompaniesList
    app.handle_key_event(ctrl('a')); // NewCompany
    app.handle_key_event(key(KeyCode::Enter)); // CompanyModal::Text (Name)
    type_str(&mut app, "Acme");
    app.handle_key_event(ctrl('c'));
    app.handle_key_event(ctrl('x'));
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::NewCompany(ref st) = app.screen {
        assert_eq!(st.draft.name, "Acme");
    }
    app.handle_key_event(ctrl('a')); // MeetupEditor (Date)
    app.handle_key_event(ctrl('x')); // cut default date
    app.handle_key_event(ctrl('v')); // paste date back
    app.handle_key_event(key(KeyCode::Tab)); // Group
    app.handle_key_event(ctrl('v')); // paste into Group
    app.handle_key_event(key(KeyCode::Tab)); // Comments (TextArea)
    app.handle_key_event(ctrl('v')); // paste into Comments
    app.handle_key_event(key(KeyCode::Esc)); // close MeetupEditor
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::Char('f'))); // discard NewCompany -> CompaniesList

    // 5. Event edit boxes: EventEditModal::Text (single-line Title & multiline Notes)
    app.handle_key_event(ctrl('g'));
    app.handle_key_event(key(KeyCode::Char('e'))); // EventsList
    app.handle_key_event(ctrl('a')); // NewEvent
    app.handle_key_event(key(KeyCode::Enter)); // Title modal (single-line)
    type_str(&mut app, "Conf");
    app.handle_key_event(ctrl('c'));
    app.handle_key_event(ctrl('x'));
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(key(KeyCode::Enter));
    if let Screen::NewEvent(ref st) = app.screen {
        assert_eq!(st.draft.title, "Conf");
    }
    // Navigate to Notes (multiline EventEditModal::Text)
    for _ in 0..6 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.clipboard = "Line1\nLine2".to_string();
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(ctrl('s'));
    if let Screen::NewEvent(ref st) = app.screen {
        assert_eq!(st.draft.notes.as_deref(), Some("Line1\nLine2"));
    }
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::Char('f'))); // discard NewEvent -> EventsList

    // 6. Config edit boxes: PageSizeInput & ListItemInput
    app.handle_key_event(ctrl('g'));
    app.handle_key_event(key(KeyCode::Char('s'))); // Config
    app.handle_key_event(key(KeyCode::Enter)); // PageSizeInput
    app.handle_key_event(ctrl('c'));
    app.handle_key_event(ctrl('x'));
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down)); // Countries
    app.handle_key_event(key(KeyCode::Enter)); // ListEditor
    app.handle_key_event(ctrl('a')); // ListItemInput
    type_str(&mut app, "France");
    app.handle_key_event(ctrl('x'));
    app.handle_key_event(ctrl('v'));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc)); // close ListEditor
    app.handle_key_event(key(KeyCode::Esc)); // ConfirmClose
    app.handle_key_event(key(KeyCode::Char('f'))); // discard Config
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_standalone_item_create_and_validation() {
    let dir = make_temp_cm_dir("standalone-items-create");
    let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let mut app =
        App::with_today(&dir, vec![], None, today).with_people_config(test_people_config());

    // Ctrl+A on TodoList opens the New Item modal
    app.handle_key_event(ctrl_key('a'));
    assert!(app.item_modal.is_some());
    assert!(app.is_textarea_active());
    assert!(app.is_text_edit_active());
    let rendered = render_to_string(&mut app);
    assert!(rendered.contains("New Item"));
    assert!(rendered.contains("TODO"));

    // Validation: too few visible chars
    type_str(&mut app, "abc");
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("at least 5 visible characters")));
    app.handle_key_event(key(KeyCode::Esc));

    // Paste into Text and cycle Status / Date / How
    app.handle_paste_event("defgh");
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    assert!(!app.is_textarea_active());
    assert!(!app.is_text_edit_active());
    app.handle_key_event(key(KeyCode::Down)); // Todo -> Done
    app.handle_key_event(key(KeyCode::Down)); // Done -> Skipped
    app.handle_key_event(key(KeyCode::Up)); // Skipped -> Done
    app.handle_key_event(key(KeyCode::Char('s'))); // Skipped
    app.handle_key_event(key(KeyCode::Char('d'))); // Done
    app.handle_key_event(key(KeyCode::Char('t'))); // Todo

    app.handle_key_event(key(KeyCode::Tab)); // Status -> Repeat
    assert!(!app.is_text_edit_active());
    app.handle_key_event(key(KeyCode::Tab)); // Repeat -> Date
    assert!(app.is_text_edit_active());
    app.handle_key_event(key(KeyCode::BackTab)); // Date -> Repeat
    app.handle_key_event(key(KeyCode::BackTab)); // Repeat -> Status
    app.handle_key_event(key(KeyCode::BackTab)); // Status -> Text
    app.handle_key_event(key(KeyCode::BackTab)); // Text -> How
    app.handle_key_event(key(KeyCode::BackTab)); // How -> Date
    app.handle_paste_event(""); // no-op paste

    // Save without How selected fails
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .error_message
        .as_deref()
        .is_some_and(|m| m.contains("Please select a channel")));
    app.handle_key_event(key(KeyCode::Esc));

    // Select How channel
    app.handle_key_event(key(KeyCode::Tab)); // Date -> How
    app.handle_key_event(key(KeyCode::Down)); // first channel
    app.handle_key_event(key(KeyCode::Up)); // None
    app.handle_key_event(key(KeyCode::Char(' '))); // first channel
    app.handle_key_event(key(KeyCode::Backspace)); // None
    app.handle_key_event(key(KeyCode::Char('e'))); // "Email"

    // Esc opens confirm close when modified; test navigation & Keep editing
    app.handle_key_event(key(KeyCode::Esc));
    let confirm_render = render_to_string(&mut app);
    assert!(confirm_render.contains("Unsaved Item Changes"));
    app.handle_key_event(key(KeyCode::Down)); // Keep editing
    app.handle_key_event(key(KeyCode::Up)); // Save before closing
    app.handle_key_event(key(KeyCode::Down)); // Keep editing
    app.handle_key_event(key(KeyCode::Enter)); // Keep editing
    assert!(app.item_modal.is_some());

    // Esc -> Save via 's'
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(app.item_modal.is_none());
    assert_eq!(app.items.len(), 1);
    assert!(dir.join("items").join("2026-12-24-abcdefgh.yaml").exists());

    // Forget changes ('f') discards a new item
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "discard me");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(app.item_modal.is_none());
    assert_eq!(app.items.len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_standalone_item_edit_postpone_and_filter() {
    let dir = make_temp_cm_dir("standalone-items-edit");
    let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let item_path = dir
        .join("items")
        .join("2026-12-24-follow-up.yaml")
        .to_string_lossy()
        .to_string();
    let item = crm::Item {
        filename: item_path.clone(),
        date: "2026.12.24".to_string(),
        how: "Email".to_string(),
        text: "Follow up on proposal".to_string(),
        status: crm::ItemStatus::Todo,
        repeat: crm::Recurrence::None,
    };
    crm::save_item(&item, &test_people_config()).unwrap();

    let mut app = App::with_today(&dir, vec![], None, today)
        .with_people_config(test_people_config())
        .with_items(vec![item]);
    assert_eq!(app.due_todos().len(), 1);

    // Pressing 'Del' on a standalone item opens Delete TODO modal (not Delete Person); Esc cancels
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app.delete_person_modal.is_none());
    assert!(app.delete_todo_modal.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    assert!(app.delete_todo_modal.is_none());

    // Pressing 'p' on a standalone item postpones it
    app.handle_key_event(key(KeyCode::Char('p')));
    assert!(app.postpone_modal.is_some());
    app.handle_key_event(key(KeyCode::Char('a'))); // +1d
    assert_eq!(app.items[0].date, "2026.12.25");

    // Search filter hides non-matching standalone item
    app.handle_key_event(key(KeyCode::Char('/')));
    type_str(&mut app, "nomatch");
    assert!(app.due_todos().is_empty());
    app.handle_key_event(key(KeyCode::Esc));
    assert_eq!(app.due_todos().len(), 1);

    // todo_days filter hides future standalone item
    app.todo_days = Some(0);
    assert!(app.due_todos().is_empty());
    app.todo_days = None;
    assert_eq!(app.due_todos().len(), 1);

    // Enter on standalone item opens Edit Item modal; change status to Done and save via confirm-close Enter
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.item_modal.is_some());
    let edit_render = render_to_string(&mut app);
    assert!(edit_render.contains("Edit Item"));
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    app.handle_key_event(key(KeyCode::Char('d'))); // Done
    app.handle_key_event(key(KeyCode::Esc)); // confirm close
    app.handle_key_event(key(KeyCode::Enter)); // Save before closing
    assert!(app.item_modal.is_none());
    assert_eq!(app.items[0].status, crm::ItemStatus::Done);
    assert!(app.due_todos().is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_standalone_item_recurring_done_and_skipped() {
    let dir = make_temp_cm_dir("standalone-items-recurring");
    let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let mut app =
        App::with_today(&dir, vec![], None, today).with_people_config(test_people_config());

    // Create a recurring monthly item via Ctrl+A
    app.handle_key_event(ctrl_key('a'));
    type_str(&mut app, "Pay monthly rent");
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    app.handle_key_event(key(KeyCode::Tab)); // Status -> Repeat
    app.handle_key_event(key(KeyCode::Down)); // None -> Daily
    app.handle_key_event(key(KeyCode::Up)); // Daily -> None
    app.handle_key_event(key(KeyCode::Char(' '))); // None -> Daily
    app.handle_key_event(key(KeyCode::Char('w'))); // Weekly
    app.handle_key_event(key(KeyCode::Char('y'))); // Yearly
    app.handle_key_event(key(KeyCode::Char('n'))); // None
    app.handle_key_event(key(KeyCode::Char('d'))); // Daily
    app.handle_key_event(key(KeyCode::Char('m'))); // Monthly
    app.handle_key_event(key(KeyCode::Tab)); // Repeat -> Date
    app.handle_key_event(key(KeyCode::Tab)); // Date -> How
    app.handle_key_event(key(KeyCode::Char('e'))); // Email
    app.handle_key_event(ctrl_key('s'));
    assert!(app.item_modal.is_none());
    assert_eq!(app.items.len(), 1);
    assert_eq!(app.items[0].repeat, crm::Recurrence::Monthly);

    // Mark it Done -> spawns next occurrence on 2027.01.24
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    app.handle_key_event(key(KeyCode::Char('d'))); // Done
    app.handle_key_event(ctrl_key('s'));
    assert_eq!(app.items.len(), 2);
    assert_eq!(app.items[0].status, crm::ItemStatus::Done);
    assert_eq!(app.items[1].status, crm::ItemStatus::Todo);
    assert_eq!(app.items[1].date, "2027.01.24");
    assert_eq!(app.items[1].repeat, crm::Recurrence::Monthly);
    assert_eq!(app.due_todos().len(), 1);

    // Mark the spawned item Skipped -> spawns next occurrence on 2027.02.24
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Tab)); // Text -> Status
    app.handle_key_event(key(KeyCode::Char('s'))); // Skipped
    app.handle_key_event(ctrl_key('s'));
    assert_eq!(app.items.len(), 3);
    assert_eq!(app.items[1].status, crm::ItemStatus::Skipped);
    assert_eq!(app.items[2].status, crm::ItemStatus::Todo);
    assert_eq!(app.items[2].date, "2027.02.24");
    assert_eq!(app.due_todos().len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_people_list_delete_person_with_del() {
    let dir = make_temp_cm_dir("people-delete");
    copy_valid_people_to(&dir);
    let people = read_people(dir.to_str().unwrap()).expect("read people");
    let initial_len = people.len();
    let today = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
    let mut app = App::with_today(&dir, people, None, today);
    app.screen = Screen::PeopleList;
    crm::tui_people::normalize_people_selection(&mut app);

    // Press 'Del' to open Confirm Delete Person modal
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app.delete_person_modal.is_some());
    let target_file = app.people[app.delete_person_modal.as_ref().unwrap().person_idx]
        .filename
        .clone();

    // Cancel with 'n'
    app.handle_key_event(key(KeyCode::Char('n')));
    assert!(app.delete_person_modal.is_none());
    assert_eq!(app.people.len(), initial_len);
    assert!(std::path::Path::new(&target_file).exists());

    // Press 'Del' again and confirm with 'y'
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app.delete_person_modal.is_some());
    app.handle_key_event(key(KeyCode::Char('y')));
    assert!(app.delete_person_modal.is_none());
    assert_eq!(app.people.len(), initial_len - 1);
    assert!(!std::path::Path::new(&target_file).exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_tui_todo_list_delete_todo_and_item_with_del() {
    let dir = make_temp_cm_dir("todo-delete");
    copy_valid_people_to(&dir);
    let people = read_people(dir.to_str().unwrap()).expect("read people");
    let today = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();

    let item_path = dir
        .join("items")
        .join("2026-12-20-standalone.yaml")
        .to_string_lossy()
        .to_string();
    let item = crm::Item {
        filename: item_path.clone(),
        date: "2026.12.20".to_string(),
        how: "Email".to_string(),
        text: "Standalone to delete".to_string(),
        status: crm::ItemStatus::Todo,
        repeat: crm::Recurrence::None,
    };
    crm::save_item(&item, &test_people_config()).unwrap();

    let mut app = App::with_today(&dir, people, None, today)
        .with_locations(test_locations())
        .with_people_config(test_people_config())
        .with_items(vec![item]);

    // Select the standalone item (earliest date 2026.12.20? Let's find it)
    let standalone_pos = app
        .due_todos()
        .iter()
        .position(|r| r.item_idx.is_some())
        .unwrap();
    app.table_state.select(Some(standalone_pos));
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app.delete_todo_modal.is_some());
    let popup = render_to_string(&mut app);
    assert!(popup.contains("Confirm Delete TODO"));
    assert!(popup.contains("Standalone to delete"));

    // Enter / Space have no default action
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.delete_todo_modal.is_some());
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.delete_todo_modal.is_some());

    // Confirm with 'y' deletes the standalone item and its file
    app.handle_key_event(key(KeyCode::Char('y')));
    assert!(app.delete_todo_modal.is_none());
    assert!(app.items.is_empty());
    assert!(!std::path::Path::new(&item_path).exists());

    // Now select a person's TODO item
    let person_todo_pos = app
        .due_todos()
        .iter()
        .position(|r| r.todo_idx.is_some())
        .unwrap();
    let row = app.due_todos()[person_todo_pos].clone();
    let pidx = row.person_idx;
    let initial_todos = app.people[pidx].todo.len();
    app.table_state.select(Some(person_todo_pos));

    // 'Del' then 'n' cancels
    app.handle_key_event(key(KeyCode::Delete));
    assert!(app.delete_todo_modal.is_some());
    app.handle_key_event(key(KeyCode::Char('n')));
    assert!(app.delete_todo_modal.is_none());
    assert_eq!(app.people[pidx].todo.len(), initial_todos);

    // 'Del' then 'y' deletes the TODO from the person and saves
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Char('y')));
    assert!(app.delete_todo_modal.is_none());
    assert!(app.error_message.is_none());
    assert_eq!(app.people[pidx].todo.len(), initial_todos - 1);

    // 'Del' on a birthday or person-without-todos row does nothing
    if let Some(non_todo_pos) = app
        .due_todos()
        .iter()
        .position(|r| r.todo_idx.is_none() && r.item_idx.is_none())
    {
        app.table_state.select(Some(non_todo_pos));
        app.handle_key_event(key(KeyCode::Delete));
        assert!(app.delete_todo_modal.is_none());
    }

    let _ = fs::remove_dir_all(&dir);
}
