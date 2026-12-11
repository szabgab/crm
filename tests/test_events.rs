use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use crm::events::{
    read_event_tasks_config, read_organized_events, save_organized_event, slugify_event_filename,
    validate_event_filename, validate_organized_event, EventTasksConfig, OrganizedEvent,
};
use crm::tui::{App, Screen};
use crm::Person;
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
        status: "Active".to_string(),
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

    // Tab cycles TodoList -> MeetupsList -> CompaniesList -> EventsList -> PeopleList -> GoogleContactsList -> TodoList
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
    assert!(matches!(app.screen, Screen::GoogleContactsList));
    app.handle_key_event(key(KeyCode::Tab));
    assert!(matches!(app.screen, Screen::TodoList));

    // Shift+Tab cycles backward TodoList -> GoogleContactsList -> PeopleList -> EventsList -> CompaniesList -> MeetupsList -> TodoList
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::GoogleContactsList));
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
    app.handle_key_event(ctrl_key('a'));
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
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));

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

#[test]
fn test_events_validation_and_error_paths() {
    let tmp = make_temp_dir("err-paths");

    // Empty and duplicate task names in events.toml
    fs::write(tmp.join("events.toml"), "tasks = [\"\"]\n").unwrap();
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    fs::write(tmp.join("events.toml"), "tasks = [\"Venue\", \"Venue\"]\n").unwrap();
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    // read_organized_events ignores skeleton.yaml, .swp, and subdirs, errors on bad ext / name / yaml
    let ev_dir = tmp.join("events");
    fs::create_dir_all(ev_dir.join("subdir")).unwrap();
    fs::write(ev_dir.join("skeleton.yaml"), "title: ignored\n").unwrap();
    fs::write(ev_dir.join(".foo.yaml.swp"), "ignored").unwrap();
    assert!(read_organized_events(tmp.to_str().unwrap())
        .unwrap()
        .is_empty());

    fs::write(ev_dir.join("bad.txt"), "x").unwrap();
    assert!(read_organized_events(tmp.to_str().unwrap()).is_err());
    fs::remove_file(ev_dir.join("bad.txt")).unwrap();

    fs::write(ev_dir.join("BadName.yaml"), "title: x\n").unwrap();
    assert!(read_organized_events(tmp.to_str().unwrap()).is_err());
    fs::remove_file(ev_dir.join("BadName.yaml")).unwrap();

    fs::write(ev_dir.join("broken.yaml"), "not: [valid: yaml").unwrap();
    assert!(read_organized_events(tmp.to_str().unwrap()).is_err());
    fs::remove_file(ev_dir.join("broken.yaml")).unwrap();

    assert_eq!(slugify_event_filename("!!!"), "");
    assert!(validate_event_filename("skeleton.yaml").is_err());

    // validate_organized_event error paths: empty title, bad date, unknown speaker, unknown task
    let cfg = EventTasksConfig {
        tasks: vec!["Venue".to_string()],
    };
    let mut ev = OrganizedEvent {
        filename: ev_dir.join("ev.yaml").to_string_lossy().to_string(),
        title: "   ".to_string(),
        date: None,
        speakers: vec![],
        url: None,
        permalink: None,
        notes: None,
        done_tasks: vec![],
    };
    assert!(validate_organized_event(&ev, &[], &cfg).is_err());
    ev.title = "Valid".to_string();
    ev.date = Some("2026-11-21".to_string());
    assert!(validate_organized_event(&ev, &[], &cfg).is_err());
    ev.date = Some("2026.11.21".to_string());
    ev.speakers = vec!["unknown.yaml".to_string()];
    assert!(validate_organized_event(&ev, &[], &cfg).is_err());
    ev.speakers.clear();
    ev.done_tasks.push("UnknownTask".to_string());
    assert!(validate_organized_event(&ev, &[], &cfg).is_err());

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_coverage_modals_edit_and_help() {
    let tmp = make_temp_dir("tui-cov");
    let people = vec![sample_person("Alice Smith"), sample_person("Bob Jones")];
    let cfg = EventTasksConfig {
        tasks: vec!["Venue".to_string(), "Speakers".to_string()],
    };
    let ev1 = OrganizedEvent {
        filename: tmp
            .join("events/alpha-talk.yaml")
            .to_string_lossy()
            .to_string(),
        title: "Alpha Talk".to_string(),
        date: Some("2026.12.01".to_string()),
        speakers: vec!["alice-smith.yaml".to_string()],
        url: None,
        permalink: None,
        notes: None,
        done_tasks: vec![],
    };
    let ev2 = OrganizedEvent {
        filename: tmp
            .join("events/beta-talk.yaml")
            .to_string_lossy()
            .to_string(),
        title: "Beta Talk".to_string(),
        date: Some("2026.12.10".to_string()),
        speakers: vec![],
        url: Some("https://beta.example.com".to_string()),
        permalink: Some("https://beta.example.com/p".to_string()),
        notes: Some("Notes".to_string()),
        done_tasks: vec![],
    };
    save_organized_event(&ev1, &people, &cfg).unwrap();
    save_organized_event(&ev2, &people, &cfg).unwrap();

    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, people, None, today).with_events(vec![ev1, ev2], cfg);

    // Switch to EventsList via Shift+Tab three times (Todo -> GoogleContacts -> People -> Events)
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::BackTab));
    assert!(matches!(app.screen, Screen::EventsList));

    // Help popup on EventsList
    app.handle_key_event(key(KeyCode::Char('h')));
    let help_view = render_to_string(&mut app);
    assert!(help_view.contains("Events Listing"));
    app.handle_key_event(key(KeyCode::Esc));

    // Navigation on EventsList: Down, Up, End, Home, PageDown, PageUp
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));

    // Open EventDetail for first event
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::EventDetail(_)));

    // Help popup on EventDetail
    app.handle_key_event(key(KeyCode::Char('h')));
    let detail_help = render_to_string(&mut app);
    assert!(detail_help.contains("Event Detail & Checklist View"));
    app.handle_key_event(key(KeyCode::Esc));

    // Section jump Tab / BackTab, PageDown / PageUp / End / Home
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::PageDown));
    app.handle_key_event(key(KeyCode::PageUp));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));

    // Edit Date (idx 1), URL (idx 3), Location (idx 4), Comments (idx 5)
    app.handle_key_event(key(KeyCode::Down)); // Date
    app.handle_key_event(key(KeyCode::Enter));
    let modal_date = render_to_string(&mut app);
    assert!(modal_date.contains("Edit Date"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Down)); // Speakers
    app.handle_key_event(key(KeyCode::Down)); // URL
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "https://alpha.example.com");
    app.handle_key_event(key(KeyCode::Enter));

    app.handle_key_event(key(KeyCode::Down)); // Permalink
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "https://alpha.example.com/p");
    app.handle_key_event(key(KeyCode::Enter));

    app.handle_key_event(key(KeyCode::Down)); // Notes (multiline)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line 1");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Line 2");
    let ml_modal = render_to_string(&mut app);
    assert!(ml_modal.contains("Edit Notes"));
    app.handle_key_event(ctrl_key('s'));

    // Esc on EventDetail returns directly to EventsList (changes were auto-persisted)
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));

    // NewEvent -> edit Title -> Esc -> ConfirmClose popup: render, Keep editing, then Forget ('f')
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    app.handle_key_event(key(KeyCode::Char('h')));
    let new_ev_help = render_to_string(&mut app);
    assert!(new_ev_help.contains("Event Detail & Checklist View"));
    app.handle_key_event(key(KeyCode::Esc));

    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Temp Event");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    let confirm_view = render_to_string(&mut app);
    assert!(confirm_view.contains("Save before closing"));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // Keep editing
    assert!(matches!(app.screen, Screen::NewEvent(_)));

    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f'))); // Forget about it
    assert!(matches!(app.screen, Screen::EventsList));

    // NewEvent -> edit Title -> Esc -> ConfirmClose -> 's' Save before closing
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Saved On Close");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s')));
    assert!(matches!(app.screen, Screen::EventDetail(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));

    // NewEvent: cursor editing, manual filename, validation errors, Speakers nav, Notes ConfirmClose
    app.handle_key_event(ctrl_key('a'));
    // Submit empty -> invalid filename error
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // Edit Title with cursor keys (Left, Right, Home, End, Backspace, Delete)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Myy");
    app.handle_key_event(key(KeyCode::Backspace));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Right));
    app.handle_key_event(key(KeyCode::Delete));
    app.handle_key_event(key(KeyCode::Left));
    app.handle_key_event(key(KeyCode::End));
    type_str(&mut app, "Event");
    app.handle_key_event(key(KeyCode::Enter));

    // Edit Filename manually to invalid -> error, then existing "alpha-talk.yaml" -> error on save
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..15 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "Bad_Name.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    for _ in 0..15 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "alpha-talk.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // Set invalid Date -> error on save_new_event, then clear Date
    app.handle_key_event(key(KeyCode::Down)); // Date
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "bad-date");
    app.handle_key_event(key(KeyCode::Enter));
    // Change filename to unused "new-ev.yaml" so validate_organized_event runs
    app.handle_key_event(key(KeyCode::Up)); // Filename
    app.handle_key_event(key(KeyCode::Enter));
    for _ in 0..15 {
        app.handle_key_event(key(KeyCode::Backspace));
    }
    type_str(&mut app, "new-ev.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down)); // Date

    // Speakers modal: Down, Up, End, Home, Esc
    app.handle_key_event(key(KeyCode::Down)); // Speakers
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::End));
    app.handle_key_event(key(KeyCode::Home));
    app.handle_key_event(key(KeyCode::Esc));

    // Notes multiline: type, Esc -> PromptConfirmNotes -> Keep editing -> Esc -> Save ('s')
    app.handle_key_event(key(KeyCode::Down)); // Url
    app.handle_key_event(key(KeyCode::Down)); // Permalink
    app.handle_key_event(key(KeyCode::Down)); // Notes
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Draft note");
    app.handle_key_event(key(KeyCode::Esc)); // PromptConfirmNotes
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter)); // Keep editing Notes
    app.handle_key_event(key(KeyCode::Esc)); // PromptConfirmNotes again
    app.handle_key_event(key(KeyCode::Char('s'))); // Save Notes back to NewEvent

    // Edit Notes again and discard ('f')
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " discarded");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));

    // Discard NewEvent
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f')));
    assert!(matches!(app.screen, Screen::EventsList));

    // Open EventDetail -> Notes -> Esc -> PromptConfirmNotes -> Save ('s') and Discard ('f')
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Tab)); // Tasks
    app.handle_key_event(key(KeyCode::BackTab)); // Metadata
    app.handle_key_event(key(KeyCode::Down)); // Date
    app.handle_key_event(key(KeyCode::Down)); // Speakers
    app.handle_key_event(key(KeyCode::Down)); // Url
    app.handle_key_event(key(KeyCode::Down)); // Permalink
    app.handle_key_event(key(KeyCode::Down)); // Notes
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " +detail");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('s'))); // Save Notes on EventDetail
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, " +discard");
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Char('f'))); // Discard Notes on EventDetail
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_coverage_edge_branches() {
    let tmp = std::env::temp_dir().join(format!("crm_tui_events_cov_edge_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("people")).unwrap();
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::create_dir_all(tmp.join("events")).unwrap();
    fs::write(tmp.join("events.toml"), "tasks = [\"Task A\"]\n").unwrap();

    let ev1 = OrganizedEvent {
        filename: tmp.join("events/alpha.yaml").to_string_lossy().to_string(),
        title: "Alpha".to_string(),
        date: Some("2026.12.01".to_string()),
        speakers: vec![],
        url: None,
        permalink: None,
        done_tasks: vec![],
        notes: None,
    };
    let ev2 = OrganizedEvent {
        filename: tmp.join("events/beta.yaml").to_string_lossy().to_string(),
        title: "Beta".to_string(),
        date: Some("2026.12.01".to_string()),
        speakers: vec![],
        url: None,
        permalink: None,
        done_tasks: vec![],
        notes: None,
    };
    let tasks_cfg = EventTasksConfig {
        tasks: vec!["Task A".to_string()],
    };
    crm::events::save_organized_event(&ev1, &[], &tasks_cfg).unwrap();
    crm::events::save_organized_event(&ev2, &[], &tasks_cfg).unwrap();

    // sorted_event_indices tie-breaks by title when dates match
    assert_eq!(
        crm::tui_events::sorted_event_indices(&[ev2.clone(), ev1.clone()]),
        vec![1, 0]
    );

    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(tmp.to_str().unwrap(), vec![], None, today)
        .with_events(vec![ev1, ev2], tasks_cfg);

    // Switch to EventsList and test unknown key
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('e')));
    assert!(matches!(app.screen, Screen::EventsList));
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // Open EventDetail on Alpha
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::EventDetail(_)));

    // Space on metadata item -> unknown key error
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // Unknown char 'z' on EventDetail
    app.handle_key_event(key(KeyCode::Char('z')));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));

    // BackTab from metadata jumps to tasks; Tab from tasks jumps back to metadata
    app.handle_key_event(key(KeyCode::BackTab));
    app.handle_key_event(key(KeyCode::Enter)); // toggle Task A on
    app.handle_key_event(key(KeyCode::Enter)); // toggle Task A off
    app.handle_key_event(key(KeyCode::Tab));

    // Ctrl+S on existing EventDetail persists
    app.handle_key_event(ctrl_key('s'));
    assert!(app
        .status_message
        .as_deref()
        .unwrap_or("")
        .contains("Saved event"));

    // ConfirmClose modal: edit Title on NewEvent -> Esc -> j/k, Esc to continue, Esc -> Enter on option 2
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(&mut app, "Draft");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    app.handle_key_event(key(KeyCode::Esc));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Enter));
    assert!(matches!(app.screen, Screen::EventsList));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_coverage_empty_tasks_and_all_done_render() {
    let tmp = std::env::temp_dir().join(format!("crm_tui_events_cov_done_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("people")).unwrap();
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::create_dir_all(tmp.join("events")).unwrap();

    // 1. All tasks done renders Green in EventsList
    let ev_done = OrganizedEvent {
        filename: tmp.join("events/done.yaml").to_string_lossy().to_string(),
        title: "All Done".to_string(),
        date: Some("2026.12.01".to_string()),
        speakers: vec![],
        url: None,
        permalink: None,
        done_tasks: vec!["Task A".to_string()],
        notes: None,
    };
    let tasks_cfg = EventTasksConfig {
        tasks: vec!["Task A".to_string()],
    };
    let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();
    let mut app = App::with_today(tmp.to_str().unwrap(), vec![], None, today)
        .with_events(vec![ev_done.clone()], tasks_cfg);
    app.handle_key_event(ctrl_key('g'));
    app.handle_key_event(key(KeyCode::Char('e')));
    let rendered_done = render_to_string(&mut app);
    assert!(rendered_done.contains("1/1 done"));

    // 2. Empty tasks config renders default style ("0/0 done") and jump_section is a no-op
    let mut app_empty = App::with_today(tmp.to_str().unwrap(), vec![], None, today)
        .with_events(vec![ev_done], EventTasksConfig::default());
    app_empty.handle_key_event(ctrl_key('g'));
    app_empty.handle_key_event(key(KeyCode::Char('e')));
    let rendered_empty = render_to_string(&mut app_empty);
    assert!(rendered_empty.contains("0/0 done"));
    app_empty.handle_key_event(key(KeyCode::Enter));
    app_empty.handle_key_event(key(KeyCode::Tab));
    app_empty.handle_key_event(key(KeyCode::BackTab));

    let _ = fs::remove_dir_all(&tmp);
}
