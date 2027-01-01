use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use crm::events::{
    read_event_tasks_config, read_organized_events, save_organized_event, slugify_event_filename,
    validate_event_filename, validate_organized_event, EventTask, EventTasksConfig, OrganizedEvent,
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
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"Agree upon the date\", \"Get talk title\"]\n\n[[tasks]]\ntitle = \"Post\"\nsteps = [\"Upload video\"]\n",
    )
    .expect("write events.toml");
    let cfg = read_event_tasks_config(tmp.to_str().unwrap()).expect("read events.toml");
    assert_eq!(cfg.tasks.len(), 2);
    assert_eq!(cfg.total_steps(), 3);

    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"Dup\", \"Dup\"]\n",
    )
    .expect("write dup");
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"A\"]\n\n[[tasks]]\ntitle = \"Prep\"\nsteps = [\"B\"]\n",
    )
    .expect("write dup title");
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"   \"\nsteps = [\"A\"]\n",
    )
    .expect("write empty title");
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
        tasks: vec![EventTask {
            title: "Prep".to_string(),
            steps: vec![
                "Agree upon the date".to_string(),
                "Create registration page".to_string(),
            ],
        }],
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

fn assert_list_tab_cycling(app: &mut App) {
    let forward = [
        ("MeetupsList", Screen::MeetupsList),
        ("CompaniesList", Screen::CompaniesList),
        ("EventsList", Screen::EventsList),
        ("PeopleList", Screen::PeopleList),
        ("GoogleContactsList", Screen::GoogleContactsList),
        ("TodoList", Screen::TodoList),
    ];
    assert!(matches!(app.screen, Screen::TodoList));
    for (name, expected) in &forward {
        app.handle_key_event(key(KeyCode::Tab));
        assert_eq!(
            std::mem::discriminant(&app.screen),
            std::mem::discriminant(expected),
            "expected {name}"
        );
    }

    let backward = [
        ("GoogleContactsList", Screen::GoogleContactsList),
        ("PeopleList", Screen::PeopleList),
        ("EventsList", Screen::EventsList),
        ("CompaniesList", Screen::CompaniesList),
        ("MeetupsList", Screen::MeetupsList),
        ("TodoList", Screen::TodoList),
    ];
    for (name, expected) in &backward {
        app.handle_key_event(key(KeyCode::BackTab));
        assert_eq!(
            std::mem::discriminant(&app.screen),
            std::mem::discriminant(expected),
            "expected {name}"
        );
    }
}

fn create_event_with_speaker_and_first_task(app: &mut App) {
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Tab));
    }
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewEvent(_)));

    // Edit Title (focus 0)
    app.handle_key_event(key(KeyCode::Enter));
    type_str(app, "Systems Talk");
    app.handle_key_event(key(KeyCode::Enter));

    // Move to Speakers (index 3: Title, Filename, Date, Speakers) and toggle Alice Smith
    for _ in 0..3 {
        app.handle_key_event(key(KeyCode::Down));
    }
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(key(KeyCode::Enter));

    // Jump to Tasks section via Tab, toggle first task, and save
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Char(' ')));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_none());
    assert!(matches!(app.screen, Screen::EventDetail(_)));
}

fn assert_checklist_toggle_and_persistence(app: &mut App, tmp: &std::path::Path) {
    let detail_view = render_to_string(app);
    assert!(detail_view.contains("Done: 1/3"));
    assert!(detail_view.contains("[x] Agree upon the date"));
    assert!(detail_view.contains("[ ] Get the title of the talk"));

    // Toggle second task step in EventDetail and verify immediate persistence
    app.handle_key_event(key(KeyCode::Tab));
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Char(' ')));
    assert!(app.error_message.is_none());
    // Navigate across TaskHeader(1) to After's step and back up
    app.handle_key_event(key(KeyCode::Down));
    app.handle_key_event(key(KeyCode::Up));
    app.handle_key_event(key(KeyCode::End));

    let loaded = read_organized_events(tmp.to_str().unwrap()).expect("reload events");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].title, "Systems Talk");
    assert_eq!(loaded[0].speakers, vec!["alice-smith.yaml"]);
    let events_view = render_to_string(app);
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
    let list_view = render_to_string(app);
    assert!(list_view.contains("Systems Talk"));
    assert!(list_view.contains("2/3 done"));
}

