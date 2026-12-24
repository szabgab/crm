use clap::Parser;

use crate::{
    collect_free_text_company_warnings, events, format_birthday_task, next_birthday_info,
    read_app_config, read_companies, read_google_contacts, read_items, read_people, tui,
    validate_item, validate_person_channels, validate_person_dates_and_order,
    validate_person_languages, validate_person_locations, validate_person_relationships,
    validate_person_statuses, validate_person_technologies, Company, Item, ItemStatus, Meetup,
    Person,
};

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[arg(help = "Path to the CRM data directory")]
    pub path: String,

    #[arg(
        long,
        help = "Show the todo items that have passed or are due in N days (default 1)"
    )]
    pub todo: Option<u8>,

    #[arg(long, default_value_t = false)]
    pub meetups: bool,

    #[arg(
        long,
        default_value_t = false,
        help = "Validate configuration and all data files, then exit"
    )]
    pub validate: bool,

    #[arg(
        long,
        default_value_t = false,
        help = "Warn about missing `how` fields and free-text `company` values"
    )]
    pub warn: bool,
}

pub fn run() -> anyhow::Result<()> {
    let args = Cli::parse();
    run_with_tui(args, tui::run_tui)
}

#[allow(clippy::type_complexity)]
pub fn run_with_tui<F>(args: Cli, run_tui: F) -> anyhow::Result<()>
where
    F: FnOnce(
        &str,
        Vec<Person>,
        Vec<Company>,
        Vec<crate::GoogleContact>,
        Option<u8>,
        crate::TuiConfig,
        crate::LocationsConfig,
        crate::PeopleConfig,
    ) -> anyhow::Result<()>,
{
    let cm_path = args.path.as_str();
    let dir_path = std::path::Path::new(cm_path);
    if !dir_path.exists() {
        anyhow::bail!("CRM path '{cm_path}' does not exist");
    }
    if !dir_path.is_dir() {
        anyhow::bail!("CRM path '{cm_path}' is not a directory");
    }
    let config = read_app_config(cm_path)?;

    let now = chrono::Local::now();

    let companies = read_companies(cm_path);
    let people = read_people(cm_path)?;
    let google_contacts_path = std::path::Path::new(cm_path).join("google/contacts.csv");
    let google_contacts = if google_contacts_path.exists() {
        read_google_contacts(&google_contacts_path.to_string_lossy())?
    } else {
        Vec::new()
    };
    let event_tasks_config = events::read_event_tasks_config(cm_path)?;
    let organized_events = events::read_organized_events(cm_path)?;
    for event in &organized_events {
        events::validate_organized_event(event, &people, &event_tasks_config)?;
    }
    let items = read_items(cm_path)?;
    for item in &items {
        validate_item(item, &config.people)?;
    }

    for person in &people {
        validate_person_locations(person, &config.locations)?;
        validate_person_languages(person, &config.people)?;
        validate_person_technologies(person, &config.people)?;
        validate_person_relationships(person, &config.people)?;
        validate_person_channels(person, &config.people)?;
        validate_person_statuses(person, &config.people)?;
        validate_person_dates_and_order(person, now.date_naive())?;
    }

    if args.warn {
        for warning in collect_free_text_company_warnings(&people, &companies) {
            eprintln!("{warning}");
        }
    }

    if args.validate {
        return Ok(());
    }

    if !args.meetups && args.todo.is_none() && !args.warn {
        run_tui(
            cm_path,
            people,
            companies,
            google_contacts,
            None,
            config.tui,
            config.locations,
            config.people,
        )?;
        return Ok(());
    }

    show_meetups(&args, companies);
    show_todo_with_items(args, people, &items);

    Ok(())
}

pub fn show_meetups(args: &Cli, companies: Vec<Company>) {
    if !args.meetups {
        return;
    }
    println!("Meetups:");
    let mut meetups = companies
        .iter()
        .flat_map(|company| company.meetups.iter().map(move |meetup| (company, meetup)))
        .collect::<Vec<(&Company, &Meetup)>>();

    meetups.sort_by(|a, b| a.1.date.cmp(&b.1.date));

    for (company, meetup) in meetups {
        println!("{} {:15} {}", meetup.date, meetup.group, company.name);
    }
}

pub fn show_todo(args: Cli, people: Vec<Person>) {
    show_todo_with_items(args, people, &[]);
}

pub fn show_todo_with_items(args: Cli, people: Vec<Person>, items: &[Item]) {
    if let Some(todo_days) = args.todo {
        let now = chrono::Local::now();
        // add 1 day to include today
        let end_date = now + chrono::Duration::days(todo_days as i64);
        dbg!(end_date);
        let end_date_str = &end_date.date_naive().to_string().replace("-", ".");
        let mut todos: Vec<(String, String, String)> = vec![];
        println!("TODO items due in the next {} days:", todo_days);
        println!("-----------------------------------");
        let today = now.date_naive();
        for person in people {
            for event in person.todo {
                todos.push((event.date, person.name.clone(), event.text));
            }
            if let Some(ref birthday) = person.birthday {
                if let Some((bday_date, turning_age)) = next_birthday_info(birthday, today) {
                    todos.push((
                        bday_date,
                        person.name.clone(),
                        format_birthday_task(turning_age),
                    ));
                }
            }
        }
        for item in items {
            if item.status == ItemStatus::Todo {
                todos.push((item.date.clone(), "-".to_string(), item.text.clone()));
            }
        }
        todos.sort_by(|a, b| a.0.cmp(&b.0));
        for (date, name, text) in todos {
            if date.cmp(end_date_str) == std::cmp::Ordering::Greater {
                break;
            }
            println!("{} {:15} {}", date, name, text);
        }
    }
}
