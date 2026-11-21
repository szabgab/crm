use std::error::Error;
use std::fs::File;

use clap::Parser;
use google_contacts_csv::Record;

use crm::{
    collect_missing_how_warnings, read_companies, read_people, validate_person_dates_and_order,
    validate_person_languages, validate_person_locations, validate_person_technologies, Config,
};

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[arg(
        long,
        help = "Show the todo items that have passed or are due in N days (default 1)"
    )]
    todo: Option<u8>,

    #[arg(long, default_value_t = false)]
    meetups: bool,

    #[arg(
        long,
        default_value_t = false,
        help = "Validate configuration and all data files, then exit"
    )]
    validate: bool,

    #[arg(
        long,
        default_value_t = false,
        help = "Warn about every event and todo item missing a `how` field"
    )]
    warn: bool,
    //query: String,
}

// todo items with date and text and a tool to list all the todo items that have passed their date or are due today
// another command to list todo items that are due in the next 7 days

#[allow(dead_code)]
fn read_google_contatcs_file(filepath: &str) -> Result<Vec<Record>, Box<dyn Error>> {
    let mut records: Vec<Record> = vec![];
    match File::open(filepath) {
        Ok(file) => {
            let mut rdr = csv::Reader::from_reader(file);
            for result in rdr.deserialize() {
                let record: Record = result?;
                records.push(record);
            }
        }
        Err(error) => panic!("Error opening file {}: {}", filepath, error),
    }
    Ok(records)
}
fn main() -> anyhow::Result<()> {
    let args = Cli::parse();

    let bd = directories::BaseDirs::new().unwrap();
    let home_dir = bd.home_dir();

    let config_file = home_dir.join(".crm.toml");
    // println!("config_file: {:?}", config_file);
    let config_str = std::fs::read_to_string(config_file).unwrap();
    let config: Config = toml::from_str(&config_str).unwrap();

    //println!("query: {}", args.query);
    //println!("config: {:?}", config);
    let now = chrono::Local::now();
    //println!("now: {:?}", now.date_naive());

    //let _contacts = read_google_contatcs_file(&config.google_contacts).unwrap();
    let companies = read_companies(config.cm.as_str());
    let people = read_people(config.cm.as_str())?;
    let event_tasks_config = crm::events::read_event_tasks_config(config.cm.as_str())?;
    let organized_events = crm::events::read_organized_events(config.cm.as_str())?;
    for event in &organized_events {
        crm::events::validate_organized_event(event, &people, &event_tasks_config)?;
    }
    // for company in companies {
    //     println!("Companies: {company:?}");
    // }

    for person in &people {
        validate_person_locations(person, &config.locations)?;
        validate_person_languages(person, &config.people)?;
        validate_person_technologies(person, &config.people)?;
        validate_person_dates_and_order(person, now.date_naive())?;
    }

    // TODO: case insensitive search ?
    //for contact in contacts {
    //if contact.first_name.contains(&args.query) || contact.last_name.contains(&args.query) {
    //println!("{:?}", contact);

    // if first hit is found, exit
    //std::process::exit(0);
    //}
    //}

    //println!("People:");
    // for person in people {
    //     //if person.name.contains(&args.query) {
    //     println!("{:?}", person);
    //     //}
    // }

    if args.warn {
        for warning in collect_missing_how_warnings(&people) {
            eprintln!("{warning}");
        }
    }

    if args.validate {
        return Ok(());
    }

    if !args.meetups && args.todo.is_none() && !args.warn {
        crm::tui::run_tui(
            config.cm.as_str(),
            people,
            companies,
            None,
            config.tui,
            config.locations,
            config.people,
        )?;
        return Ok(());
    }

    show_meetups(&args, companies);
    show_todo(args, people);

    Ok(())
}

fn show_meetups(args: &Cli, companies: Vec<crm::Company>) {
    if !args.meetups {
        return;
    }
    println!("Meetups:");
    let mut meetups = companies
        .iter()
        .flat_map(|company| company.meetups.iter().map(move |meetup| (company, meetup)))
        .collect::<Vec<(&crm::Company, &crm::Meetup)>>();

    meetups.sort_by(|a, b| a.1.date.cmp(&b.1.date));

    for (company, meetup) in meetups {
        println!("{} {:15} {}", meetup.date, meetup.group, company.name);
    }
}

fn show_todo(args: Cli, people: Vec<crm::Person>) {
    if let Some(todo_days) = args.todo {
        let now = chrono::Local::now();
        // add 1 day to include today
        let end_date = now + chrono::Duration::days(todo_days as i64);
        dbg!(end_date);
        let end_date_str = &end_date.date_naive().to_string().replace("-", ".");
        let mut todos = vec![];
        println!("TODO items due in the next {} days:", todo_days);
        println!("-----------------------------------");
        let today = now.date_naive();
        for person in people {
            for event in person.todo {
                todos.push((event, person.name.clone()));
            }
            if let Some(ref birthday) = person.birthday {
                if let Some((bday_date, turning_age)) = crm::next_birthday_info(birthday, today) {
                    todos.push((
                        crm::Todo {
                            date: bday_date,
                            how: None,
                            text: crm::format_birthday_task(turning_age),
                        },
                        person.name.clone(),
                    ));
                }
            }
        }
        todos.sort_by(|a, b| a.0.date.cmp(&b.0.date));
        for todo in todos {
            if todo.0.date.cmp(end_date_str) == std::cmp::Ordering::Greater {
                break;
            }
            println!("{} {:15} {}", todo.0.date, todo.1, todo.0.text);
        }
    }
}
