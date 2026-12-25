use std::path::Path;

use chrono::{Datelike, Days, Months, NaiveDate};
use serde::{Deserialize, Serialize};

pub mod cli;
#[path = "db-yaml.rs"]
pub mod db_yaml;
pub mod events;
pub mod google;
pub mod tui;

pub use db_yaml::{
    read_companies, read_items, read_people, save_company, save_item, save_person,
    serialize_person_yaml,
};
pub use google::{read_google_contacts, GoogleContact};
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
#[path = "tui-item.rs"]
pub mod tui_item;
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
    #[serde(default)]
    pub relationships: Vec<String>,
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(default)]
    pub statuses: Vec<String>,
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

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub date: String,
    pub how: String,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
    pub how: String,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus {
    Todo,
    Done,
    Skipped,
}

impl ItemStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Done => "done",
            Self::Skipped => "skipped",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Todo => "TODO",
            Self::Done => "DONE",
            Self::Skipped => "SKIPPED",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Recurrence {
    #[default]
    None,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Recurrence {
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Daily => "Daily",
            Self::Weekly => "Weekly",
            Self::Monthly => "Monthly",
            Self::Yearly => "Yearly",
        }
    }

    /// Computes the next occurrence date (`YYYY.MM.DD`) from `date_str` (`YYYY.MM.DD`),
    /// clamping month-end dates (e.g. Jan 31 -> Feb 28/29, Feb 29 -> Feb 28).
    pub fn next_date(self, date_str: &str) -> Option<String> {
        let date = NaiveDate::parse_from_str(date_str, "%Y.%m.%d").ok()?;
        let next = match self {
            Self::None => return None,
            Self::Daily => date.checked_add_days(Days::new(1))?,
            Self::Weekly => date.checked_add_days(Days::new(7))?,
            Self::Monthly => date.checked_add_months(Months::new(1))?,
            Self::Yearly => date.checked_add_months(Months::new(12))?,
        };
        Some(next.format("%Y.%m.%d").to_string())
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Item {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub date: String,
    pub how: String,
    pub text: String,
    pub status: ItemStatus,
    #[serde(default, skip_serializing_if = "Recurrence::is_none")]
    pub repeat: Recurrence,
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
    pub relationships: Option<Vec<String>>,
    pub events: Vec<Event>,
    pub status: String,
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

pub(crate) const YAML_FILENAME_PATTERN: &str = r"^[a-z-]+\.yaml$";
pub(crate) const COMPANY_FILENAME_PATTERN: &str = r"^[a-z0-9-]+\.yaml$";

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

pub fn validate_item_filename(filename: &str) -> anyhow::Result<()> {
    validate_filename(filename, COMPANY_FILENAME_PATTERN, r"^[a-z0-9-]+\.yaml$")
}

pub fn slugify_item_filename(date: &str, text: &str) -> String {
    let ascii_text = deunicode::deunicode(text);
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in ascii_text.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
            slug.push(lower);
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
        if slug.len() >= 50 {
            break;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    let slug_part = if slug.is_empty() { "item" } else { &slug };
    let date_prefix = date.trim().replace('.', "-");
    if date_prefix.is_empty() {
        format!("{slug_part}.yaml")
    } else {
        format!("{date_prefix}-{slug_part}.yaml")
    }
}

pub fn next_available_item_filename(cm_path: &Path, date: &str, text: &str) -> String {
    let base = slugify_item_filename(date, text);
    let items_dir = cm_path.join("items");
    let candidate = items_dir.join(&base);
    if !candidate.exists() {
        return candidate.to_string_lossy().to_string();
    }
    let stem = base.strip_suffix(".yaml").unwrap_or(&base);
    let mut suffix = 2usize;
    loop {
        let numbered = items_dir.join(format!("{stem}-{suffix}.yaml"));
        if !numbered.exists() {
            return numbered.to_string_lossy().to_string();
        }
        suffix += 1;
    }
}

pub fn validate_item(item: &Item, people_config: &PeopleConfig) -> anyhow::Result<()> {
    NaiveDate::parse_from_str(&item.date, "%Y.%m.%d").map_err(|err| {
        anyhow::anyhow!(
            "Invalid item date '{}' in '{}' (expected YYYY.MM.DD): {err}",
            item.date,
            item.filename
        )
    })?;
    validate_in_list(
        &item.how,
        &people_config.channels,
        "channel",
        "[people].channels",
        &item.filename,
    )?;
    if item.text.trim().is_empty() {
        anyhow::bail!("Item text cannot be empty in '{}'", item.filename);
    }
    Ok(())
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

pub fn validate_person_relationships(
    person: &Person,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    validate_all_in_list(
        person.relationships.as_deref().unwrap_or(&[]),
        &people_config.relationships,
        "relationship",
        "[people].relationships",
        &person.filename,
    )
}

pub fn validate_person_channels(
    person: &Person,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    let all_how: Vec<String> = person
        .todo
        .iter()
        .map(|t| t.how.clone())
        .chain(person.events.iter().map(|e| e.how.clone()))
        .collect();
    validate_all_in_list(
        &all_how,
        &people_config.channels,
        "channel",
        "[people].channels",
        &person.filename,
    )
}

pub fn validate_person_statuses(
    person: &Person,
    people_config: &PeopleConfig,
) -> anyhow::Result<()> {
    validate_all_in_list(
        std::slice::from_ref(&person.status),
        &people_config.statuses,
        "status",
        "[people].statuses",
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
    validate_person_relationships(person, people_config)?;
    validate_person_channels(person, people_config)?;
    validate_person_statuses(person, people_config)?;
    validate_person_dates_and_order(person, today)?;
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