#[test]
fn test_tui_events_tab_create_and_checklist_toggle() {
    let tmp = make_temp_dir("tui");
    let people = vec![sample_person("Alice Smith"), sample_person("Bob Jones")];
    let cfg = EventTasksConfig {
        tasks: vec![
            EventTask {
                title: "Before".to_string(),
                steps: vec![
                    "Agree upon the date".to_string(),
                    "Get the title of the talk".to_string(),
                ],
            },
            EventTask {
                title: "After".to_string(),
                steps: vec!["Upload video recording".to_string()],
            },
        ],
    };
    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    let mut app = App::with_today(&tmp, people, None, today).with_events(vec![], cfg);

    assert_list_tab_cycling(&mut app);
    create_event_with_speaker_and_first_task(&mut app);
    assert_checklist_toggle_and_persistence(&mut app, &tmp);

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

    // Empty and duplicate step names in events.toml
    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"\"]\n",
    )
    .unwrap();
    assert!(read_event_tasks_config(tmp.to_str().unwrap()).is_err());

    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"Venue\"]\n\n[[tasks]]\ntitle = \"Other\"\nsteps = [\"Venue\"]\n",
    )
    .unwrap();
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

    // speaker_display_name matches full person.filename when speaker is a full path
    let alice = crm::Person {
        filename: "/tmp/cm/people/alice.yaml".to_string(),
        name: "Alice Smith".to_string(),
        title: None,
        city: None,
        state: None,
        country: Some("USA".to_string()),
        company: None,
        home: None,
        linkedin: None,
        facebook: None,
        github: None,
        gitlab: None,
        crates: None,
        birthday: None,
        technologies: vec![],
        relationships: None,
        status: "Active".to_string(),
        languages: vec![],
        todo: vec![],
        events: vec![],
        comment: None,
    };
    assert_eq!(
        crm::events::speaker_display_name("/tmp/cm/people/alice.yaml", &[alice]),
        "Alice Smith"
    );

    // save_organized_event preserves non-null nullable fields across roundtrip
    let populated_path = ev_dir.join("2026-06-02-populated.yaml");
    let populated = OrganizedEvent {
        filename: populated_path.to_string_lossy().to_string(),
        title: "Populated Event".to_string(),
        date: Some("2026.06.02".to_string()),
        speakers: vec![],
        url: Some("https://example.com".to_string()),
        permalink: Some("/populated".to_string()),
        notes: Some("Some notes".to_string()),
        done_tasks: vec![],
    };
    crm::events::save_organized_event(&populated, &[], &EventTasksConfig { tasks: vec![] })
        .expect("save populated event");
    let reloaded = read_organized_events(tmp.to_str().unwrap()).expect("reload populated event");
    assert_eq!(reloaded.len(), 1);
    assert_eq!(reloaded[0].date.as_deref(), Some("2026.06.02"));
    assert_eq!(reloaded[0].url.as_deref(), Some("https://example.com"));
    assert_eq!(reloaded[0].permalink.as_deref(), Some("/populated"));
    assert_eq!(reloaded[0].notes.as_deref(), Some("Some notes"));
    fs::remove_file(&populated_path).unwrap();

    // validate_organized_event error paths: empty title, bad date, unknown speaker, unknown task
    let cfg = EventTasksConfig {
        tasks: vec![EventTask {
            title: "Prep".to_string(),
            steps: vec!["Venue".to_string()],
        }],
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

fn send_keys(app: &mut App, codes: &[KeyCode]) {
    for &code in codes {
        app.handle_key_event(key(code));
    }
}

fn setup_events_modals_test_app(tmp: &std::path::Path) -> App {
    let people = vec![sample_person("Alice Smith"), sample_person("Bob Jones")];
    let cfg = EventTasksConfig {
        tasks: vec![EventTask {
            title: "Prep".to_string(),
            steps: vec!["Venue".to_string(), "Speakers".to_string()],
        }],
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
    let mut app = App::with_today(tmp, people, None, today).with_events(vec![ev1, ev2], cfg);
    send_keys(&mut app, &[KeyCode::BackTab; 3]);
    assert!(matches!(app.screen, Screen::EventsList));
    app
}

fn assert_events_list_and_detail_editing(app: &mut App) {
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(render_to_string(app).contains("Events Listing"));
    app.handle_key_event(key(KeyCode::Esc));

    send_keys(
        app,
        &[
            KeyCode::Down,
            KeyCode::Up,
            KeyCode::End,
            KeyCode::Home,
            KeyCode::PageDown,
            KeyCode::PageUp,
            KeyCode::Enter,
        ],
    );
    assert!(matches!(app.screen, Screen::EventDetail(_)));

    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(render_to_string(app).contains("Event Detail & Checklist View"));
    send_keys(
        app,
        &[
            KeyCode::Esc,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::PageDown,
            KeyCode::PageUp,
            KeyCode::End,
            KeyCode::Home,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    );
    assert!(render_to_string(app).contains("Edit Date"));
    send_keys(
        app,
        &[KeyCode::Esc, KeyCode::Down, KeyCode::Down, KeyCode::Enter],
    );
    type_str(app, "https://alpha.example.com");
    send_keys(app, &[KeyCode::Enter, KeyCode::Down, KeyCode::Enter]);
    type_str(app, "https://alpha.example.com/p");
    send_keys(app, &[KeyCode::Enter, KeyCode::Down, KeyCode::Enter]);
    type_str(app, "Line 1");
    app.handle_key_event(key(KeyCode::Enter));
    type_str(app, "Line 2");
    assert!(render_to_string(app).contains("Edit Notes"));
    app.handle_key_event(ctrl_key('s'));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));
}

fn assert_new_event_confirm_close_flows(app: &mut App) {
    app.handle_key_event(ctrl_key('a'));
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    app.handle_key_event(key(KeyCode::Char('h')));
    assert!(render_to_string(app).contains("Event Detail & Checklist View"));
    send_keys(app, &[KeyCode::Esc, KeyCode::Enter]);
    type_str(app, "Temp Event");
    send_keys(app, &[KeyCode::Enter, KeyCode::Esc]);
    assert!(render_to_string(app).contains("Save before closing"));
    send_keys(app, &[KeyCode::Down, KeyCode::Enter]);
    assert!(matches!(app.screen, Screen::NewEvent(_)));
    send_keys(app, &[KeyCode::Esc, KeyCode::Char('f')]);
    assert!(matches!(app.screen, Screen::EventsList));

    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(key(KeyCode::Enter));
    type_str(app, "Saved On Close");
    send_keys(app, &[KeyCode::Enter, KeyCode::Esc, KeyCode::Char('s')]);
    assert!(matches!(app.screen, Screen::EventDetail(_)));
    app.handle_key_event(key(KeyCode::Esc));
    assert!(matches!(app.screen, Screen::EventsList));
}

fn assert_new_event_validation_speakers_and_notes(app: &mut App) {
    app.handle_key_event(ctrl_key('a'));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    send_keys(app, &[KeyCode::Esc, KeyCode::Enter]);

    type_str(app, "Myy");
    send_keys(
        app,
        &[
            KeyCode::Backspace,
            KeyCode::Home,
            KeyCode::Right,
            KeyCode::Delete,
            KeyCode::Left,
            KeyCode::End,
        ],
    );
    type_str(app, "Event");
    send_keys(app, &[KeyCode::Enter, KeyCode::Down, KeyCode::Enter]);

    send_keys(app, &[KeyCode::Backspace; 15]);
    type_str(app, "Bad_Name.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    assert!(app.error_message.is_some());
    app.handle_key_event(key(KeyCode::Esc));
    send_keys(app, &[KeyCode::Backspace; 15]);
    type_str(app, "alpha-talk.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    send_keys(app, &[KeyCode::Esc, KeyCode::Down, KeyCode::Enter]);

    type_str(app, "bad-date");
    send_keys(app, &[KeyCode::Enter, KeyCode::Up, KeyCode::Enter]);
    send_keys(app, &[KeyCode::Backspace; 15]);
    type_str(app, "new-ev.yaml");
    app.handle_key_event(key(KeyCode::Enter));
    app.handle_key_event(ctrl_key('s'));
    assert!(app.error_message.is_some());
    send_keys(
        app,
        &[
            KeyCode::Esc,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
            KeyCode::Down,
            KeyCode::Up,
            KeyCode::End,
            KeyCode::Home,
            KeyCode::Esc,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    );

    type_str(app, "Draft note");
    send_keys(
        app,
        &[
            KeyCode::Esc,
            KeyCode::Down,
            KeyCode::Enter,
            KeyCode::Esc,
            KeyCode::Char('s'),
            KeyCode::Enter,
        ],
    );
    type_str(app, " discarded");
    send_keys(
        app,
        &[
            KeyCode::Esc,
            KeyCode::Char('f'),
            KeyCode::Esc,
            KeyCode::Char('f'),
        ],
    );
    assert!(matches!(app.screen, Screen::EventsList));
}

fn assert_event_detail_notes_confirm_close(app: &mut App) {
    send_keys(
        app,
        &[
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    );
    type_str(app, " +detail");
    send_keys(app, &[KeyCode::Esc, KeyCode::Char('s'), KeyCode::Enter]);
    type_str(app, " +discard");
    send_keys(app, &[KeyCode::Esc, KeyCode::Char('f'), KeyCode::Esc]);
    assert!(matches!(app.screen, Screen::EventsList));
}

#[test]
fn test_tui_events_coverage_modals_edit_and_help() {
    let tmp = make_temp_dir("tui-cov");
    let mut app = setup_events_modals_test_app(&tmp);

    assert_events_list_and_detail_editing(&mut app);
    assert_new_event_confirm_close_flows(&mut app);
    assert_new_event_validation_speakers_and_notes(&mut app);
    assert_event_detail_notes_confirm_close(&mut app);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn test_tui_events_coverage_edge_branches() {
    let tmp = std::env::temp_dir().join(format!("crm_tui_events_cov_edge_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("people")).unwrap();
    fs::create_dir_all(tmp.join("companies")).unwrap();
    fs::create_dir_all(tmp.join("events")).unwrap();
    fs::write(
        tmp.join("events.toml"),
        "[[tasks]]\ntitle = \"Prep\"\nsteps = [\"Task A\"]\n",
    )
    .unwrap();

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
        tasks: vec![EventTask {
            title: "Prep".to_string(),
            steps: vec!["Task A".to_string()],
        }],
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
        tasks: vec![EventTask {
            title: "Prep".to_string(),
            steps: vec!["Task A".to_string()],
        }],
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

    // 3. Task with empty steps at end: End falls back to last non-header item
    app_empty.event_tasks_config = EventTasksConfig {
        tasks: vec![EventTask {
            title: "Empty Steps Task".to_string(),
            steps: vec![],
        }],
    };
    app_empty.handle_key_event(key(KeyCode::End));
    let _ = render_to_string(&mut app_empty);

    let _ = fs::remove_dir_all(&tmp);
}
