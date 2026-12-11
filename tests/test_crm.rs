use crm::{
    read_companies, read_people, validate_person_birthday, validate_person_channels,
    validate_person_languages, validate_person_locations, validate_person_relationships,
    validate_person_statuses, validate_person_technologies, LocationsConfig, PeopleConfig, Person,
};

const TEST_LOCATIONS_TOML: &str = r#"
[locations]
countries = ["Canada", "Israel", "The Netherlands", "USA"]
states = ["California", "New York"]
cities = ["New York", "San Francisco", "Tel Aviv"]

[people]
languages = ["English", "Hebrew", "Hungarian", "Spanish"]
technologies = ["AI", "Cpp", "Git", "Golang", "Postgres", "Python", "Rust", "TypeScript"]
relationships = ["Client", "Family", "Friend", "Hosting", "Organizer", "Speaker", "Sponsor", "Student"]
channels = ["Conference", "Course", "Email", "Facebook", "LinkedIn", "Meeting", "Meetup", "Other", "Phone", "Teams", "Telegram", "Twitter", "Zoom", "WhatsApp"]
statuses = ["Active", "Bad", "Dormant", "Scheduled", "Waiting"]
"#;

fn assert_alice_smith(alice: &Person) {
    assert!(alice
        .filename
        .ends_with("tests/data/valid/people/alice-smith.yaml"));
    assert_eq!(alice.name, "Alice Smith");
    assert_eq!(alice.title.as_deref(), Some("Senior Backend Engineer"));
    assert_eq!(alice.city.as_deref(), Some("New York"));
    assert_eq!(alice.state.as_deref(), Some("New York"));
    assert_eq!(alice.country.as_deref(), Some("USA"));
    assert_eq!(alice.company.as_deref(), Some("Acme Corp"));
    assert_eq!(
        alice.home.as_deref(),
        Some("https://alicesmith.example.com")
    );
    assert_eq!(
        alice.linkedin.as_deref(),
        Some("https://www.linkedin.com/in/alicesmith")
    );
    assert_eq!(alice.github.as_deref(), Some("alicesmith"));
    assert_eq!(alice.gitlab.as_deref(), Some("alice_gl"));
    assert_eq!(alice.crates.as_deref(), Some("alice_crates"));
    assert_eq!(
        alice.technologies,
        vec!["Rust", "Python", "Postgres", "Git"]
    );
    let alice_rels = alice
        .relationships
        .as_ref()
        .expect("Alice has relationships");
    assert_eq!(
        alice_rels,
        &vec!["Client".to_string(), "Speaker".to_string()]
    );
    assert_eq!(alice.status, "Active");
    assert_eq!(alice.languages, vec!["English", "Spanish"]);
    assert_eq!(alice.todo.len(), 2);
    assert_eq!(
        (&alice.todo[0].date, &alice.todo[0].how, &alice.todo[0].text),
        (
            &"2026.11.10".to_string(),
            &"Email".to_string(),
            &"Send invoice".to_string()
        )
    );
    assert_eq!(
        (&alice.todo[1].date, &alice.todo[1].how, &alice.todo[1].text),
        (
            &"2026.11.20".to_string(),
            &"Email".to_string(),
            &"Follow up on Rust workshop proposal".to_string()
        )
    );
    assert_eq!(alice.events.len(), 2);
    assert_eq!(
        (
            &alice.events[0].date,
            &alice.events[0].how,
            &alice.events[0].text
        ),
        (
            &"2026.09.01".to_string(),
            &"Conference".to_string(),
            &"Met at RustConf".to_string()
        )
    );
    assert_eq!(
        (
            &alice.events[1].date,
            &alice.events[1].how,
            &alice.events[1].text
        ),
        (
            &"2026.10.15".to_string(),
            &"Zoom".to_string(),
            &"Discussed Q4 training requirements".to_string()
        )
    );
    assert_eq!(
        alice.comment.as_deref(),
        Some("Very interested in async Rust training.")
    );
}

fn assert_bob_jones(bob: &Person) {
    assert!(bob
        .filename
        .ends_with("tests/data/valid/people/bob-jones.yaml"));
    assert_eq!(bob.name, "Bob Jones");
    assert!(bob.title.is_none());
    assert!(bob.city.is_none());
    assert!(bob.state.is_none());
    assert_eq!(bob.country.as_deref(), Some("The Netherlands"));
    assert!(bob.company.is_none());
    assert!(bob.home.is_none());
    assert_eq!(
        bob.linkedin.as_deref(),
        Some("https://www.linkedin.com/in/bobjones")
    );
    assert!(bob.github.is_none());
    assert!(bob.gitlab.is_none());
    assert!(bob.crates.is_none());
    assert_eq!(bob.technologies, vec!["Golang"]);
    assert!(bob.relationships.is_none());
    assert_eq!(bob.status, "Dormant");
    assert!(bob.languages.is_empty());
    assert!(bob.todo.is_empty());
    assert!(bob.events.is_empty());
    assert!(bob.comment.is_none());
}

fn assert_charlie_brown(charlie: &Person) {
    assert!(charlie
        .filename
        .ends_with("tests/data/valid/people/charlie-brown.yaml"));
    assert_eq!(charlie.name, "Charlie Brown");
    assert_eq!(charlie.city.as_deref(), Some("Tel Aviv"));
    assert_eq!(charlie.country.as_deref(), Some("Israel"));
    assert_eq!(charlie.status, "Scheduled");
    assert_eq!(charlie.languages.len(), 3);
    assert_eq!(charlie.todo.len(), 1);
    assert_eq!(charlie.todo[0].how, "LinkedIn");
    assert_eq!(charlie.events.len(), 1);
    assert_eq!(charlie.events[0].how, "Meetup");
}

#[test]
fn test_read_valid_people() {
    let mut people = read_people("tests/data/valid").expect("Should read valid people");
    people.sort_by(|a, b| a.name.cmp(&b.name));

    // skeleton.yaml and alice-smith.yaml.swp must be ignored
    assert_eq!(people.len(), 3);

    assert_alice_smith(&people[0]);
    assert_bob_jones(&people[1]);
    assert_charlie_brown(&people[2]);
}

