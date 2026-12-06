use std::path::Path;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

pub mod cli;
pub mod events;
pub mod tui;
#[path = "tui-companies.rs"]
pub mod tui_companies;
#[path = "tui-company.rs"]
pub mod tui_company;
#[path = "tui-config.rs"]
pub mod tui_config;
#[path = "tui-events.rs"]
pub mod tui_events;
#[path = "tui-google.rs"]
pub mod tui_google;
#[path = "tui-meetups.rs"]
pub mod tui_meetups;
#[path = "tui-people.rs"]
pub mod tui_people;
#[path = "tui-person.rs"]
pub mod tui_person;
#[path = "tui-todo.rs"]
pub mod tui_todo;

pub const DEFAULT_TUI_PAGE_SIZE: usize = 20;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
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

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct LocationsConfig {
    #[serde(default)]
    pub countries: Vec<String>,
    #[serde(default)]
    pub states: Vec<String>,
    #[serde(default)]
    pub cities: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct PeopleConfig {
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub technologies: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RootConfig {
    pub cm: String,
    #[serde(default)]
    pub google_contacts: Option<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub tui: TuiConfig,
    #[serde(default)]
    pub locations: LocationsConfig,
    #[serde(default)]
    pub people: PeopleConfig,
}

/// Loads `<cm>/config.toml`. Returns `Config::default()` if the file does not exist.
pub fn read_app_config(cm_path: &str) -> anyhow::Result<Config> {
    let path = Path::new(cm_path).join("config.toml");
    if !path.exists() {
        return Ok(Config::default());
    }
    let content = std::fs::read_to_string(&path)?;
    let config: Config = toml::from_str(&content)
        .map_err(|e| anyhow::anyhow!("Invalid '{}': {e}", path.display()))?;
    Ok(config)
}

/// Saves `<cm>/config.toml` atomically using pretty-printed TOML.
pub fn save_app_config(cm_path: &Path, config: &Config) -> anyhow::Result<()> {
    if config.tui.page_size < 1 {
        anyhow::bail!("tui.page_size must be at least 1");
    }
    std::fs::create_dir_all(cm_path)?;
    let path = cm_path.join("config.toml");
    let toml_str = toml::to_string_pretty(config)?;
    let tmp_path = cm_path.join(".config.toml.tmp");
    std::fs::write(&tmp_path, toml_str)?;
    std::fs::rename(&tmp_path, &path)?;
    Ok(())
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
    pub how: Channel,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
    pub how: Channel,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub name: String,
    pub birthday: Option<String>,
    pub home: Option<String>,
    pub linkedin: Option<String>,
    pub title: Option<String>,
    pub company: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub github: Option<String>,
    pub gitlab: Option<String>,
    pub crates: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facebook: Option<String>,
    pub comment: Option<String>,
    pub technologies: Vec<String>,
    #[serde(default = "get_default_languages")]
    pub languages: Vec<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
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

fn get_default_languages() -> Vec<String> {
    vec![]
}

fn get_default_todo() -> Vec<Todo> {
    vec![]
}

fn slugify_filename(name: &str, allow_digits: bool) -> String {
    let ascii_name = deunicode::deunicode(name);
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in ascii_name.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || (allow_digits && lower.is_ascii_digit()) {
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

pub fn slugify_person_filename(name: &str) -> String {
    slugify_filename(name, false)
}

pub fn slugify_company_filename(name: &str) -> String {
    slugify_filename(name, true)
}

const YAML_FILENAME_PATTERN: &str = r"^[a-z-]+\.yaml$";
const COMPANY_FILENAME_PATTERN: &str = r"^[a-z0-9-]+\.yaml$";

fn validate_filename(filename: &str, pattern: &str, pattern_display: &str) -> anyhow::Result<()> {
    if filename == "skeleton.yaml" {
        return Err(anyhow::anyhow!("Filename cannot be 'skeleton.yaml'"));
    }
    let re = regex::Regex::new(pattern)?;
    if !re.is_match(filename) {
        return Err(anyhow::anyhow!(
            "Invalid filename '{filename}': must match {pattern_display}"
        ));
    }
    Ok(())
}

pub fn validate_person_filename(filename: &str) -> anyhow::Result<()> {
    validate_filename(filename, YAML_FILENAME_PATTERN, r"^[a-z-]+\.yaml$")
}

pub fn validate_company_filename(filename: &str) -> anyhow::Result<()> {
    validate_filename(filename, COMPANY_FILENAME_PATTERN, r"^[a-z0-9-]+\.yaml$")
}

pub fn collect_missing_how_warnings(_people: &[Person]) -> Vec<String> {
    Vec::new()
}

pub fn collect_free_text_company_warnings(people: &[Person], companies: &[Company]) -> Vec<String> {
    let known: std::collections::HashSet<String> = companies.iter().map(company_filename).collect();
    let mut warnings = Vec::new();
    for person in people {
        if let Some(company) = person.company.as_deref() {
            let trimmed = company.trim();
            if !trimmed.is_empty()
                && !known.contains(trimmed)
                && !companies.iter().any(|c| c.filename == trimmed)
            {
                warnings.push(format!(
                    "WARNING: free-text company '{trimmed}' for '{}' ({})",
                    person.name, person.filename
                ));
            }
        }
    }
    warnings
}

fn validate_in_list(
    value: &str,
    allowed: &[String],
    field: &str,
    config_key: &str,
    filename: &str,
) -> anyhow::Result<()> {
    if !allowed.iter().any(|item| item == value) {
        return Err(anyhow::anyhow!(
            "Invalid {field} '{value}' in '{filename}' (not listed in {config_key})"
        ));
    }
    Ok(())
}

fn validate_all_in_list(
    values: &[String],
    allowed: &[String],
    field: &str,
    config_key: &str,
    filename: &str,
) -> anyhow::Result<()> {
    for value in values {
        validate_in_list(value, allowed, field, config_key, filename)?;
    }
    Ok(())
}

pub fn validate_person_locations(
    person: &Person,
    locations: &LocationsConfig,
) -> anyhow::Result<()> {
    let country = person
        .country
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("Country is required in '{}'", person.filename))?;
    validate_in_list(
        country,
        &locations.countries,
        "country",
        "[locations].countries",
        &person.filename,
    )?;
    if let Some(state) = person.state.as_deref() {
        validate_in_list(
            state,
            &locations.states,
            "state",
            "[locations].states",
            &person.filename,
        )?;
    }
    if let Some(city) = person.city.as_deref() {
        validate_in_list(
            city,
            &locations.cities,
            "city",
            "[locations].cities",
            &person.filename,
        )?;
    }
    Ok(())
}

pub fn validate_person_languages(
    person: &Person,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    validate_all_in_list(
        &person.languages,
        &people_config.languages,
        "language",
        "[people].languages",
        &person.filename,
    )
}

pub fn validate_person_technologies(
    person: &Person,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    validate_all_in_list(
        &person.technologies,
        &people_config.technologies,
        "technology",
        "[people].technologies",
        &person.filename,
    )
}

fn validate_date_sequence<'a>(
    dates: impl IntoIterator<Item = &'a str>,
    item_label: &str,
    list_label: &str,
    filename: &str,
    max_date: Option<NaiveDate>,
) -> anyhow::Result<()> {
    let mut prev_date: Option<NaiveDate> = None;
    for raw_date in dates {
        let date = NaiveDate::parse_from_str(raw_date, "%Y.%m.%d").map_err(|err| {
            anyhow::anyhow!(
                "Invalid {item_label} date '{raw_date}' in '{filename}' (expected YYYY.MM.DD): {err}"
            )
        })?;
        if let Some(max) = max_date {
            if date > max {
                return Err(anyhow::anyhow!(
                    "Event date '{}' cannot be in the future (today is {}) in '{}'",
                    raw_date,
                    max.format("%Y.%m.%d"),
                    filename
                ));
            }
        }
        if let Some(prev) = prev_date {
            if date < prev {
                return Err(anyhow::anyhow!(
                    "{list_label} are not sorted by date ascending in '{filename}': '{raw_date}' comes after '{}'",
                    prev.format("%Y.%m.%d")
                ));
            }
        }
        prev_date = Some(date);
    }
    Ok(())
}

pub fn validate_person_dates_and_order(person: &Person, today: NaiveDate) -> anyhow::Result<()> {
    validate_date_sequence(
        person.events.iter().map(|e| e.date.as_str()),
        "event",
        "Events",
        &person.filename,
        Some(today),
    )?;
    validate_date_sequence(
        person.todo.iter().map(|t| t.date.as_str()),
        "todo",
        "Todo items",
        &person.filename,
        None,
    )?;
    Ok(())
}

fn parse_birthday_parts(birthday: &str) -> Option<(Option<i32>, u32, u32)> {
    let bytes = birthday.as_bytes();
    if bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        let parsed = NaiveDate::parse_from_str(birthday, "%Y-%m-%d").ok()?;
        Some((Some(parsed.year()), parsed.month(), parsed.day()))
    } else if bytes.len() == 5
        && bytes[2] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 2 || b.is_ascii_digit())
    {
        let parsed = NaiveDate::parse_from_str(&format!("2000-{birthday}"), "%Y-%m-%d").ok()?;
        Some((None, parsed.month(), parsed.day()))
    } else {
        None
    }
}

pub fn validate_person_birthday(person: &Person) -> anyhow::Result<()> {
    if let Some(birthday) = person.birthday.as_deref() {
        if parse_birthday_parts(birthday).is_none() {
            return Err(anyhow::anyhow!(
                "Invalid birthday '{birthday}' in '{}': expected YYYY-MM-DD or MM-DD",
                person.filename
            ));
        }
    }
    Ok(())
}

pub fn validate_person_facebook(person: &Person) -> anyhow::Result<()> {
    if let Some(facebook) = person.facebook.as_deref() {
        let re = regex::Regex::new(r"^https://www\.facebook\.com/[a-zA-Z0-9.]+$")
            .expect("valid facebook regex");
        if !re.is_match(facebook) {
            return Err(anyhow::anyhow!(
                "Invalid facebook URL '{facebook}' in '{}': expected https://www.facebook.com/<username>",
                person.filename
            ));
        }
    }
    Ok(())
}

/// Returns the next occurrence of `birthday` (`YYYY-MM-DD` or `MM-DD`) on or after `today`,
/// formatted as `YYYY.MM.DD` to match `Todo::date`, along with the age the person turns if the birth year is known.
pub fn next_birthday_info(birthday: &str, today: NaiveDate) -> Option<(String, Option<i32>)> {
    let (birth_year, month, day) = parse_birthday_parts(birthday)?;
    let year = today.year();
    let this_year = NaiveDate::from_ymd_opt(year, month, day)
        .or_else(|| NaiveDate::from_ymd_opt(year, 2, 28))?;
    let next = if this_year >= today {
        this_year
    } else {
        NaiveDate::from_ymd_opt(year + 1, month, day)
            .or_else(|| NaiveDate::from_ymd_opt(year + 1, 2, 28))?
    };
    let turning_age = birth_year.map(|by| next.year() - by);
    Some((next.format("%Y.%m.%d").to_string(), turning_age))
}

/// Formats the task label for an upcoming birthday row.
pub fn format_birthday_task(turning_age: Option<i32>) -> String {
    match turning_age {
        Some(age) if age > 0 => format!("Birthday (turning {age})"),
        _ => "Birthday".to_string(),
    }
}

/// Returns the next occurrence of `birthday` (`YYYY-MM-DD`) on or after `today`,
/// formatted as `YYYY.MM.DD` to match `Todo::date`.
pub fn next_birthday_date(birthday: &str, today: NaiveDate) -> Option<String> {
    next_birthday_info(birthday, today).map(|(date, _)| date)
}

pub fn validate_person(
    person: &Person,
    today: NaiveDate,
    locations: &LocationsConfig,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    if person.name.trim().is_empty() {
        return Err(anyhow::anyhow!("Person name cannot be empty"));
    }
    if person.country.is_none() {
        return Err(anyhow::anyhow!("Country is required"));
    }
    validate_person_birthday(person)?;
    validate_person_facebook(person)?;
    validate_person_locations(person, locations)?;
    validate_person_languages(person, people_config)?;
    validate_person_technologies(person, people_config)?;
    validate_person_dates_and_order(person, today)?;
    Ok(())
}

const NULLABLE_PERSON_KEYS: &[&str] = &[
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
        out.push_str(line);
        out.push('\n');
    }

    Ok(out)
}

