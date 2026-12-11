use crm::google::{read_google_contacts, GoogleContact};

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

    let contacts = read_google_contacts(csv_path.to_str().unwrap()).unwrap();
    assert_eq!(
        contacts,
        vec![
            GoogleContact {
                first_name: "Alice".to_string(),
                middle_name: "Marie".to_string(),
                last_name: "Smith".to_string(),
                ..Default::default()
            },
            GoogleContact {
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
    assert!(read_google_contacts(dir.join("missing.csv").to_str().unwrap()).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_google_contact_helpers() {
    // GoogleContact::display_name fallbacks and non_empty_fields without label
    let nick = GoogleContact {
        nickname: "Ally".to_string(),
        ..Default::default()
    };
    assert_eq!(nick.display_name(), "Ally");

    let org = GoogleContact {
        organization_name: "Acme".to_string(),
        ..Default::default()
    };
    assert_eq!(org.display_name(), "Acme");

    let unnamed = GoogleContact::default();
    assert_eq!(unnamed.display_name(), "(Unnamed Contact)");
    assert!(unnamed.non_empty_fields().is_empty());

    let unlabeled_email = GoogleContact {
        email_1_value: "a@example.com".to_string(),
        ..Default::default()
    };
    assert_eq!(
        unlabeled_email.non_empty_fields(),
        vec![("E-mail 1".to_string(), "a@example.com".to_string())]
    );

    // GoogleContact::non_empty_fields with address_1_formatted
    let formatted_addr = GoogleContact {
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
}