#[test]
fn test_read_valid_companies() {
    let mut companies = read_companies("tests/data/valid");
    companies.sort_by(|a, b| a.name.cmp(&b.name));

    // skeleton.yaml and acme-corp.yaml.swp must be ignored
    assert_eq!(companies.len(), 2);

    let acme = &companies[0];
    assert!(acme
        .filename
        .ends_with("tests/data/valid/companies/acme-corp.yaml"));
    assert_eq!(acme.name, "Acme Corp");
    assert_eq!(acme.url, "https://acme.example.com");
    assert_eq!(acme.address.as_deref(), Some("123 Main St, New York, NY"));
    assert_eq!(acme.comments.as_deref(), Some("Main enterprise client"));
    assert_eq!(acme.meetups.len(), 2);
    assert_eq!(acme.meetups[0].date, "2026.10.20");
    assert_eq!(acme.meetups[0].group, "NYC Rustaceans");
    assert_eq!(
        acme.meetups[0].comments.as_deref(),
        Some("Hosted at Acme HQ")
    );
    assert_eq!(acme.meetups[1].date, "2026.09.15");
    assert_eq!(acme.meetups[1].group, "Python NYC");
    assert!(acme.meetups[1].comments.is_none());

    let beta = &companies[1];
    assert!(beta
        .filename
        .ends_with("tests/data/valid/companies/beta-systems.yaml"));
    assert_eq!(beta.name, "Beta Systems");
    assert_eq!(beta.url, "https://betasystems.example.com");
    assert!(beta.address.is_none());
    assert!(beta.comments.is_none());
    assert!(beta.meetups.is_empty());
}