pub fn save_person(
    person: &Person,
    today: NaiveDate,
    locations: &LocationsConfig,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    validate_person(person, today, locations, people_config)?;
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

pub fn company_filename(company: &Company) -> String {
    Path::new(&company.filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&company.filename)
        .to_string()
}

pub fn find_company<'a>(company_val: &str, companies: &'a [Company]) -> Option<&'a Company> {
    companies
        .iter()
        .find(|c| company_filename(c) == company_val || c.filename == company_val)
}

pub fn is_company_mapped(company_val: &str, companies: &[Company]) -> bool {
    find_company(company_val, companies).is_some()
}

pub fn company_display_name(company_val: &str, companies: &[Company]) -> String {
    find_company(company_val, companies)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| company_val.to_string())
}

pub fn validate_company(company: &Company) -> anyhow::Result<()> {
    if company.name.trim().is_empty() {
        anyhow::bail!("Company name cannot be empty");
    }
    if company.url.trim().is_empty() {
        anyhow::bail!("Company url cannot be empty");
    }
    for (idx, meetup) in company.meetups.iter().enumerate() {
        if meetup.date.trim().is_empty() {
            anyhow::bail!("Meetup #{} date cannot be empty", idx + 1);
        }
        if meetup.group.trim().is_empty() {
            anyhow::bail!("Meetup #{} group cannot be empty", idx + 1);
        }
    }
    Ok(())
}

