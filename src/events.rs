use std::collections::HashSet;
use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::Person;

pub use crate::db_yaml::{read_organized_events, save_organized_event};

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EventTask {
    pub title: String,
    #[serde(default)]
    pub steps: Vec<String>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct EventTasksConfig {
    #[serde(default)]
    pub tasks: Vec<EventTask>,
}

impl EventTasksConfig {
    /// Returns the total number of steps across all configured tasks.
    pub fn total_steps(&self) -> usize {
        self.tasks.iter().map(|t| t.steps.len()).sum()
    }

    /// Iterates over all configured step names in order.
    pub fn all_steps(&self) -> impl Iterator<Item = &str> {
        self.tasks
            .iter()
            .flat_map(|t| t.steps.iter().map(String::as_str))
    }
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

/// Validates that `<cm>/events.toml` task titles and steps are non-empty and unique.
pub fn validate_event_tasks_config(config: &EventTasksConfig) -> anyhow::Result<()> {
    let mut seen_titles = HashSet::new();
    let mut seen_steps = HashSet::new();
    for task in &config.tasks {
        let trimmed_title = task.title.trim();
        if trimmed_title.is_empty() {
            return Err(anyhow::anyhow!("Empty task title in events.toml"));
        }
        if !seen_titles.insert(trimmed_title.to_string()) {
            return Err(anyhow::anyhow!(
                "Duplicate task title '{trimmed_title}' in events.toml"
            ));
        }
        for step in &task.steps {
            let trimmed_step = step.trim();
            if trimmed_step.is_empty() {
                return Err(anyhow::anyhow!("Empty step name in events.toml"));
            }
            if !seen_steps.insert(trimmed_step.to_string()) {
                return Err(anyhow::anyhow!(
                    "Duplicate step '{trimmed_step}' in events.toml"
                ));
            }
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
    let known_steps: HashSet<&str> = tasks_config.all_steps().collect();
    for task in &event.done_tasks {
        if !known_steps.contains(task.as_str()) {
            return Err(anyhow::anyhow!(
                "Unknown done task '{task}' for event '{}'",
                event.filename
            ));
        }
    }
    Ok(())
}
