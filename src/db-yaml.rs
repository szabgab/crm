use std::fs;
use std::path::Path;

use chrono::NaiveDate;

use crate::events::{
    validate_event_filename, validate_organized_event, EventTasksConfig, OrganizedEvent,
};
use crate::{
    validate_company, validate_company_filename, validate_item, validate_item_filename,
    validate_person, validate_person_filename, Company, Item, LocationsConfig, PeopleConfig,
    Person, COMPANY_FILENAME_PATTERN, YAML_FILENAME_PATTERN,
};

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

const NULLABLE_EVENT_KEYS: &[&str] = &["date", "url", "permalink", "notes"];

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
        fs::create_dir_all(parent)?;
    }
    let yaml = serialize_person_yaml(person)?;
    fs::write(path, yaml)?;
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
        fs::create_dir_all(parent)?;
    }
    let yaml = serde_yml::to_string(company)?;
    fs::write(path, yaml)?;
    Ok(())
}

pub fn save_item(item: &Item, people_config: &PeopleConfig) -> anyhow::Result<()> {
    validate_item(item, people_config)?;
    let path = Path::new(&item.filename);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file path '{}'", item.filename))?;
    validate_item_filename(file_name)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let yaml = serde_yml::to_string(item)?;
    let tmp_path = path.with_extension("yaml.tmp");
    fs::write(&tmp_path, yaml)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn read_yaml_dir<T: serde::de::DeserializeOwned>(
    base_path: &str,
    subdir: &str,
    filename_pattern: &str,
) -> anyhow::Result<Vec<(String, T)>> {
    let mut items = vec![];
    let dir_path = Path::new(base_path).join(subdir);
    if !dir_path.exists() {
        return Ok(items);
    }
    let re = regex::Regex::new(filename_pattern)?;
    for entry in fs::read_dir(dir_path)? {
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
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if !re.is_match(&file_name) {
            return Err(anyhow::anyhow!("Invalid file name {:?}", path));
        }
        let content = fs::read_to_string(&path)?;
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

pub fn read_items(path: &str) -> anyhow::Result<Vec<Item>> {
    read_yaml_dir::<Item>(path, "items", COMPANY_FILENAME_PATTERN).map(|entries| {
        entries
            .into_iter()
            .map(|(filename, mut item)| {
                item.filename = filename;
                item
            })
            .collect()
    })
}

/// Reads all `<cm>/events/*.yaml` files. Returns an empty `Vec` if `<cm>/events/` does not exist.
pub fn read_organized_events(cm_path: &str) -> anyhow::Result<Vec<OrganizedEvent>> {
    let dir_path = Path::new(cm_path).join("events");
    if !dir_path.exists() {
        return Ok(Vec::new());
    }
    let mut events = Vec::new();
    let entries = fs::read_dir(&dir_path)?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let filename_str = path.to_string_lossy().to_string();
        if path.is_dir() {
            continue;
        }
        let Some(base) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if base == "skeleton.yaml" || base.ends_with(".swp") {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("yaml") {
            return Err(anyhow::anyhow!(
                "Invalid file extension for event file '{filename_str}': expected .yaml"
            ));
        }
        validate_event_filename(base)?;
        let content = fs::read_to_string(&path)?;
        let mut event: OrganizedEvent = serde_yml::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Invalid event file '{filename_str}': {e}"))?;
        event.filename = filename_str;
        events.push(event);
    }
    Ok(events)
}

fn format_event_yaml(event: &OrganizedEvent) -> anyhow::Result<String> {
    let raw = serde_yml::to_string(event)?;
    let mut out = String::new();
    for line in raw.lines() {
        if let Some((key, rest)) = line.split_once(':') {
            if !key.starts_with(' ')
                && !key.starts_with('-')
                && NULLABLE_EVENT_KEYS.contains(&key)
                && rest.trim() == "null"
            {
                out.push_str(key);
                out.push_str(":\n");
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

/// Validates and atomically writes an `OrganizedEvent` to `event.filename`.
pub fn save_organized_event(
    event: &OrganizedEvent,
    people: &[Person],
    tasks_config: &EventTasksConfig,
) -> anyhow::Result<()> {
    validate_organized_event(event, people, tasks_config)?;
    let path = Path::new(&event.filename);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let yaml = format_event_yaml(event)?;
    let tmp_path = path.with_extension("yaml.tmp");
    fs::write(&tmp_path, yaml)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}