pub fn save_company(company: &Company) -> anyhow::Result<()> {
    validate_company(company)?;
    let path = Path::new(&company.filename);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file path '{}'", company.filename))?;
    validate_company_filename(file_name)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let yaml = serde_yml::to_string(company)?;
    std::fs::write(path, yaml)?;
    Ok(())
}

fn read_yaml_dir<T: serde::de::DeserializeOwned>(
    base_path: &str,
    subdir: &str,
    filename_pattern: &str,
) -> anyhow::Result<Vec<(String, T)>> {
    let mut items = vec![];
    let dir_path = Path::new(base_path).join(subdir);
    let re = regex::Regex::new(filename_pattern)?;
    for entry in std::fs::read_dir(dir_path)? {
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
        let file_name = entry
            .file_name()
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid file name"))?
            .to_string();
        if !re.is_match(&file_name) {
            return Err(anyhow::anyhow!("Invalid file name {:?}", path));
        }
        let content = std::fs::read_to_string(&path)?;
        let item: T =
            serde_yml::from_str(&content).map_err(|err| anyhow::anyhow!("in {path:?} {err}"))?;
        items.push((path_str.to_string(), item));
    }
    Ok(items)
}

pub fn read_people(path: &str) -> anyhow::Result<Vec<Person>> {
    read_yaml_dir::<Person>(path, "people", YAML_FILENAME_PATTERN)?
        .into_iter()
        .map(|(filename, mut person)| {
            person.filename = filename;
            if person.country.is_none() {
                return Err(anyhow::anyhow!(
                    "Missing country for file name {:?}",
                    Path::new(&person.filename)
                ));
            }
            Ok(person)
        })
        .collect()
}

