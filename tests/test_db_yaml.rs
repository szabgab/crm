use crm::db_yaml::{read_companies, read_organized_events, read_people, save_company};
use crm::{validate_person_technologies, PeopleConfig, Person};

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
    save_company(&company).expect("save company with numeric filename");

    let loaded = read_companies(cm_dir.to_str().unwrap());
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].name, "Acme 42");
    assert!(loaded[0].filename.ends_with("acme-42.yaml"));

    let _ = std::fs::remove_dir_all(&cm_dir);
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
    let events = read_organized_events(dir.to_str().unwrap())
        .expect("non-utf8 event filename should be skipped");
    assert!(events.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_read_companies_and_people_missing_dir_returns_empty() {
    let dir = std::env::temp_dir().join(format!(
        "crm_missing_companies_{}_{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    assert!(read_companies(dir.to_str().unwrap()).is_empty());
    assert!(read_people(dir.to_str().unwrap()).unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_items_read_save_slugify_and_validate() {
    let dir = std::env::temp_dir().join(format!("crm_test_items_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Missing items/ dir returns empty
    assert!(crm::read_items(&dir.to_string_lossy()).unwrap().is_empty());

    assert_eq!(
        crm::slugify_item_filename("2026.12.24", "Call Alice about Rust!"),
        "2026-12-24-call-alice-about-rust.yaml"
    );
    assert_eq!(
        crm::slugify_item_filename("2026.12.24", "!!!"),
        "2026-12-24-item.yaml"
    );
    assert_eq!(crm::slugify_item_filename("", "hello"), "hello.yaml");
    let long_slug = crm::slugify_item_filename(
        "2026.12.24",
        "this is a very long text description that exceeds fifty characters easily",
    );
    assert!(long_slug.starts_with("2026-12-24-"));
    assert!(long_slug.len() <= "2026-12-24-".len() + 50 + ".yaml".len());

    let people_cfg = PeopleConfig {
        channels: vec!["email".to_string(), "phone".to_string()],
        ..Default::default()
    };

    let item1_path = crm::next_available_item_filename(&dir, "2026.12.24", "Follow up");
    assert!(item1_path.ends_with("2026-12-24-follow-up.yaml"));
    let item1 = crm::Item {
        filename: item1_path.clone(),
        date: "2026.12.24".to_string(),
        how: "email".to_string(),
        text: "Follow up".to_string(),
        status: crm::ItemStatus::Todo,
        repeat: crm::Recurrence::None,
    };
    crm::save_item(&item1, &people_cfg).unwrap();

    // Collision appends -2 and -3
    let item2_path = crm::next_available_item_filename(&dir, "2026.12.24", "Follow up");
    assert!(item2_path.ends_with("2026-12-24-follow-up-2.yaml"));
    let item2 = crm::Item {
        filename: item2_path.clone(),
        date: "2026.12.25".to_string(),
        how: "phone".to_string(),
        text: "Done task".to_string(),
        status: crm::ItemStatus::Done,
        repeat: crm::Recurrence::None,
    };
    crm::save_item(&item2, &people_cfg).unwrap();

    let item2_dup_path = crm::next_available_item_filename(&dir, "2026.12.24", "Follow up");
    assert!(item2_dup_path.ends_with("2026-12-24-follow-up-3.yaml"));

    let item3_path = crm::next_available_item_filename(&dir, "2026.12.26", "Skipped task");
    let item3 = crm::Item {
        filename: item3_path,
        date: "2026.12.26".to_string(),
        how: "email".to_string(),
        text: "Skipped task".to_string(),
        status: crm::ItemStatus::Skipped,
        repeat: crm::Recurrence::None,
    };
    crm::save_item(&item3, &people_cfg).unwrap();

    let loaded = crm::read_items(&dir.to_string_lossy()).unwrap();
    assert_eq!(loaded.len(), 3);
    assert_eq!(crm::ItemStatus::Todo.as_str(), "todo");
    assert_eq!(crm::ItemStatus::Done.as_str(), "done");
    assert_eq!(crm::ItemStatus::Skipped.as_str(), "skipped");
    assert_eq!(crm::ItemStatus::Done.label(), "DONE");
    assert_eq!(crm::ItemStatus::Skipped.label(), "SKIPPED");

    // Validation error branches
    assert!(crm::validate_item_filename("skeleton.yaml").is_err());
    assert!(crm::validate_item_filename("Bad_Name.yaml").is_err());

    let bad_date = crm::Item {
        date: "bad".to_string(),
        ..item1.clone()
    };
    assert!(crm::validate_item(&bad_date, &people_cfg).is_err());

    let bad_channel = crm::Item {
        how: "carrier-pigeon".to_string(),
        ..item1.clone()
    };
    assert!(crm::validate_item(&bad_channel, &people_cfg).is_err());

    let empty_text = crm::Item {
        text: "   ".to_string(),
        ..item1
    };
    assert!(crm::validate_item(&empty_text, &people_cfg).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_item_recurrence_next_date_and_yaml_roundtrip() {
    assert_eq!(crm::Recurrence::None.next_date("2026.12.24"), None);
    assert_eq!(
        crm::Recurrence::Daily.next_date("2026.12.31"),
        Some("2027.01.01".to_string())
    );
    assert_eq!(
        crm::Recurrence::Weekly.next_date("2026.12.24"),
        Some("2026.12.31".to_string())
    );
    assert_eq!(
        crm::Recurrence::Monthly.next_date("2026.01.31"),
        Some("2026.02.28".to_string())
    );
    assert_eq!(
        crm::Recurrence::Monthly.next_date("2024.01.31"),
        Some("2024.02.29".to_string())
    );
    assert_eq!(
        crm::Recurrence::Yearly.next_date("2024.02.29"),
        Some("2025.02.28".to_string())
    );
    assert_eq!(crm::Recurrence::Daily.next_date("invalid"), None);

    assert_eq!(crm::Recurrence::None.label(), "None");
    assert_eq!(crm::Recurrence::Daily.label(), "Daily");
    assert_eq!(crm::Recurrence::Weekly.label(), "Weekly");
    assert_eq!(crm::Recurrence::Monthly.label(), "Monthly");
    assert_eq!(crm::Recurrence::Yearly.label(), "Yearly");

    let dir = std::env::temp_dir().join(format!("crm_test_repeat_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = PeopleConfig {
        channels: vec!["email".to_string()],
        ..Default::default()
    };
    let item = crm::Item {
        filename: dir
            .join("items/2026-12-24-monthly.yaml")
            .to_string_lossy()
            .to_string(),
        date: "2026.12.24".to_string(),
        how: "email".to_string(),
        text: "Monthly check-in".to_string(),
        status: crm::ItemStatus::Todo,
        repeat: crm::Recurrence::Monthly,
    };
    crm::save_item(&item, &cfg).unwrap();
    let raw = std::fs::read_to_string(&item.filename).unwrap();
    assert!(raw.contains("repeat: monthly"));
    let loaded = crm::read_items(&dir.to_string_lossy()).unwrap();
    assert_eq!(loaded[0].repeat, crm::Recurrence::Monthly);

    let _ = std::fs::remove_dir_all(&dir);
}
