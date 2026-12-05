use std::collections::HashSet;
use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::Person;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct EventTasksConfig {
    #[serde(default)]
    pub tasks: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OrganizedEvent {
    #[serde(default, skip_serializing)]
    pub filename: String,
    pub title: String,
    pub date: Option<String>,
    #[serde(default)]
    pub speakers: Vec<String>,
    pub url: Option<String>,
    pub permalink: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub done_tasks: Vec<String>,
}

const EVENT_FILENAME_PATTERN: &str = r"^[a-z0-9-]+\.yaml$";

const NULLABLE_EVENT_KEYS: &[&str] = &["date", "url", "permalink", "notes"];

/// Loads `<cm>/events.toml`. Returns an empty `EventTasksConfig` if the file does not exist.
pub fn read_event_tasks_config(cm_path: &str) -> anyhow::Result<EventTasksConfig> {
    let path = Path::new(cm_path).join("events.toml");
    if !path.exists() {
        return Ok(EventTasksConfig::default());
    }
    let content = fs::read_to_string(&path)?;
    let config: EventTasksConfig = toml::from_str(&content)
        .map_err(|e| anyhow::anyhow!("Invalid '{}': {e}", path.display()))?;
    validate_event_tasks_config(&config)?;
    Ok(config)
}

/// Validates that `<cm>/events.toml` tasks are non-empty and unique.
pub fn validate_event_tasks_config(config: &EventTasksConfig) -> anyhow::Result<()> {
    let mut seen = HashSet::new();
    for task in &config.tasks {
        let trimmed = task.trim();
        if trimmed.is_empty() {
            return Err(anyhow::anyhow!("Empty task name in events.toml"));
        }
        if !seen.insert(trimmed.to_string()) {
            return Err(anyhow::anyhow!("Duplicate task '{trimmed}' in events.toml"));
        }
    }
    Ok(())
}

/// Derives a `.yaml` filename from an event title using `deunicode`.
pub fn slugify_event_filename(title: &str) -> String {
    let ascii = deunicode::deunicode(title);
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in ascii.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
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

/// Validates an event filename against `^[a-z0-9-]+\.yaml$` (excluding `skeleton.yaml`).
pub fn validate_event_filename(filename: &str) -> anyhow::Result<()> {
    if filename == "skeleton.yaml" {
        return Err(anyhow::anyhow!("Filename cannot be 'skeleton.yaml'"));
    }
    let re = regex::Regex::new(EVENT_FILENAME_PATTERN)?;
    if !re.is_match(filename) {
        return Err(anyhow::anyhow!(
            "Invalid event filename '{filename}': must match ^[a-z0-9-]+\\.yaml$"
        ));
    }
    Ok(())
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

/// Validates an `OrganizedEvent` against required fields, date format, loaded people, and `events.toml` tasks.
pub fn person_filename(person: &Person) -> String {
    Path::new(&person.filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&person.filename)
        .to_string()
}

pub fn speaker_display_name(speaker: &str, people: &[Person]) -> String {
    people
        .iter()
        .find(|p| person_filename(p) == speaker || p.filename == speaker)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| speaker.to_string())
}

pub fn validate_organized_event(
    event: &OrganizedEvent,
    people: &[Person],
    tasks_config: &EventTasksConfig,
) -> anyhow::Result<()> {
    if event.title.trim().is_empty() {
        return Err(anyhow::anyhow!(
            "Missing title for event '{}'",
            event.filename
        ));
    }
    if let Some(date_str) = event.date.as_deref() {
        if NaiveDate::parse_from_str(date_str, "%Y.%m.%d").is_err() {
            return Err(anyhow::anyhow!(
                "Invalid date '{date_str}' for event '{}': expected YYYY.MM.DD",
                event.filename
            ));
        }
    }
    let known_people: HashSet<String> = people.iter().map(person_filename).collect();
    for speaker in &event.speakers {
        if !known_people.contains(speaker.as_str()) {
            return Err(anyhow::anyhow!(
                "Unknown speaker '{speaker}' for event '{}'",
                event.filename
            ));
        }
    }
    let known_tasks: HashSet<&str> = tasks_config.tasks.iter().map(String::as_str).collect();
    for task in &event.done_tasks {
        if !known_tasks.contains(task.as_str()) {
            return Err(anyhow::anyhow!(
                "Unknown done task '{task}' for event '{}'",
                event.filename
            ));
        }
    }
    Ok(())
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