#[test]
fn test_error_person_missing_country() {
    let err = read_people("tests/data/errors/missing-country")
        .expect_err("Should fail when country is missing");
    assert!(
        err.to_string().contains("Missing country for file name"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_person_unknown_field() {
    let err = read_people("tests/data/errors/person-unknown-field")
        .expect_err("Should fail on unknown field in Person");
    assert!(
        err.to_string().contains("unknown field `email`"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_event_unknown_field() {
    let err = read_people("tests/data/errors/event-unknown-field")
        .expect_err("Should fail on unknown field in Event");
    assert!(
        err.to_string().contains("unknown field `location`"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_todo_unknown_field() {
    let err = read_people("tests/data/errors/todo-unknown-field")
        .expect_err("Should fail on unknown field in Todo");
    assert!(
        err.to_string().contains("unknown field `priority`"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_person_missing_required_field() {
    let err = read_people("tests/data/errors/person-missing-field")
        .expect_err("Should fail when required field is missing");
    assert!(
        err.to_string().contains("missing field `status`"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_person_invalid_enum_variant() {
    let people = read_people("tests/data/errors/person-invalid-enum")
        .expect("YAML parses as strings; config validation catches unknown technology");
    let people_config = PeopleConfig {
        languages: vec![],
        technologies: vec!["Rust".to_string(), "Python".to_string()],
        relationships: vec![],
        channels: vec![],
        statuses: vec![],
    };
    let err = validate_person_technologies(&people[0], &people_config)
        .expect_err("Should fail on technology not listed in [people].technologies");
    assert!(
        err.to_string().contains("Invalid technology 'Haskell'"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_person_invalid_extension() {
    let err = read_people("tests/data/errors/person-invalid-extension")
        .expect_err("Should fail on non-.yaml file extension");
    assert!(
        err.to_string().contains("Invalid file extension"),
        "Unexpected error: {err}"
    );
}

#[test]
fn test_error_person_invalid_filename() {
    let err = read_people("tests/data/errors/person-invalid-filename")
        .expect_err("Should fail on filename not matching ^[a-z-]+\\.yaml$");
    assert!(
        err.to_string().contains("Invalid file name"),
        "Unexpected error: {err}"
    );
}

#[test]
#[should_panic(expected = "unknown field `founded`")]
fn test_error_company_unknown_field() {
    read_companies("tests/data/errors/company-unknown-field");
}

#[test]
#[should_panic(expected = "missing field `url`")]
fn test_error_company_missing_field() {
    read_companies("tests/data/errors/company-missing-field");
}

#[test]
#[should_panic(expected = "Invalid file extension")]
fn test_error_company_invalid_extension() {
    read_companies("tests/data/errors/company-invalid-extension");
}

#[test]
#[should_panic(expected = "Invalid file name")]
fn test_error_company_invalid_filename() {
    read_companies("tests/data/errors/company-invalid-filename");
}

#[test]
fn test_cli_validate_flag_valid_and_invalid() {
    use std::fs;
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_crm");
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

    // 1. Valid data with --validate (even combined with --meetups) exits 0 and prints nothing
    let valid_cm = manifest_dir.join("tests/data/valid");

    let output = Command::new(bin)
        .arg(&valid_cm)
        .args(["--validate", "--meetups"])
        .output()
        .expect("run crm --validate");
    assert!(
        output.status.success(),
        "Expected success, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.is_empty(),
        "Expected no stdout with --validate, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );

    // 1b. Running crm with no path argument exits non-zero
    let no_args_output = Command::new(bin).output().expect("run crm with no args");
    assert!(
        !no_args_output.status.success(),
        "Expected non-zero exit when path argument is omitted"
    );

    // 2. Invalid data (missing country) with --validate exits non-zero
    let bad_cm = std::env::temp_dir().join(format!("crm-validate-err-{}", std::process::id()));
    let _ = fs::remove_dir_all(&bad_cm);
    fs::create_dir_all(bad_cm.join("companies")).expect("create companies dir");
    fs::create_dir_all(bad_cm.join("people")).expect("create people dir");
    fs::copy(
        manifest_dir.join("tests/data/errors/missing-country/people/no-country.yaml"),
        bad_cm.join("people/no-country.yaml"),
    )
    .expect("copy invalid person");

    let bad_output = Command::new(bin)
        .arg(&bad_cm)
        .arg("--validate")
        .output()
        .expect("run crm --validate on invalid data");
    assert!(
        !bad_output.status.success(),
        "Expected non-zero exit on invalid data"
    );
    let _ = fs::remove_dir_all(&bad_cm);

    // 3. --tui flag no longer exists (TUI is the default when no flags are provided)
    let tui_flag_output = Command::new(bin)
        .arg(&valid_cm)
        .arg("--tui")
        .output()
        .expect("run crm --tui");
    assert!(
        !tui_flag_output.status.success(),
        "Expected --tui to be rejected as an unknown argument"
    );

    // 4. Unsorted events fail --validate
    let unsorted_ev_cm =
        std::env::temp_dir().join(format!("crm-validate-unsorted-ev-{}", std::process::id()));
    let _ = fs::remove_dir_all(&unsorted_ev_cm);
    fs::create_dir_all(unsorted_ev_cm.join("companies")).expect("create companies dir");
    fs::create_dir_all(unsorted_ev_cm.join("people")).expect("create people dir");
    fs::copy(
        manifest_dir.join("tests/data/errors/unsorted-events/people/unsorted-events.yaml"),
        unsorted_ev_cm.join("people/unsorted-events.yaml"),
    )
    .expect("copy unsorted events person");
    fs::write(unsorted_ev_cm.join("config.toml"), TEST_LOCATIONS_TOML).expect("write config.toml");
    let unsorted_ev_out = Command::new(bin)
        .arg(&unsorted_ev_cm)
        .arg("--validate")
        .output()
        .expect("run crm --validate on unsorted events");
    assert!(
        !unsorted_ev_out.status.success(),
        "Expected non-zero exit on unsorted events"
    );
    assert!(
        String::from_utf8_lossy(&unsorted_ev_out.stderr).contains("Events are not sorted"),
        "Unexpected stderr: {}",
        String::from_utf8_lossy(&unsorted_ev_out.stderr)
    );
    let _ = fs::remove_dir_all(&unsorted_ev_cm);

    // 5. Unsorted todo items fail --validate
    let unsorted_todo_cm =
        std::env::temp_dir().join(format!("crm-validate-unsorted-todo-{}", std::process::id()));
    let _ = fs::remove_dir_all(&unsorted_todo_cm);
    fs::create_dir_all(unsorted_todo_cm.join("companies")).expect("create companies dir");
    fs::create_dir_all(unsorted_todo_cm.join("people")).expect("create people dir");
    fs::copy(
        manifest_dir.join("tests/data/errors/unsorted-todo/people/unsorted-todo.yaml"),
        unsorted_todo_cm.join("people/unsorted-todo.yaml"),
    )
    .expect("copy unsorted todo person");
    fs::write(unsorted_todo_cm.join("config.toml"), TEST_LOCATIONS_TOML)
        .expect("write config.toml");
    let unsorted_todo_out = Command::new(bin)
        .arg(&unsorted_todo_cm)
        .arg("--validate")
        .output()
        .expect("run crm --validate on unsorted todo");
    assert!(
        !unsorted_todo_out.status.success(),
        "Expected non-zero exit on unsorted todo"
    );
    assert!(
        String::from_utf8_lossy(&unsorted_todo_out.stderr).contains("Todo items are not sorted"),
        "Unexpected stderr: {}",
        String::from_utf8_lossy(&unsorted_todo_out.stderr)
    );
    let _ = fs::remove_dir_all(&unsorted_todo_cm);
}

#[test]
fn test_cli_warn_flag_missing_how() {
    use std::fs;
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_crm");
    let cm_dir = std::env::temp_dir().join(format!("crm-warn-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cm_dir);
    fs::create_dir_all(cm_dir.join("companies")).expect("create companies dir");
    fs::create_dir_all(cm_dir.join("people")).expect("create people dir");

    let person_yaml = r#"name: Warn Person
country: USA
linkedin: https://www.linkedin.com/in/warnperson
technologies:
  - Rust
status: Active
events:
  - date: "2026.10.01"
    how: Other
    text: Event with channel
  - date: "2026.10.10"
    text: Event missing channel
todo:
  - date: "2026.11.10"
    text: Todo missing channel
  - date: "2026.11.20"
    how: Zoom
    text: Todo with channel
"#;
    fs::write(cm_dir.join("people/warn-person.yaml"), person_yaml).expect("write person");
    fs::write(cm_dir.join("config.toml"), TEST_LOCATIONS_TOML).expect("write config.toml");

    // Missing `how` is now rejected on load
    assert!(read_people(cm_dir.to_str().unwrap()).is_err());

    let valid_yaml = r#"name: Warn Person
country: USA
linkedin: https://www.linkedin.com/in/warnperson
technologies:
  - Rust
status: Active
events:
  - date: "2026.10.01"
    how: Other
    text: Event with channel
todo:
  - date: "2026.11.20"
    how: Zoom
    text: Todo with channel
"#;
    fs::write(cm_dir.join("people/warn-person.yaml"), valid_yaml).expect("write valid person");
    let people = read_people(cm_dir.to_str().unwrap()).expect("read people");
    assert_eq!(people[0].events[0].how, "Other");

    let output = Command::new(bin)
        .arg(&cm_dir)
        .arg("--warn")
        .output()
        .expect("run crm --warn");
    assert!(
        output.status.success(),
        "Expected success, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).is_empty());

    // Free-text company produces a warning, while a matching company filename does not
    let company_yaml = "name: Acme Corp\nurl: https://acme.example.com\nmeetups: []\n";
    fs::write(cm_dir.join("companies/acme-corp.yaml"), company_yaml).expect("write company");
    let free_text_person = r#"name: Free Text Person
company: Acme Corp
country: USA
linkedin: https://www.linkedin.com/in/freetext
technologies: []
status: Active
events: []
todo: []
"#;
    let linked_person = r#"name: Linked Person
company: acme-corp.yaml
country: USA
linkedin: https://www.linkedin.com/in/linked
technologies: []
status: Active
events: []
todo: []
"#;
    fs::write(cm_dir.join("people/free-text.yaml"), free_text_person).expect("write free-text");
    fs::write(cm_dir.join("people/linked-person.yaml"), linked_person).expect("write linked");

    let warn_out = Command::new(bin)
        .arg(&cm_dir)
        .arg("--warn")
        .output()
        .expect("run crm --warn with free-text company");
    assert!(warn_out.status.success());
    let stderr = String::from_utf8_lossy(&warn_out.stderr);
    assert!(
        stderr.contains("WARNING: free-text company 'Acme Corp' for 'Free Text Person'"),
        "Expected free-text company warning, got: {stderr}"
    );
    assert!(
        !stderr.contains("Linked Person"),
        "Did not expect warning for Linked Person, got: {stderr}"
    );

    let _ = fs::remove_dir_all(&cm_dir);
}

#[test]
fn test_validate_person_locations_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let locations = LocationsConfig {
        countries: vec![
            "Israel".to_string(),
            "The Netherlands".to_string(),
            "USA".to_string(),
        ],
        states: vec!["New York".to_string()],
        cities: vec!["New York".to_string(), "Tel Aviv".to_string()],
    };

    for person in &people {
        validate_person_locations(person, &locations).expect("valid locations");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();

    // Unknown country fails
    let mut bad_country = alice.clone();
    bad_country.country = Some("Atlantis".to_string());
    let err = validate_person_locations(&bad_country, &locations).unwrap_err();
    assert!(err.to_string().contains("Invalid country 'Atlantis'"));

    // Unknown state fails
    let mut bad_state = alice.clone();
    bad_state.state = Some("UnknownState".to_string());
    let err = validate_person_locations(&bad_state, &locations).unwrap_err();
    assert!(err.to_string().contains("Invalid state 'UnknownState'"));

    // Unknown city fails
    let mut bad_city = alice.clone();
    bad_city.city = Some("UnknownCity".to_string());
    let err = validate_person_locations(&bad_city, &locations).unwrap_err();
    assert!(err.to_string().contains("Invalid city 'UnknownCity'"));
}

#[test]
fn test_validate_person_languages_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let people_config = PeopleConfig {
        languages: vec![
            "English".to_string(),
            "Hebrew".to_string(),
            "Hungarian".to_string(),
            "Spanish".to_string(),
        ],
        technologies: vec![],
        relationships: vec![],
        channels: vec![],
        statuses: vec![],
    };

    for person in &people {
        validate_person_languages(person, &people_config).expect("valid languages");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let mut bad_lang = alice.clone();
    bad_lang.languages.push("Klingon".to_string());
    let err = validate_person_languages(&bad_lang, &people_config).unwrap_err();
    assert!(err.to_string().contains("Invalid language 'Klingon'"));
}

#[test]
fn test_validate_person_technologies_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let people_config = PeopleConfig {
        languages: vec![],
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
        relationships: vec![],
        channels: vec![],
        statuses: vec![],
    };

    for person in &people {
        validate_person_technologies(person, &people_config).expect("valid technologies");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let mut bad_tech = alice.clone();
    bad_tech.technologies.push("COBOL".to_string());
    let err = validate_person_technologies(&bad_tech, &people_config).unwrap_err();
    assert!(err.to_string().contains("Invalid technology 'COBOL'"));
}

#[test]
fn test_validate_person_relationships_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let people_config = PeopleConfig {
        languages: vec![],
        technologies: vec![],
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
        channels: vec![],
        statuses: vec![],
    };

    for person in &people {
        validate_person_relationships(person, &people_config).expect("valid relationships");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let mut bad_rel = alice.clone();
    bad_rel.relationships = Some(vec!["Mentor".to_string()]);
    let err = validate_person_relationships(&bad_rel, &people_config).unwrap_err();
    assert!(err.to_string().contains("Invalid relationship 'Mentor'"));
}

#[test]
fn test_validate_person_channels_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let people_config = PeopleConfig {
        languages: vec![],
        technologies: vec![],
        relationships: vec![],
        channels: vec![
            "Conference".to_string(),
            "Email".to_string(),
            "LinkedIn".to_string(),
            "Meetup".to_string(),
            "Zoom".to_string(),
        ],
        statuses: vec![],
    };

    for person in &people {
        validate_person_channels(person, &people_config).expect("valid channels");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let mut bad_chan = alice.clone();
    bad_chan.todo[0].how = "CarrierPigeon".to_string();
    let err = validate_person_channels(&bad_chan, &people_config).unwrap_err();
    assert!(err.to_string().contains("Invalid channel 'CarrierPigeon'"));
}

#[test]
fn test_validate_person_statuses_against_config() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let people_config = PeopleConfig {
        languages: vec![],
        technologies: vec![],
        relationships: vec![],
        channels: vec![],
        statuses: vec![
            "Active".to_string(),
            "Bad".to_string(),
            "Dormant".to_string(),
            "Scheduled".to_string(),
            "Waiting".to_string(),
        ],
    };

    for person in &people {
        validate_person_statuses(person, &people_config).expect("valid statuses");
    }

    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let mut bad_status = alice.clone();
    bad_status.status = "Retired".to_string();
    let err = validate_person_statuses(&bad_status, &people_config).unwrap_err();
    assert!(err.to_string().contains("Invalid status 'Retired'"));
}

#[test]
fn test_skeleton_config_file_parses_and_validates_fixtures() {
    let content = std::fs::read_to_string("config.toml.example").expect("read config.toml.example");
    let config: crm::Config = toml::from_str(&content).expect("parse config.toml.example");
    assert_eq!(config.tui.page_size, 20);
    assert!(!config.locations.countries.is_empty());
    assert!(!config.locations.states.is_empty());
    assert!(!config.locations.cities.is_empty());
    assert!(!config.people.languages.is_empty());
    assert!(!config.people.technologies.is_empty());

    let people = read_people("tests/data/valid").expect("read valid people");
    for person in &people {
        validate_person_locations(person, &config.locations)
            .expect("valid fixture should pass skeleton config locations");
        validate_person_languages(person, &config.people)
            .expect("valid fixture should pass skeleton config languages");
        validate_person_technologies(person, &config.people)
            .expect("valid fixture should pass skeleton config technologies");
        validate_person_relationships(person, &config.people)
            .expect("valid fixture should pass skeleton config relationships");
        validate_person_channels(person, &config.people)
            .expect("valid fixture should pass skeleton config channels");
        validate_person_statuses(person, &config.people)
            .expect("valid fixture should pass skeleton config statuses");
    }
}

#[test]
fn test_enum_as_str_and_validation_errors() {
    let people = read_people("tests/data/valid").expect("read valid people");
    let alice = people.iter().find(|p| p.name == "Alice Smith").unwrap();
    let config: crm::Config =
        toml::from_str(&std::fs::read_to_string("config.toml.example").unwrap()).unwrap();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

    let mut empty_name = alice.clone();
    empty_name.name = "   ".to_string();
    let err =
        crm::validate_person(&empty_name, today, &config.locations, &config.people).unwrap_err();
    assert!(err.to_string().contains("Person name cannot be empty"));

    let mut no_country = alice.clone();
    no_country.country = None;
    let err =
        crm::validate_person(&no_country, today, &config.locations, &config.people).unwrap_err();
    assert!(err.to_string().contains("Country is required"));

    let mut no_linkedin = alice.clone();
    no_linkedin.linkedin = None;
    crm::validate_person(&no_linkedin, today, &config.locations, &config.people)
        .expect("linkedin is optional");

    let mut bad_filename = alice.clone();
    bad_filename.filename = String::new();
    let err =
        crm::save_person(&bad_filename, today, &config.locations, &config.people).unwrap_err();
    assert!(err.to_string().contains("Invalid file path"));
}

#[test]
fn test_cli_meetups_and_todo_flags() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_crm");
    let valid_dir = std::path::Path::new("tests/data/valid")
        .canonicalize()
        .expect("canonicalize tests/data/valid");

    let meetups_out = Command::new(bin)
        .arg(&valid_dir)
        .arg("--meetups")
        .output()
        .expect("run crm --meetups");
    assert!(meetups_out.status.success());
    let meetups_stdout = String::from_utf8_lossy(&meetups_out.stdout);
    assert!(meetups_stdout.contains("Meetups:"));
    assert!(meetups_stdout.contains("Acme Corp"));

    let todo_out = Command::new(bin)
        .arg(&valid_dir)
        .args(["--todo", "255"])
        .output()
        .expect("run crm --todo 255");
    assert!(todo_out.status.success());
    let todo_stdout = String::from_utf8_lossy(&todo_out.stdout);
    assert!(todo_stdout.contains("TODO items due in the next 255 days:"));

    let todo_zero_out = Command::new(bin)
        .arg(&valid_dir)
        .args(["--todo", "0"])
        .output()
        .expect("run crm --todo 0");
    assert!(todo_zero_out.status.success());
}

#[test]
fn test_validate_person_birthday() {
    let mut person = Person {
        filename: "alice.yaml".to_string(),
        name: "Alice Smith".to_string(),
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
    };

    assert!(validate_person_birthday(&person).is_ok());

    person.birthday = Some("1990-05-14".to_string());
    assert!(validate_person_birthday(&person).is_ok());

    person.birthday = Some("05-14".to_string());
    assert!(validate_person_birthday(&person).is_ok());

    person.birthday = Some("02-29".to_string());
    assert!(validate_person_birthday(&person).is_ok());

    for invalid in [
        "1990.05.14",
        "1990-5-4",
        "1990-02-30",
        "02-30",
        "5-14",
        "13-01",
        "not-a-date",
    ] {
        person.birthday = Some(invalid.to_string());
        assert!(
            validate_person_birthday(&person).is_err(),
            "expected birthday '{invalid}' to be rejected"
        );
    }

    person.birthday = None;
    assert!(crm::validate_person_facebook(&person).is_ok());

    for valid in [
        "https://www.facebook.com/janedoe",
        "https://www.facebook.com/jane.doe.123",
        "https://www.facebook.com/JaneDoe99",
    ] {
        person.facebook = Some(valid.to_string());
        assert!(
            crm::validate_person_facebook(&person).is_ok(),
            "expected facebook '{valid}' to be valid"
        );
    }

    for invalid in [
        "http://www.facebook.com/janedoe",
        "https://facebook.com/janedoe",
        "https://www.facebook.com/",
        "https://www.facebook.com/jane-doe",
        "https://www.facebook.com/jane/doe",
        "janedoe",
    ] {
        person.facebook = Some(invalid.to_string());
        assert!(
            crm::validate_person_facebook(&person).is_err(),
            "expected facebook '{invalid}' to be rejected"
        );
    }
}

#[test]
fn test_next_birthday_date() {
    use chrono::NaiveDate;
    use crm::next_birthday_date;

    let today = NaiveDate::from_ymd_opt(2026, 11, 21).unwrap();
    // Same day -> this year
    assert_eq!(
        next_birthday_date("1990-11-21", today).as_deref(),
        Some("2026.11.21")
    );
    // Later this year -> this year
    assert_eq!(
        next_birthday_date("1990-12-05", today).as_deref(),
        Some("2026.12.05")
    );
    // Earlier in the year -> next year
    assert_eq!(
        next_birthday_date("1990-01-15", today).as_deref(),
        Some("2027.01.15")
    );
    // Leap-day birthday in non-leap next year -> Feb 28
    assert_eq!(
        next_birthday_date("1992-02-29", today).as_deref(),
        Some("2027.02.28")
    );
    // MM-DD birthdays omit turning_age
    assert_eq!(
        crm::next_birthday_info("11-21", today),
        Some(("2026.11.21".to_string(), None))
    );
    assert_eq!(
        crm::next_birthday_info("01-15", today),
        Some(("2027.01.15".to_string(), None))
    );
    assert_eq!(
        crm::next_birthday_info("02-29", today),
        Some(("2027.02.28".to_string(), None))
    );
    assert_eq!(
        crm::next_birthday_info("1990-11-22", today),
        Some(("2026.11.22".to_string(), Some(36)))
    );
}

#[test]
fn test_company_filename_allows_numbers() {
    assert_eq!(
        crm::slugify_company_filename("Acme 42 Corp"),
        "acme-42-corp.yaml"
    );
    assert!(crm::validate_company_filename("acme-42.yaml").is_ok());
    assert!(crm::validate_company_filename("123.yaml").is_ok());
    assert!(crm::validate_company_filename("skeleton.yaml").is_err());
    assert!(crm::validate_company_filename("Acme_42.yaml").is_err());

    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let cm_dir = std::env::temp_dir().join(format!("crm_test_company_num_{unique}"));
    let companies_dir = cm_dir.join("companies");
    std::fs::create_dir_all(&companies_dir).expect("create companies dir");

    let company = crm::Company {
        filename: companies_dir
            .join("acme-42.yaml")
            .to_string_lossy()
            .to_string(),
        name: "Acme 42".to_string(),
        url: "https://acme42.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    crm::save_company(&company).expect("save company with numeric filename");

    let loaded = read_companies(cm_dir.to_str().unwrap());
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].name, "Acme 42");
    assert!(loaded[0].filename.ends_with("acme-42.yaml"));

    let _ = std::fs::remove_dir_all(&cm_dir);
}

#[test]
fn test_cli_show_meetups_and_todo_with_birthdays() {
    let today = chrono::Local::now().date_naive();
    let in_5_days = (today + chrono::Duration::days(5))
        .format("%Y.%m.%d")
        .to_string();
    let in_100_days = (today + chrono::Duration::days(100))
        .format("%Y.%m.%d")
        .to_string();
    let bday_soon = (today + chrono::Duration::days(3))
        .format("1990-%m-%d")
        .to_string();

    let people = vec![Person {
        filename: "alice.yaml".to_string(),
        name: "Alice".to_string(),
        birthday: Some(bday_soon),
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
        todo: vec![
            crm::Todo {
                date: in_5_days,
                text: "Ping Alice".to_string(),
                how: "Email".to_string(),
            },
            crm::Todo {
                date: in_100_days,
                text: "Far future".to_string(),
                how: "Email".to_string(),
            },
        ],
        events: vec![],
        comment: None,
    }];

    let companies = vec![crm::Company {
        filename: "acme.yaml".to_string(),
        name: "Acme".to_string(),
        url: "https://acme.example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![crm::Meetup {
            date: "2026.12.01".to_string(),
            group: "Rust".to_string(),
            comments: None,
        }],
    }];

    let cli_meetups = crm::cli::Cli {
        path: String::new(),
        meetups: true,
        todo: None,
        validate: false,
        warn: false,
    };
    crm::cli::show_meetups(&cli_meetups, companies.clone());

    let cli_no_meetups = crm::cli::Cli {
        path: String::new(),
        meetups: false,
        todo: Some(30),
        validate: false,
        warn: false,
    };
    crm::cli::show_meetups(&cli_no_meetups, companies);
    crm::cli::show_todo(cli_no_meetups, people);
}

#[test]
fn test_lib_error_branches() {
    assert_eq!(crm::slugify_person_filename("12345"), "");
    assert!(crm::validate_person_filename("skeleton.yaml").is_err());
    assert!(crm::validate_person_filename("Bad.yaml").is_err());

    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let cm_dir = std::env::temp_dir().join(format!("crm_test_lib_err_{unique}"));
    let people_dir = cm_dir.join("people");
    std::fs::create_dir_all(&people_dir).unwrap();
    // .swp and subdirectory are ignored
    std::fs::create_dir_all(people_dir.join("nested")).unwrap();
    std::fs::write(people_dir.join(".tmp.yaml.swp"), "ignored").unwrap();
    assert!(read_people(cm_dir.to_str().unwrap()).unwrap().is_empty());

    // Invalid YAML inside people/
    std::fs::write(people_dir.join("bad-yaml.yaml"), "name: [unclosed").unwrap();
    assert!(read_people(cm_dir.to_str().unwrap()).is_err());

    let _ = std::fs::remove_dir_all(&cm_dir);
}

#[test]
fn test_read_google_contacts() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_google_{unique}"));
    std::fs::create_dir_all(dir.join("companies")).unwrap();
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("google")).unwrap();
    let csv_path = dir.join("google/contacts.csv");
    let header = "First Name,Middle Name,Last Name,Phonetic First Name,Phonetic Middle Name,Phonetic Last Name,Name Prefix,Name Suffix,Nickname,File As,Organization Name,Organization Title,Organization Department,Birthday,Notes,Photo,Labels,E-mail 1 - Label,E-mail 1 - Value,E-mail 2 - Label,E-mail 2 - Value,E-mail 3 - Label,E-mail 3 - Value,E-mail 4 - Label,E-mail 4 - Value,Phone 1 - Label,Phone 1 - Value,Phone 2 - Label,Phone 2 - Value,Phone 3 - Label,Phone 3 - Value,Phone 4 - Label,Phone 4 - Value,Phone 5 - Label,Phone 5 - Value,Address 1 - Label,Address 1 - Formatted,Address 1 - Street,Address 1 - City,Address 1 - PO Box,Address 1 - Region,Address 1 - Postal Code,Address 1 - Country,Address 1 - Extended Address,Address 2 - Label,Address 2 - Formatted,Address 2 - Street,Address 2 - City,Address 2 - PO Box,Address 2 - Region,Address 2 - Postal Code,Address 2 - Country,Address 2 - Extended Address,Relation 1 - Label,Relation 1 - Value,Website 1 - Label,Website 1 - Value,Event 1 - Label,Event 1 - Value,Custom Field 1 - Label,Custom Field 1 - Value";
    let pad = ",".repeat(58);
    let csv_content = format!("{header}\nAlice,Marie,Smith{pad}\nBob,,Jones{pad}\n",);
    std::fs::write(&csv_path, &csv_content).unwrap();

    let contacts = crm::read_google_contacts(csv_path.to_str().unwrap()).unwrap();
    assert_eq!(
        contacts,
        vec![
            crm::GoogleContact {
                first_name: "Alice".to_string(),
                middle_name: "Marie".to_string(),
                last_name: "Smith".to_string(),
                ..Default::default()
            },
            crm::GoogleContact {
                first_name: "Bob".to_string(),
                middle_name: String::new(),
                last_name: "Jones".to_string(),
                ..Default::default()
            },
        ]
    );
    // Verify file is never modified
    assert_eq!(std::fs::read_to_string(&csv_path).unwrap(), csv_content);

    // CLI loads <path>/google/contacts.csv when present
    let bin = env!("CARGO_BIN_EXE_crm");
    let ok_out = std::process::Command::new(bin)
        .arg(&dir)
        .arg("--validate")
        .output()
        .expect("run crm --validate with google/contacts.csv");
    assert!(
        ok_out.status.success(),
        "Expected success, stderr: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );

    // Invalid <path>/google/contacts.csv fails CLI validation
    std::fs::write(&csv_path, "bad,header\n1\n").unwrap();
    let err_out = std::process::Command::new(bin)
        .arg(&dir)
        .arg("--validate")
        .output()
        .expect("run crm --validate with invalid google/contacts.csv");
    assert!(!err_out.status.success());

    // Missing file returns Err from read_google_contacts
    assert!(crm::read_google_contacts(dir.join("missing.csv").to_str().unwrap()).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_lib_validation_and_google_contact_helpers() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("crm_test_cov_lib_{unique}"));
    std::fs::create_dir_all(&dir).unwrap();

    // Invalid config.toml returns Err
    std::fs::write(dir.join("config.toml"), "not valid = [toml").unwrap();
    assert!(crm::read_app_config(dir.to_str().unwrap()).is_err());

    // save_app_config with page_size = 0 returns Err
    let mut bad_cfg = crm::Config::default();
    bad_cfg.tui.page_size = 0;
    assert!(crm::save_app_config(&dir, &bad_cfg).is_err());

    // validate_company error branches
    let empty_name = crm::Company {
        filename: String::new(),
        name: "   ".to_string(),
        url: "https://example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    assert!(crm::validate_company(&empty_name)
        .unwrap_err()
        .to_string()
        .contains("Company name cannot be empty"));

    let empty_meetup_date = crm::Company {
        filename: String::new(),
        name: "Acme".to_string(),
        url: "https://example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![crm::Meetup {
            date: " ".to_string(),
            group: "Rust".to_string(),
            comments: None,
        }],
    };
    assert!(crm::validate_company(&empty_meetup_date)
        .unwrap_err()
        .to_string()
        .contains("date cannot be empty"));

    let empty_meetup_group = crm::Company {
        filename: String::new(),
        name: "Acme".to_string(),
        url: "https://example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![crm::Meetup {
            date: "2026.12.01".to_string(),
            group: " ".to_string(),
            comments: None,
        }],
    };
    assert!(crm::validate_company(&empty_meetup_group)
        .unwrap_err()
        .to_string()
        .contains("group cannot be empty"));

    // save_company with empty filename returns Err
    let empty_filename_company = crm::Company {
        filename: String::new(),
        name: "Acme".to_string(),
        url: "https://example.com".to_string(),
        address: None,
        comments: None,
        meetups: vec![],
    };
    assert!(crm::save_company(&empty_filename_company).is_err());

    // GoogleContact::display_name fallbacks and non_empty_fields without label
    let nick = crm::GoogleContact {
        nickname: "Ally".to_string(),
        ..Default::default()
    };
    assert_eq!(nick.display_name(), "Ally");

    let org = crm::GoogleContact {
        organization_name: "Acme".to_string(),
        ..Default::default()
    };
    assert_eq!(org.display_name(), "Acme");

    let unnamed = crm::GoogleContact::default();
    assert_eq!(unnamed.display_name(), "(Unnamed Contact)");
    assert!(unnamed.non_empty_fields().is_empty());

    let unlabeled_email = crm::GoogleContact {
        email_1_value: "a@example.com".to_string(),
        ..Default::default()
    };
    assert_eq!(
        unlabeled_email.non_empty_fields(),
        vec![("E-mail 1".to_string(), "a@example.com".to_string())]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_coverage_gaps_cli_lib_events() {
    let dir = std::env::temp_dir().join(format!(
        "crm_test_cov_gaps_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();
    std::fs::write(
        dir.join("config.toml"),
        format!("{TEST_LOCATIONS_TOML}\n").replace("channels = [", "channels = [\"\", "),
    )
    .unwrap();

    let make_person =
        |filename: &str, name: &str, country: Option<&str>, comment: Option<&str>| Person {
            filename: filename.to_string(),
            name: name.to_string(),
            birthday: None,
            home: None,
            linkedin: None,
            title: None,
            company: None,
            city: None,
            state: None,
            country: country.map(str::to_string),
            github: None,
            gitlab: None,
            crates: None,
            facebook: None,
            comment: comment.map(str::to_string),
            technologies: vec![],
            languages: vec![],
            relationships: None,
            events: vec![],
            status: "Active".to_string(),
            todo: vec![],
        };

    // validate_person_locations with country: None (lib.rs:309)
    let no_country = make_person("no-country.yaml", "No Country", None, None);
    let locs = crm::read_app_config(dir.to_str().unwrap())
        .unwrap()
        .locations;
    assert!(validate_person_locations(&no_country, &locs)
        .unwrap_err()
        .to_string()
        .contains("Country is required"));

    // serialize_person_yaml with blank line in multiline comment (lib.rs:602-603)
    let with_blank_comment = make_person(
        "blank.yaml",
        "Blank Comment",
        Some("USA"),
        Some("line 1\n\nline 2"),
    );
    let yaml = crm::serialize_person_yaml(&with_blank_comment).unwrap();
    assert!(yaml.contains("line 1"));
    assert!(yaml.contains("line 2"));

    // GoogleContact::non_empty_fields with address_1_formatted (lib.rs:1027)
    let formatted_addr = crm::GoogleContact {
        address_1_label: "Work".to_string(),
        address_1_formatted: "123 Main St, NYC".to_string(),
        ..Default::default()
    };
    assert_eq!(
        formatted_addr.non_empty_fields(),
        vec![(
            "Address 1 (Work)".to_string(),
            "123 Main St, NYC".to_string()
        )]
    );

    // Invalid TOML in events.toml (events.rs:45)
    std::fs::write(dir.join("events.toml"), "tasks = [invalid").unwrap();
    assert!(crm::events::read_event_tasks_config(dir.to_str().unwrap()).is_err());

    // speaker_display_name fallback for unknown speaker (events.rs:154)
    assert_eq!(
        crm::events::speaker_display_name("unknown-person.yaml", &[]),
        "unknown-person.yaml"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_run_warn_with_missing_how_and_free_text_company() {
    let dir = std::env::temp_dir().join(format!("crm-cli-warn-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();
    std::fs::write(
        dir.join("config.toml"),
        format!("{TEST_LOCATIONS_TOML}\n").replace("channels = [", "channels = [\"\", "),
    )
    .unwrap();
    std::fs::write(
        dir.join("people/warn-person.yaml"),
        r#"
name: Warn Person
country: USA
company: Unlisted Free Text Corp
status: Active
technologies: []
languages: []
events: []
todo:
  - date: "2026.12.20"
    how: ""
    text: Missing how field
"#,
    )
    .unwrap();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_crm"))
        .arg(dir.to_str().unwrap())
        .arg("--warn")
        .output()
        .expect("run crm --warn");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing `how`") || stderr.contains("Warn Person"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_run_with_tui_default_path() {
    let args = crm::cli::Cli {
        path: "tests/data/valid".to_string(),
        todo: None,
        meetups: false,
        validate: false,
        warn: false,
    };

    let mut called = false;
    crm::cli::run_with_tui(
        args,
        |cm_path, people, companies, _google, todo_days, _tui, _loc, _people_cfg| {
            called = true;
            assert_eq!(cm_path, "tests/data/valid");
            assert!(!people.is_empty());
            assert!(!companies.is_empty());
            assert_eq!(todo_days, None);
            Ok(())
        },
    )
    .expect("run_with_tui should succeed");
    assert!(called);

    let err_args = crm::cli::Cli {
        path: "tests/data/valid".to_string(),
        todo: None,
        meetups: false,
        validate: false,
        warn: false,
    };
    let err = crm::cli::run_with_tui(err_args, |_, _, _, _, _, _, _, _| {
        Err(anyhow::anyhow!("tui launch failed"))
    });
    assert!(err.is_err());
}

#[test]
fn test_cli_run_with_tui_warn_and_events() {
    let dir = std::env::temp_dir().join(format!(
        "crm_cli_warn_events_{}_{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();
    std::fs::create_dir_all(dir.join("events")).unwrap();
    std::fs::write(dir.join("config.toml"), TEST_LOCATIONS_TOML).unwrap();
    std::fs::write(
        dir.join("people/warn-person.yaml"),
        r#"
name: Warn Person
country: USA
technologies:
  - Rust
status: Active
languages:
  - English
todo:
  - date: "2026.11.10"
    how: Other
    text: "Other how field"
events: []
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("events/2026-06-01-meetup.yaml"),
        r#"
title: June Meetup
date: "2026.06.01"
speakers:
  - warn-person.yaml
"#,
    )
    .unwrap();

    let args = crm::cli::Cli {
        path: dir.to_string_lossy().to_string(),
        todo: None,
        meetups: false,
        validate: false,
        warn: true,
    };
    crm::cli::run_with_tui(args, |_, _, _, _, _, _, _, _| Ok(()))
        .expect("run_with_tui with --warn and events should succeed");

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn test_non_utf8_filenames_in_people_and_events() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let dir = std::env::temp_dir().join(format!(
        "crm_non_utf8_{}_{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("events")).unwrap();

    let bad_name = OsStr::from_bytes(b"\xff.yaml");
    std::fs::write(dir.join("people").join(bad_name), "name: Bad\n").unwrap();
    assert!(read_people(dir.to_str().unwrap()).is_err());

    std::fs::write(dir.join("events").join(bad_name), "title: Bad\n").unwrap();
    let events = crm::events::read_organized_events(dir.to_str().unwrap())
        .expect("non-utf8 event filename should be skipped");
    assert!(events.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_mutation_fixes_lib_and_cli() {
    use std::process::Command;

    // 1. save_app_config allows page_size == 1 (catches < 1 -> <= 1)
    let dir = std::env::temp_dir().join(format!(
        "crm_mut_lib_cli_{}_{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("people")).unwrap();
    std::fs::create_dir_all(dir.join("companies")).unwrap();

    let mut cfg: crm::Config = toml::from_str(TEST_LOCATIONS_TOML).unwrap();
    cfg.tui.page_size = 1;
    crm::save_app_config(&dir, &cfg).expect("page_size == 1 should be valid");

    // 2. get_empty_string default when filename is omitted in YAML
    let person_no_filename: Person = serde_yml::from_str(
        "name: No Filename\ncountry: USA\ntechnologies: []\nstatus: Active\nevents: []\n",
    )
    .expect("deserialize person without filename");
    assert_eq!(person_no_filename.filename, "");

    // 3. parse_birthday_parts boundary invalid formats
    let today = chrono::Local::now().date_naive();
    assert!(crm::next_birthday_date("+990-01-01", today).is_none());
    assert!(crm::next_birthday_date("01-1", today).is_none());
    assert!(crm::next_birthday_date("+1-01", today).is_none());

    // 4. format_birthday_task for 0 and negative ages
    assert_eq!(crm::format_birthday_task(Some(0)), "Birthday");
    assert_eq!(crm::format_birthday_task(Some(-1)), "Birthday");

    // 5. show_todo --todo 0 and --todo 5 boundary dates
    let today_str = today.format("%Y.%m.%d").to_string();
    let plus5_str = (today + chrono::Duration::days(5))
        .format("%Y.%m.%d")
        .to_string();
    let plus10_str = (today + chrono::Duration::days(10))
        .format("%Y.%m.%d")
        .to_string();

    std::fs::write(dir.join("config.toml"), TEST_LOCATIONS_TOML).unwrap();
    std::fs::write(
        dir.join("people/todo-boundary.yaml"),
        format!(
            "name: Boundary User\ncountry: USA\ntechnologies: []\nstatus: Active\ntodo:\n  - date: \"{today_str}\"\n    how: Email\n    text: Due today task\n  - date: \"{plus5_str}\"\n    how: Email\n    text: Due in 5 days task\n  - date: \"{plus10_str}\"\n    how: Email\n    text: Due in 10 days task\nevents: []\n"
        ),
    )
    .unwrap();

    let bin = env!("CARGO_BIN_EXE_crm");
    let out5 = Command::new(bin)
        .arg(&dir)
        .args(["--todo", "5"])
        .output()
        .expect("run crm --todo 5");
    assert!(out5.status.success());
    let stdout5 = String::from_utf8_lossy(&out5.stdout);
    assert!(stdout5.contains("Due today task"), "stdout5: {stdout5}");
    assert!(stdout5.contains("Due in 5 days task"), "stdout5: {stdout5}");
    assert!(
        !stdout5.contains("Due in 10 days task"),
        "stdout5: {stdout5}"
    );

    let out0 = Command::new(bin)
        .arg(&dir)
        .args(["--todo", "0"])
        .output()
        .expect("run crm --todo 0");
    assert!(out0.status.success());
    let stdout0 = String::from_utf8_lossy(&out0.stdout);
    assert!(stdout0.contains("Due today task"), "stdout0: {stdout0}");
    assert!(
        !stdout0.contains("Due in 5 days task"),
        "stdout0: {stdout0}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
