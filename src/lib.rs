use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub mod tui;

pub const DEFAULT_TUI_PAGE_SIZE: usize = 20;

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct TuiConfig {
    #[serde(default = "default_tui_page_size")]
    pub page_size: usize,
}

fn default_tui_page_size() -> usize {
    DEFAULT_TUI_PAGE_SIZE
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            page_size: DEFAULT_TUI_PAGE_SIZE,
        }
    }
}

impl TuiConfig {
    pub fn effective_page_size(&self) -> usize {
        self.page_size.max(1)
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct LocationsConfig {
    #[serde(default)]
    pub countries: Vec<String>,
    #[serde(default)]
    pub states: Vec<String>,
    #[serde(default)]
    pub cities: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub cm: String,
    #[serde(default)]
    pub tui: TuiConfig,
    #[serde(default)]
    pub locations: LocationsConfig,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Technology {
    AI,
    Android,
    Clojure,
    Cpp,
    Dart,
    DotNet,
    Elixir,
    Flutter,
    Git,
    GitHub,
    GitLab,
    Golang,
    Java,
    JavaScript,
    NodeJS,
    Perl,
    PHP,
    Postgres,
    Python,
    Raku,
    Ruby,
    Rust,
    Scala,
    TypeScript,
    Zig,
    Web3,
}

impl Technology {
    pub const ALL: &'static [Self] = &[
        Self::AI,
        Self::Android,
        Self::Clojure,
        Self::Cpp,
        Self::Dart,
        Self::DotNet,
        Self::Elixir,
        Self::Flutter,
        Self::Git,
        Self::GitHub,
        Self::GitLab,
        Self::Golang,
        Self::Java,
        Self::JavaScript,
        Self::NodeJS,
        Self::Perl,
        Self::PHP,
        Self::Postgres,
        Self::Python,
        Self::Raku,
        Self::Ruby,
        Self::Rust,
        Self::Scala,
        Self::TypeScript,
        Self::Zig,
        Self::Web3,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AI => "AI",
            Self::Android => "Android",
            Self::Clojure => "Clojure",
            Self::Cpp => "Cpp",
            Self::Dart => "Dart",
            Self::DotNet => "DotNet",
            Self::Elixir => "Elixir",
            Self::Flutter => "Flutter",
            Self::Git => "Git",
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Golang => "Golang",
            Self::Java => "Java",
            Self::JavaScript => "JavaScript",
            Self::NodeJS => "NodeJS",
            Self::Perl => "Perl",
            Self::PHP => "PHP",
            Self::Postgres => "Postgres",
            Self::Python => "Python",
            Self::Raku => "Raku",
            Self::Ruby => "Ruby",
            Self::Rust => "Rust",
            Self::Scala => "Scala",
            Self::TypeScript => "TypeScript",
            Self::Zig => "Zig",
            Self::Web3 => "Web3",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relationship {
    Client,
    Family,
    Friend,
    Hosting,
    Organizer,
    Speaker,
    Sponsor,
    Student,
}

impl Relationship {
    pub const ALL: &'static [Self] = &[
        Self::Client,
        Self::Family,
        Self::Friend,
        Self::Hosting,
        Self::Organizer,
        Self::Speaker,
        Self::Sponsor,
        Self::Student,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Client => "Client",
            Self::Family => "Family",
            Self::Friend => "Friend",
            Self::Hosting => "Hosting",
            Self::Organizer => "Organizer",
            Self::Speaker => "Speaker",
            Self::Sponsor => "Sponsor",
            Self::Student => "Student",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Arabic,
    Chinese,
    Dutch,
    English,
    French,
    German,
    Hebrew,
    Hungarian,
    Italian,
    Japanese,
    Korean,
    Ladino,
    Persian,
    Polish,
    Portuguese,
    Spanish,
    Turkish,
}

impl Language {
    pub const ALL: &'static [Self] = &[
        Self::Arabic,
        Self::Chinese,
        Self::Dutch,
        Self::English,
        Self::French,
        Self::German,
        Self::Hebrew,
        Self::Hungarian,
        Self::Italian,
        Self::Japanese,
        Self::Korean,
        Self::Ladino,
        Self::Persian,
        Self::Polish,
        Self::Portuguese,
        Self::Spanish,
        Self::Turkish,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Arabic => "Arabic",
            Self::Chinese => "Chinese",
            Self::Dutch => "Dutch",
            Self::English => "English",
            Self::French => "French",
            Self::German => "German",
            Self::Hebrew => "Hebrew",
            Self::Hungarian => "Hungarian",
            Self::Italian => "Italian",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Ladino => "Ladino",
            Self::Persian => "Persian",
            Self::Polish => "Polish",
            Self::Portuguese => "Portuguese",
            Self::Spanish => "Spanish",
            Self::Turkish => "Turkish",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Active,
    Bad,
    Dormant,
    Scheduled,
    Waiting,
}

impl Status {
    pub const ALL: &'static [Self] = &[
        Self::Active,
        Self::Bad,
        Self::Dormant,
        Self::Scheduled,
        Self::Waiting,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Bad => "Bad",
            Self::Dormant => "Dormant",
            Self::Scheduled => "Scheduled",
            Self::Waiting => "Waiting",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Conference,
    Course,
    Email,
    Facebook,
    LinkedIn,
    Meeting,
    Meetup,
    Other,
    Phone,
    Teams,
    Telegram,
    Twitter,
    Zoom,
    WhatsApp,
}

impl Channel {
    pub const ALL: &'static [Self] = &[
        Self::Conference,
        Self::Course,
        Self::Email,
        Self::Facebook,
        Self::LinkedIn,
        Self::Meeting,
        Self::Meetup,
        Self::Other,
        Self::Phone,
        Self::Teams,
        Self::Telegram,
        Self::Twitter,
        Self::Zoom,
        Self::WhatsApp,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Conference => "Conference",
            Self::Course => "Course",
            Self::Email => "Email",
            Self::Facebook => "Facebook",
            Self::LinkedIn => "LinkedIn",
            Self::Meeting => "Meeting",
            Self::Meetup => "Meetup",
            Self::Other => "Other",
            Self::Phone => "Phone",
            Self::Teams => "Teams",
            Self::Telegram => "Telegram",
            Self::Twitter => "Twitter",
            Self::Zoom => "Zoom",
            Self::WhatsApp => "WhatsApp",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub name: String,
    pub home: Option<String>,
    pub linkedin: String,
    pub title: Option<String>,
    pub company: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub github: Option<String>,
    pub gitlab: Option<String>,
    pub crates: Option<String>,
    pub comment: Option<String>,
    pub technologies: Vec<Technology>,
    #[serde(default = "get_default_languages")]
    pub languages: Vec<Language>,
    pub relationships: Option<Vec<Relationship>>,
    pub events: Vec<Event>,
    pub status: Status,
    #[serde(default = "get_default_todo")]
    pub todo: Vec<Todo>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Meetup {
    pub date: String,
    pub group: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Company {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub name: String,
    pub url: String,
    pub address: Option<String>,
    pub comments: Option<String>,
    pub meetups: Vec<Meetup>,
}

fn get_empty_string() -> String {
    String::new()
}

fn get_default_languages() -> Vec<Language> {
    vec![]
}

fn get_default_todo() -> Vec<Todo> {
    vec![]
}

pub fn slugify_person_filename(name: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in name.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() {
            slug.push(lower);
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        String::new()
    } else {
        format!("{slug}.yaml")
    }
}

pub fn validate_person_filename(filename: &str) -> anyhow::Result<()> {
    if filename == "skeleton.yaml" {
        return Err(anyhow::anyhow!("Filename cannot be 'skeleton.yaml'"));
    }
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$")?;
    if !re.is_match(filename) {
        return Err(anyhow::anyhow!(
            "Invalid filename '{filename}': must match ^[a-z-]+\\.yaml$"
        ));
    }
    Ok(())
}

pub fn collect_missing_how_warnings(people: &[Person]) -> Vec<String> {
    let mut sorted_people: Vec<&Person> = people.iter().collect();
    sorted_people.sort_by(|a, b| a.filename.cmp(&b.filename));

    let mut warnings = Vec::new();
    for person in sorted_people {
        for event in &person.events {
            if event.how.is_none() {
                warnings.push(format!(
                    "WARNING: missing 'how' in event ({}) for '{}' ({}): {}",
                    event.date, person.name, person.filename, event.text
                ));
            }
        }
        for todo in &person.todo {
            if todo.how.is_none() {
                warnings.push(format!(
                    "WARNING: missing 'how' in todo ({}) for '{}' ({}): {}",
                    todo.date, person.name, person.filename, todo.text
                ));
            }
        }
    }
    warnings
}

pub fn validate_person_locations(
    person: &Person,
    locations: &LocationsConfig,
) -> anyhow::Result<()> {
    let country = person
        .country
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("Country is required in '{}'", person.filename))?;
    if !locations.countries.iter().any(|c| c == country) {
        return Err(anyhow::anyhow!(
            "Invalid country '{}' in '{}' (not listed in [locations].countries)",
            country,
            person.filename
        ));
    }
    if let Some(state) = person.state.as_deref() {
        if !locations.states.iter().any(|s| s == state) {
            return Err(anyhow::anyhow!(
                "Invalid state '{}' in '{}' (not listed in [locations].states)",
                state,
                person.filename
            ));
        }
    }
    if let Some(city) = person.city.as_deref() {
        if !locations.cities.iter().any(|c| c == city) {
            return Err(anyhow::anyhow!(
                "Invalid city '{}' in '{}' (not listed in [locations].cities)",
                city,
                person.filename
            ));
        }
    }
    Ok(())
}

pub fn validate_person_dates_and_order(person: &Person, today: NaiveDate) -> anyhow::Result<()> {
    let mut prev_event_date: Option<NaiveDate> = None;
    for event in &person.events {
        let date = NaiveDate::parse_from_str(&event.date, "%Y.%m.%d").map_err(|err| {
            anyhow::anyhow!(
                "Invalid event date '{}' in '{}' (expected YYYY.MM.DD): {err}",
                event.date,
                person.filename
            )
        })?;
        if date > today {
            return Err(anyhow::anyhow!(
                "Event date '{}' cannot be in the future (today is {}) in '{}'",
                event.date,
                today.format("%Y.%m.%d"),
                person.filename
            ));
        }
        if let Some(prev) = prev_event_date {
            if date < prev {
                return Err(anyhow::anyhow!(
                    "Events are not sorted by date ascending in '{}': '{}' comes after '{}'",
                    person.filename,
                    event.date,
                    prev.format("%Y.%m.%d")
                ));
            }
        }
        prev_event_date = Some(date);
    }

    let mut prev_todo_date: Option<NaiveDate> = None;
    for todo in &person.todo {
        let date = NaiveDate::parse_from_str(&todo.date, "%Y.%m.%d").map_err(|err| {
            anyhow::anyhow!(
                "Invalid todo date '{}' in '{}' (expected YYYY.MM.DD): {err}",
                todo.date,
                person.filename
            )
        })?;
        if let Some(prev) = prev_todo_date {
            if date < prev {
                return Err(anyhow::anyhow!(
                    "Todo items are not sorted by date ascending in '{}': '{}' comes after '{}'",
                    person.filename,
                    todo.date,
                    prev.format("%Y.%m.%d")
                ));
            }
        }
        prev_todo_date = Some(date);
    }

    Ok(())
}

pub fn validate_person(
    person: &Person,
    today: NaiveDate,
    locations: &LocationsConfig,
) -> anyhow::Result<()> {
    if person.name.trim().is_empty() {
        return Err(anyhow::anyhow!("Person name cannot be empty"));
    }
    if person.country.is_none() {
        return Err(anyhow::anyhow!("Country is required"));
    }
    if person.linkedin.trim().is_empty() {
        return Err(anyhow::anyhow!("LinkedIn field cannot be empty"));
    }
    validate_person_locations(person, locations)?;
    validate_person_dates_and_order(person, today)?;
    Ok(())
}

const NULLABLE_PERSON_KEYS: &[&str] = &[
    "home",
    "title",
    "company",
    "city",
    "state",
    "country",
    "github",
    "gitlab",
    "crates",
    "comment",
    "relationships",
];

const LIST_PERSON_KEYS: &[&str] = &[
    "technologies",
    "languages",
    "relationships",
    "events",
    "todo",
];

pub fn serialize_person_yaml(person: &Person) -> anyhow::Result<String> {
    let raw = serde_yml::to_string(person)?;
    let mut current_top_key = "";
    let mut out = String::with_capacity(raw.len() + 64);

    for line in raw.lines() {
        if line.is_empty() {
            out.push('\n');
            continue;
        }
        let is_top_level = !line.starts_with(' ') && !line.starts_with('-');
        if is_top_level {
            current_top_key = line.split(':').next().unwrap_or("");
            if let Some(key) = line.strip_suffix(": null") {
                if NULLABLE_PERSON_KEYS.contains(&key) {
                    out.push_str(key);
                    out.push_str(":\n");
                    continue;
                }
            }
            out.push_str(line);
            out.push('\n');
            continue;
        }

        if LIST_PERSON_KEYS.contains(&current_top_key) {
            out.push_str("  ");
        }
        if matches!(current_top_key, "events" | "todo") {
            if let Some(prefix) = line.strip_suffix("how: null") {
                if prefix.chars().all(|c| c == ' ' || c == '-') {
                    out.push_str(prefix);
                    out.push_str("how:\n");
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }

    Ok(out)
}

pub fn save_person(
    person: &Person,
    today: NaiveDate,
    locations: &LocationsConfig,
) -> anyhow::Result<()> {
    validate_person(person, today, locations)?;
    let path = Path::new(&person.filename);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file path '{}'", person.filename))?;
    validate_person_filename(file_name)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let yaml = serialize_person_yaml(person)?;
    std::fs::write(path, yaml)?;
    Ok(())
}

pub fn read_people(path: &str) -> anyhow::Result<Vec<Person>> {
    let mut people = vec![];
    let path = std::path::PathBuf::from(path).join("people");
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$")?;
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let path_str = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid path"))?;
        if path_str.ends_with("skeleton.yaml") || path_str.ends_with(".swp") {
            continue;
        }
        if !path_str.ends_with(".yaml") {
            return Err(anyhow::anyhow!("Invalid file extension {:?}", path));
        }
        if !re.is_match(
            entry
                .file_name()
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid file name"))?,
        ) {
            return Err(anyhow::anyhow!("Invalid file name {:?}", path));
        }

        let content = std::fs::read_to_string(&path)?;
        let mut person: Person =
            serde_yml::from_str(&content).map_err(|err| anyhow::anyhow!("in {path:?} {err}"))?;
        person.filename = path_str.to_string();
        if person.country.is_none() {
            return Err(anyhow::anyhow!("Missing country for file name {:?}", path));
        }
        people.push(person);
    }

    Ok(people)
}

pub fn read_companies(path: &str) -> Vec<Company> {
    let mut companies = vec![];
    let path = std::path::PathBuf::from(path).join("companies");
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$").unwrap();
    std::fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_file())
        .for_each(|entry| {
            // TODO verify that we have actual values in the name and other fields and not just the field.
            let path = entry.path();
            let path = path.to_str().unwrap();
            if path.ends_with("skeleton.yaml") {
                return;
            }
            if path.ends_with(".swp") {
                return;
            }
            if !path.ends_with(".yaml") {
                panic!("Invalid file extension {:?}", path);
            }
            if !re.is_match(entry.file_name().to_str().unwrap()) {
                panic!("Invalid file name {:?}", path);
            }

            let content = std::fs::read_to_string(entry.path()).unwrap();
            // println!("file: {}", content);
            let mut company: Company = serde_yml::from_str(&content)
                .unwrap_or_else(|err| panic!("{err}: Could not read {:?}", entry.path()));
            company.filename = entry.path().to_str().unwrap().to_string();
            companies.push(company);
        });

    companies
}
