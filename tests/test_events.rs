use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use crm::events::{
    read_event_tasks_config, read_organized_events, save_organized_event, slugify_event_filename,
    validate_event_filename, validate_organized_event, EventTasksConfig, OrganizedEvent,
};
use crm::tui::{App, Screen};
use crm::{Person, Status};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::Terminal;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl_key(ch: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL)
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

fn make_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crm-events-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn sample_person(name: &str) -> Person {
    Person {
        filename: crm::slugify_person_filename(name),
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
        status: Status::Active,
        languages: vec![],
        todo: vec![],
        events: vec![],
        comment: None,
    }
}

#[test]
fn test_event_tasks_config_and_slugify() {
    let tmp = make_temp_dir("config");
    let empty_cfg = read_event_tasks_config(tmp.to_str().unwrap()).expect("missing events.toml ok");
    assert!(empty_cfg.tasks.is_empty());

    fs::write(
        tmp.join("events.toml"),
        "tasks = [\"Agree upon the date\", \"Get talk title\", \"Upload video\"]\n",
    )
    .expect("write events.toml");
    let cfg = read_event_tasks_config(tmp.to_str().unwrap()).expect("read events.toml");
    assert_eq!(cfg.tasks.len(), 3);

    fs::write(tmp.join("events.toml"), "tasks = [\"Dup\", \"Dup\"]\n").expect("write dup");
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    assert_eq!(
        slugify_event_filename("Rust Async Talk 2026!"),
        "rust-async-talk-2026.yaml"
    );
    assert_eq!(
        slugify_event_filename("Café & Zürich Meetup"),
        "cafe-zurich-meetup.yaml"
    );
    assert!(validate_event_filename("rust-async-talk-2026.yaml").is_ok());
    assert!(validate_event_filename("skeleton.yaml").is_err());
    assert!(validate_event_filename("Bad_Name.yaml").is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_organized_event_validation_and_roundtrip() {
    let tmp = make_temp_dir("roundtrip");
    let people = vec![sample_person("Alice Smith")];
    let cfg = EventTasksConfig {
        tasks: vec![
            "Agree upon the date".to_string(),
            "Create registration page".to_string(),
        ],
    };

    let filepath = tmp.join("events/rust-meetup.yaml");
    let ev = OrganizedEvent {
        filename: filepath.to_string_lossy().to_string(),
        title: "Rust Meetup".to_string(),
        date: Some("2026.12.10".to_string()),
        speakers: vec!["alice-smith.yaml".to_string()],
        url: Some("https://example.com/register".to_string()),
        permalink: None,
        notes: Some("Line 1\nLine 2".to_string()),
        done_tasks: vec!["Agree upon the date".to_string()],
    };
    save_organized_event(&ev, &people, &cfg).expect("save event");
    let yaml = fs::read_to_string(&filepath).expect("read yaml");
    assert!(!yaml.contains("filename:"));
    assert!(yaml.contains("permalink:\n") || yaml.contains("permalink:"));
    assert!(!yaml.contains("permalink: null"));

    let loaded = read_organized_events(tmp.to_str().unwrap()).expect("read events");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].title, "Rust Meetup");
    assert_eq!(loaded[0].done_tasks, vec!["Agree upon the date"]);

    // Unknown speaker fails validation
    let mut bad = ev.clone();
    bad.speakers = vec!["unknown-person.yaml".to_string()];
    assert!(validate_organized_event(&bad, &people, &cfg).is_err());

    // Invalid date fails validation
    let mut bad_date = ev.clone();
    bad_date.date = Some("2026-12-10".to_string());
    assert!(validate_organized_event(&bad_date, &people, &cfg).is_err());

    // Unknown done task fails validation
    let mut bad_task = ev;
    bad_task.done_tasks = vec!["Nonexistent task".to_string()];
    assert!(validate_organized_event(&bad_task, &people, &cfg).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_tab_create_and_checklist_toggle() {
    let tmp = make_temp_dir("tui");
    let people = vec![sample_person("Alice Smith"), sample_person("Bob Jones")];
    let cfg = EventTasksConfig {
        tasks: vec![
            "Agree upon the date".to_string(),
            "Get the title of the talk".to_string(),
            "Upload video recording".to_string(),
        ],
    };
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, people, None, today).with_events(vec![], cfg);

    // Tab cycles TodoList -> MeetupsList -> CompaniesList -> EventsList -> PeopleList -> TodoList
    assert!(matches!(app.screen, Screen::TodoList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::MeetupsList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::CompaniesList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::EventsList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::PeopleList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::TodoList));

    // Shift+Tab cycles backward TodoList -> PeopleList -> EventsList -> CompaniesList -> MeetupsList -> TodoList
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::PeopleList));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::EventsList));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::CompaniesList));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::MeetupsList));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::TodoList));

    // Move back to EventsList and verify Ctrl+A and 'a' both create a new event
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));
    app.handle_key_event(key(KeyCode::Char('a')));
    assert!(matches!(app.screen, Screen::NewEvent(_)));

    // Edit Title (focus 0)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Systems Talk");
    app.handle_key_event(key(KeyCode::Enter));

    // Move to Speakers (index 3: Title, Filename, Date, Speakers) and toggle Alice Smith
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    // Jump to Tasks section via Tab and toggle first task with Space
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Char(' ')));

    // Save new event via Ctrl+S
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());
    assert!(matches!(app.screen, Screen::EventDetail(_)));

    let detail_view = render_to_string(&mut app);
    assert!(detail_view.contains("Done: 1/3"));
    assert!(detail_view.contains("[x] Agree upon the date"));
    assert!(detail_view.contains("[ ] Get the title of the talk"));

    // Toggle second task in EventDetail and verify immediate persistence
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.error_message.is_none());

    let loaded = read_organized_events(tmp.to_str().unwrap()).expect("reload events");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].title, "Systems Talk");
    assert_eq!(loaded[0].speakers, vec!["alice-smith.yaml"]);
    let events_view = render_to_string(&mut app);
    assert!(events_view.contains("Alice Smith"));
    assert_eq!(
        loaded[0].done_tasks,
        vec![
            "Agree upon the date".to_string(),
            "Get the title of the talk".to_string()
        ]
    );

    // Esc returns to EventsList showing 2/3 done
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));
    let list_view = render_to_string(&mut app);
    assert!(list_view.contains("Systems Talk"));
    assert!(list_view.contains("2/3 done"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_speaker_search_filter() {
    let tmp = make_temp_dir("speaker-search");
    let people = vec![
        sample_person("Alice Smith"),
        sample_person("Bob Jones"),
        sample_person("José García"),
    ];
    let cfg = EventTasksConfig::default();
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, people, None, today).with_events(vec![], cfg);

    // Go to EventsList -> NewEvent -> Speakers (index 3: Title, Filename, Date, Speakers)
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Char('a')));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));

    // Type "jose" (ASCII) to match "José García"
    type_str(&mut app, "jose");
    let modal_view = render_to_string(&mut app);
    assert!(modal_view.contains("Search: jose|"));
    assert!(modal_view.contains("José García"));
    assert!(!modal_view.contains("Alice Smith"));

    // Toggle José García with Space, clear filter with Backspace, then search "bob"
    app.handle_key_event(key(KeyCode::Char(' ')));
    for _ in 0..4 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "bob");
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    if let Screen::NewEvent(st) = &app.screen {
        assert_eq!(
            st.draft.speakers,
            vec!["bob-jones.yaml", "jose-garcia.yaml"]
        );
    } else {
        panic!("Expected NewEvent screen");
    }
    let detail_view = render_to_string(&mut app);
    assert!(detail_view.contains("Bob Jones, José García"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_events_skeleton_config_parses_and_validates() {
    let content = std::fs::read_to_string("events.toml.example").expect("read events.toml.example");
    let config: EventTasksConfig = toml::from_str(&content).expect("parse events.toml.example");
    assert!(!config.tasks.is_empty());
    crm::events::validate_event_tasks_config(&config)
        .expect("events.toml.example should pass validation");
}