pub fn read_companies(path: &str) -> Vec<Company> {
    read_yaml_dir::<Company>(path, "companies", COMPANY_FILENAME_PATTERN)
        .unwrap_or_else(|err| panic!("{err}"))
        .into_iter()
        .map(|(filename, mut company)| {
            company.filename = filename;
            company
        })
        .collect()
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct GoogleContact {
    #[serde(rename = "First Name", default)]
    pub first_name: String,
    #[serde(rename = "Middle Name", default)]
    pub middle_name: String,
    #[serde(rename = "Last Name", default)]
    pub last_name: String,
    #[serde(rename = "Phonetic First Name", default)]
    pub phonetic_first_name: String,
    #[serde(rename = "Phonetic Middle Name", default)]
    pub phonetic_middle_name: String,
    #[serde(rename = "Phonetic Last Name", default)]
    pub phonetic_last_name: String,
    #[serde(rename = "Name Prefix", default)]
    pub name_prefix: String,
    #[serde(rename = "Name Suffix", default)]
    pub name_suffix: String,
    #[serde(rename = "Nickname", default)]
    pub nickname: String,
    #[serde(rename = "File As", default)]
    pub file_as: String,
    #[serde(rename = "Organization Name", default)]
    pub organization_name: String,
    #[serde(rename = "Organization Title", default)]
    pub organization_title: String,
    #[serde(rename = "Organization Department", default)]
    pub organization_department: String,
    #[serde(rename = "Birthday", default)]
    pub birthday: String,
    #[serde(rename = "Notes", default)]
    pub notes: String,
    #[serde(rename = "Photo", default)]
    pub photo: String,
    #[serde(rename = "Labels", default)]
    pub labels: String,
    #[serde(rename = "E-mail 1 - Label", default)]
    pub email_1_label: String,
    #[serde(rename = "E-mail 1 - Value", default)]
    pub email_1_value: String,
    #[serde(rename = "E-mail 2 - Label", default)]
    pub email_2_label: String,
    #[serde(rename = "E-mail 2 - Value", default)]
    pub email_2_value: String,
    #[serde(rename = "E-mail 3 - Label", default)]
    pub email_3_label: String,
    #[serde(rename = "E-mail 3 - Value", default)]
    pub email_3_value: String,
    #[serde(rename = "E-mail 4 - Label", default)]
    pub email_4_label: String,
    #[serde(rename = "E-mail 4 - Value", default)]
    pub email_4_value: String,
    #[serde(rename = "Phone 1 - Label", default)]
    pub phone_1_label: String,
    #[serde(rename = "Phone 1 - Value", default)]
    pub phone_1_value: String,
    #[serde(rename = "Phone 2 - Label", default)]
    pub phone_2_label: String,
    #[serde(rename = "Phone 2 - Value", default)]
    pub phone_2_value: String,
    #[serde(rename = "Phone 3 - Label", default)]
    pub phone_3_label: String,
    #[serde(rename = "Phone 3 - Value", default)]
    pub phone_3_value: String,
    #[serde(rename = "Phone 4 - Label", default)]
    pub phone_4_label: String,
    #[serde(rename = "Phone 4 - Value", default)]
    pub phone_4_value: String,
    #[serde(rename = "Phone 5 - Label", default)]
    pub phone_5_label: String,
    #[serde(rename = "Phone 5 - Value", default)]
    pub phone_5_value: String,
    #[serde(rename = "Address 1 - Label", default)]
    pub address_1_label: String,
    #[serde(rename = "Address 1 - Formatted", default)]
    pub address_1_formatted: String,
    #[serde(rename = "Address 1 - Street", default)]
    pub address_1_street: String,
    #[serde(rename = "Address 1 - City", default)]
    pub address_1_city: String,
    #[serde(rename = "Address 1 - PO Box", default)]
    pub address_1_po_box: String,
    #[serde(rename = "Address 1 - Region", default)]
    pub address_1_region: String,
    #[serde(rename = "Address 1 - Postal Code", default)]
    pub address_1_postal_code: String,
    #[serde(rename = "Address 1 - Country", default)]
    pub address_1_country: String,
    #[serde(rename = "Address 1 - Extended Address", default)]
    pub address_1_extended_address: String,
    #[serde(rename = "Address 2 - Label", default)]
    pub address_2_label: String,
    #[serde(rename = "Address 2 - Formatted", default)]
    pub address_2_formatted: String,
    #[serde(rename = "Address 2 - Street", default)]
    pub address_2_street: String,
    #[serde(rename = "Address 2 - City", default)]
    pub address_2_city: String,
    #[serde(rename = "Address 2 - PO Box", default)]
    pub address_2_po_box: String,
    #[serde(rename = "Address 2 - Region", default)]
    pub address_2_region: String,
    #[serde(rename = "Address 2 - Postal Code", default)]
    pub address_2_postal_code: String,
    #[serde(rename = "Address 2 - Country", default)]
    pub address_2_country: String,
    #[serde(rename = "Address 2 - Extended Address", default)]
    pub address_2_extended_address: String,
    #[serde(rename = "Relation 1 - Label", default)]
    pub relation_1_label: String,
    #[serde(rename = "Relation 1 - Value", default)]
    pub relation_1_value: String,
    #[serde(rename = "Website 1 - Label", default)]
    pub website_1_label: String,
    #[serde(rename = "Website 1 - Value", default)]
    pub website_1_value: String,
    #[serde(rename = "Event 1 - Label", default)]
    pub event_1_label: String,
    #[serde(rename = "Event 1 - Value", default)]
    pub event_1_value: String,
    #[serde(rename = "Custom Field 1 - Label", default)]
    pub custom_field_1_label: String,
    #[serde(rename = "Custom Field 1 - Value", default)]
    pub custom_field_1_value: String,
}

impl GoogleContact {
    /// Returns the contact's full display name, or `"(Unnamed Contact)"` if all name parts are empty.
    pub fn display_name(&self) -> String {
        let parts: Vec<&str> = [
            self.name_prefix.trim(),
            self.first_name.trim(),
            self.middle_name.trim(),
            self.last_name.trim(),
            self.name_suffix.trim(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
        if parts.is_empty() {
            if !self.nickname.trim().is_empty() {
                self.nickname.trim().to_string()
            } else if !self.organization_name.trim().is_empty() {
                self.organization_name.trim().to_string()
            } else {
                "(Unnamed Contact)".to_string()
            }
        } else {
            parts.join(" ")
        }
    }

    /// Returns all non-empty `(label, value)` pairs for read-only display.
    pub fn non_empty_fields(&self) -> Vec<(String, String)> {
        let mut fields = Vec::new();
        let push_simple = |fields: &mut Vec<(String, String)>, label: &str, val: &str| {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                fields.push((label.to_string(), trimmed.to_string()));
            }
        };
        let push_pair = |fields: &mut Vec<(String, String)>, base: &str, lbl: &str, val: &str| {
            let v = val.trim();
            let l = lbl.trim();
            if !v.is_empty() {
                let key = if l.is_empty() {
                    base.to_string()
                } else {
                    format!("{base} ({l})")
                };
                fields.push((key, v.to_string()));
            }
        };

        push_simple(&mut fields, "First Name", &self.first_name);
        push_simple(&mut fields, "Middle Name", &self.middle_name);
        push_simple(&mut fields, "Last Name", &self.last_name);
        push_simple(
            &mut fields,
            "Phonetic First Name",
            &self.phonetic_first_name,
        );
        push_simple(
            &mut fields,
            "Phonetic Middle Name",
            &self.phonetic_middle_name,
        );
        push_simple(&mut fields, "Phonetic Last Name", &self.phonetic_last_name);
        push_simple(&mut fields, "Name Prefix", &self.name_prefix);
        push_simple(&mut fields, "Name Suffix", &self.name_suffix);
        push_simple(&mut fields, "Nickname", &self.nickname);
        push_simple(&mut fields, "File As", &self.file_as);
        push_simple(&mut fields, "Organization", &self.organization_name);
        push_simple(&mut fields, "Title", &self.organization_title);
        push_simple(&mut fields, "Department", &self.organization_department);
        push_simple(&mut fields, "Birthday", &self.birthday);
        push_simple(&mut fields, "Labels", &self.labels);

        for (i, (lbl, val)) in [
            (&self.email_1_label, &self.email_1_value),
            (&self.email_2_label, &self.email_2_value),
            (&self.email_3_label, &self.email_3_value),
            (&self.email_4_label, &self.email_4_value),
        ]
        .into_iter()
        .enumerate()
        {
            push_pair(&mut fields, &format!("E-mail {}", i + 1), lbl, val);
        }

        for (i, (lbl, val)) in [
            (&self.phone_1_label, &self.phone_1_value),
            (&self.phone_2_label, &self.phone_2_value),
            (&self.phone_3_label, &self.phone_3_value),
            (&self.phone_4_label, &self.phone_4_value),
            (&self.phone_5_label, &self.phone_5_value),
        ]
        .into_iter()
        .enumerate()
        {
            push_pair(&mut fields, &format!("Phone {}", i + 1), lbl, val);
        }

        let addresses = [
            (
                "Address 1",
                &self.address_1_label,
                &self.address_1_formatted,
                &self.address_1_street,
                &self.address_1_city,
                &self.address_1_po_box,
                &self.address_1_region,
                &self.address_1_postal_code,
                &self.address_1_country,
                &self.address_1_extended_address,
            ),
            (
                "Address 2",
                &self.address_2_label,
                &self.address_2_formatted,
                &self.address_2_street,
                &self.address_2_city,
                &self.address_2_po_box,
                &self.address_2_region,
                &self.address_2_postal_code,
                &self.address_2_country,
                &self.address_2_extended_address,
            ),
        ];
        for (base, lbl, formatted, street, city, po_box, region, postal, country, ext) in addresses
        {
            let value = if !formatted.trim().is_empty() {
                formatted.trim().to_string()
            } else {
                [street, ext, po_box, city, region, postal, country]
                    .into_iter()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            push_pair(&mut fields, base, lbl, &value);
        }

        push_pair(
            &mut fields,
            "Relation 1",
            &self.relation_1_label,
            &self.relation_1_value,
        );
        push_pair(
            &mut fields,
            "Website 1",
            &self.website_1_label,
            &self.website_1_value,
        );
        push_pair(
            &mut fields,
            "Event 1",
            &self.event_1_label,
            &self.event_1_value,
        );
        push_pair(
            &mut fields,
            "Custom Field 1",
            &self.custom_field_1_label,
            &self.custom_field_1_value,
        );
        push_simple(&mut fields, "Notes", &self.notes);
        push_simple(&mut fields, "Photo", &self.photo);

        fields
    }
}

/// Reads contacts from a Google Contacts CSV export in read-only mode.
pub fn read_google_contacts(path: &str) -> anyhow::Result<Vec<GoogleContact>> {
    let mut reader = csv::Reader::from_path(path)
        .map_err(|err| anyhow::anyhow!("Failed to open Google Contacts CSV '{path}': {err}"))?;
    let mut contacts = Vec::new();
    for result in reader.deserialize() {
        let contact: GoogleContact =
            result.map_err(|err| anyhow::anyhow!("Invalid Google Contacts CSV '{path}': {err}"))?;
        contacts.push(contact);
    }
    Ok(contacts)
}
