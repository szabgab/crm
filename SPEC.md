# CRM Project Specification

## Overview

`crm` is a command-line Customer Relationship Management (CRM) tool written in Rust:
- Reads YAML data files for people and companies from a local directory configured via `~/.crm.toml`
- Validates file schemas, locations, languages, technologies, and dates
- Provides CLI options to list upcoming/overdue TODO items and company-hosted meetups

---

## Configuration

Configuration is split into two TOML files:
- `~/.crm.toml` (resolved via `directories::BaseDirs`): specifies only the `cm` directory path (`RootConfig`; skeleton in [crm.toml.example](crm.toml.example)).
- `<cm>/config.toml`: specifies `[tui]`, `[locations]`, and `[people]` (`Config`; skeleton in [config.toml.example](config.toml.example)).

### Root Configuration (`~/.crm.toml` / `RootConfig`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `cm` | `String` | Yes | — | Path to the base directory holding the CRM data subdirectories (`people/`, `companies/`, `events/`) and `<cm>/config.toml`, `<cm>/events.toml`. |

### Data Directory Configuration (`<cm>/config.toml` / `Config`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `tui` | `TuiConfig` (`[tui]` table) | No | `TuiConfig::default()` | Optional table for TUI customization settings (see [SPEC-TUI.md](SPEC-TUI.md)). |
| `locations` | `LocationsConfig` (`[locations]` table) | No | Empty lists | Allowed `countries`, `states`, and `cities` used to validate `Person` records and populate TUI location pickers. |
| `people` | `PeopleConfig` (`[people]` table) | No | Empty lists | Allowed `languages` and `technologies` used to validate `Person` records and populate the corresponding TUI pickers. |

#### `[tui]` Table (`TuiConfig`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `page_size` | `usize` | No | `20` | Number of rows moved by `PageUp`/`PageDown` in the TUI main listing (values `< 1` are clamped to `1`). |

#### `[locations]` Table (`LocationsConfig`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `countries` | `Vec<String>` | No | `[]` | Allowed country names for `Person::country`. |
| `states` | `Vec<String>` | No | `[]` | Allowed state/province names for `Person::state`. |
| `cities` | `Vec<String>` | No | `[]` | Allowed city names for `Person::city`. |

#### `[people]` Table (`PeopleConfig`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `languages` | `Vec<String>` | No | `[]` | Allowed language names for `Person::languages`. |
| `technologies` | `Vec<String>` | No | `[]` | Allowed technology names for `Person::technologies`. |

Example `~/.crm.toml`:
```toml
cm = "/path/to/notes/cm"
```

Example `<cm>/config.toml`:
```toml
[tui]
page_size = 20

[locations]
countries = ["Canada", "Israel", "The Netherlands", "USA"]
states = ["California", "New York"]
cities = ["New York", "San Francisco", "Tel Aviv"]

[people]
languages = ["English", "Hebrew", "Hungarian", "Spanish"]
technologies = ["AI", "Cpp", "Git", "Golang", "Postgres", "Python", "Rust", "TypeScript"]
```

---

## Directory Structure & File Naming Rules

Under the directory specified by `cm`, the application expects two subdirectories:

1. `<cm>/people/` — Contains YAML files describing individual contacts (`Person`).
2. `<cm>/companies/` — Contains YAML files describing organizations (`Company`).

### File Filtering & Validation Rules
For both `people/` and `companies/` directories:
- Non-file entries (such as subdirectories) are ignored.
- Files ending with `skeleton.yaml` or `.swp` are ignored.
- All other files **must** have the `.yaml` extension; otherwise, the program returns an error (`read_people`) or panics (`read_companies`).
- File names **must** match the regular expression `^[a-z-]+\.yaml$` (only lowercase ASCII letters and hyphens before `.yaml`). Any non-matching file name causes an error (`read_people`) or panic (`read_companies`).
- All YAML structures use `#[serde(deny_unknown_fields)]`, meaning any unrecognized key in a YAML file will cause deserialization to fail.

---

## Data Models

### 1. Person (`<cm>/people/*.yaml`)

Represents an individual contact in the CRM.

| Field | YAML Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `filename` | `String` | No | `""` (populated after load) | Overwritten at runtime with the full path to the YAML file. |
| `name` | `String` | Yes | — | Full name of the person. |
| `birthday` | `String` | No | `None` | Optional birthday in `YYYY-MM-DD` or `MM-DD` format. |
| `title` | `String` | No | `None` | Job title or role. |
| `city` | `String` | No | `None` | City of residence/work (validated against `[locations].cities`). |
| `state` | `String` | No | `None` | State/province of residence/work (validated against `[locations].states`). |
| `country` | `String` | **Yes*** | `None` | Country of residence/work (validated against `[locations].countries`). (*Optional in serde, but `read_people` explicitly returns an error `"Missing country for file name ..."` if `country` is `None`.) |
| `company` | `String` | No | `None` | Associated company name. |
| `home` | `String` | No | `None` | Personal website or homepage URL. |
| `linkedin` | `Option<String>` | No | — | LinkedIn profile URL or identifier. |
| `github` | `String` | No | `None` | GitHub username or URL. |
| `gitlab` | `String` | No | `None` | GitLab username or URL. |
| `crates` | `String` | No | `None` | crates.io profile/username. |
| `facebook` | `String` | No | `None` | Optional Facebook URL matching `^https://www.facebook.com/[a-zA-Z0-9.]+$`. Omitted from YAML when `None`. |
| `technologies` | `Vec<String>` | Yes | — | List of technologies associated with the person (validated against `[people].technologies`). |
| `relationships` | `Vec<Relationship>` | No | `None` | List of relationship types with the user. |
| `status` | `Status` (Enum) | Yes | — | Current contact status. |
| `languages` | `Vec<String>` | No | `[]` | Spoken/written languages (validated against `[people].languages`). |
| `todo` | `Vec<Todo>` | No | `[]` | Scheduled follow-ups or tasks for this person. |
| `events` | `Vec<Event>` | Yes | — | Log of past interactions/events with this person. |
| `comment` | `String` | No | `None` | Free-form notes or comments. |

#### `Event` Structure
Represents a past interaction with a person.
- `date` (`String`, required): Date of the event in `YYYY.MM.DD` format (`%Y.%m.%d`). Must not be in the future relative to the current local date.
- `how` (`Channel`, required): Communication channel used.
- `text` (`String`, required): Description of the interaction.

#### `Todo` Structure
Represents an action item or follow-up associated with a person.
- `date` (`String`, required): Due date in `YYYY.MM.DD` format (`%Y.%m.%d`). Overdue dates (in the past) are permitted.
- `how` (`Channel`, required): Planned communication channel.
- `text` (`String`, required): Description of the task.

---

### 2. Company (`<cm>/companies/*.yaml`)

Represents an organization or company in the CRM.

| Field | YAML Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `filename` | `String` | No | `""` (populated after load) | Overwritten at runtime with the full path to the YAML file. |
| `name` | `String` | Yes | — | Name of the company. |
| `url` | `String` | Yes | — | Website URL of the company. |
| `address` | `String` | No | `None` | Physical address of the company. |
| `comments` | `String` | No | `None` | Free-form notes or comments. |
| `meetups` | `Vec<Meetup>` | Yes | — | List of meetups associated with or hosted by the company. |

#### `Meetup` Structure
- `date` (`String`, required): Date of the meetup (sorted lexicographically when displayed).
- `group` (`String`, required): Name of the meetup group.

---

## Enumerated Types

All enums are deserialized strictly from their variant names unless renamed via `#[serde(rename = "...")]`.

- **`Relationship`**:
  - `Client`
  - `Family`
  - `Friend`
  - `Hosting`
  - `Organizer`
  - `Speaker`
  - `Sponsor`
  - `Student`
- **`Status`**:
  - `Active`
  - `Bad`
  - `Dormant`
  - `Scheduled`
  - `Waiting`
- **`Channel`**:
  - `Conference`
  - `Course`
  - `Email`
  - `Facebook`
  - `LinkedIn`
  - `Meeting`
  - `Meetup`
  - `Other`
  - `Phone`
  - `Teams`
  - `Telegram`
  - `Twitter`
  - `Zoom`
  - `WhatsApp`

*(Valid `city`, `state`, and `country` values are configured under `[locations]`, and valid `languages` and `technologies` values are configured under `[people]` in `<cm>/config.toml`.)*

---

## Runtime Validation

On every invocation, after loading companies and people from the `cm` path, the application validates all `Person` records via `validate_person_locations`, `validate_person_languages`, `validate_person_technologies`, and `validate_person_dates_and_order`:

1. **Locations (`[locations]`)**:
   - `person.country` must be present and listed in `[locations].countries`.
   - If `person.state` is set, it must be listed in `[locations].states`.
   - If `person.city` is set, it must be listed in `[locations].cities`.
2. **Languages & Technologies (`[people]`)**:
   - Every entry in `person.languages` must be listed in `[people].languages`.
   - Every entry in `person.technologies` must be listed in `[people].technologies`.
3. **Event Dates & Order**: Every `event.date` in `person.events` is parsed using the format `%Y.%m.%d`.
   - If parsing fails, the application returns an error with the date string and `person.filename`.
   - If the parsed date is strictly greater than the current local date (`now.date_naive()`), the application returns an error indicating that an event date is in the future.
   - Events **must** be sorted in ascending chronological order by date (`prev_date <= date`; equal dates are allowed). Any out-of-order event returns an error.
3. **Todo Dates & Order**: Every `todo.date` in `person.todo` is parsed using the format `%Y.%m.%d`.
   - If parsing fails, the application returns an error with the date string and `person.filename`.
   - Past (overdue) dates are allowed.
   - TODO items **must** be sorted in ascending chronological order by date (`prev_date <= date`; equal dates are allowed). Any out-of-order TODO item returns an error.

---

## Command-Line Interface (CLI)

The CLI is implemented with `clap` (`Parser` derive). Running `crm` with **no arguments** validates the configuration and data files and launches the interactive Ratatui TUI (see [SPEC-TUI.md](SPEC-TUI.md)).

| Flag / Option | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `--todo <N>` | `Option<u8>` | `None` | Show TODO items that have passed or are due within `N` days from now (non-interactive CLI mode). |
| `--meetups` | `bool` | `false` | List all meetups across all companies, sorted by date (non-interactive CLI mode). |
| `--validate` | `bool` | `false` | Run all configuration, schema, file-naming, and date validations, then exit immediately with status `0` if valid (or non-zero on error). |
| `--warn` | `bool` | `false` | Print a warning to `stderr` for every `event` and `todo` item that does not have a `how` field (non-interactive CLI mode; can also be combined with `--validate`, `--meetups`, or `--todo`). |
| `-V`, `--version` | Flag | — | Print version information. |
| `-h`, `--help` | Flag | — | Print help information. |

### Behavior of `--warn`
When `--warn` is passed:
1. After loading and validating all data files, scans every `Person` (sorted by filename) for `events` and `todo` entries where `how` is `None`.
2. Prints each warning to `stderr` in the format:
   ```text
   WARNING: missing 'how' in event (<date>) for '<person.name>' (<person.filename>): <text>
   WARNING: missing 'how' in todo (<date>) for '<person.name>' (<person.filename>): <text>
   ```
3. Does not launch the TUI; exits with status `0` after any other requested CLI output (`--meetups` / `--todo`) completes.

### Behavior of `--validate`
When `--validate` is passed:
1. Loads `~/.crm.toml` and `<cm>/config.toml`, reads all companies and people from `cm`, and validates all event and TODO dates.
2. Exits immediately with status `0` (without launching the TUI or printing meetups/TODOs), or exits with a non-zero error/panic if any validation fails.

### Behavior of `--meetups`
When `--meetups` is passed:
1. Collects all `(Company, Meetup)` pairs from the loaded companies.
2. Sorts them in ascending order by `meetup.date` (lexicographical string comparison).
3. Prints a header `Meetups:` followed by each entry formatted as:
   ```text
   <meetup.date> <meetup.group (15-char padded)> <company.name>
   ```

### Behavior of `--todo <N>`
When `--todo <N>` is passed:
1. Computes `end_date = Local::now() + Duration::days(N as i64)` (prints `end_date` to stderr via `dbg!`) and formats its date as `YYYY.MM.DD`.
2. Collects items across all loaded people:
   - All `(Todo, person.name)` pairs
   - Each person's next upcoming `birthday` occurrence on or after today (as `"Birthday (turning <age>)"`, or `"Birthday"` when birth year is omitted)
3. Sorts the items in ascending order by `todo.date` (lexicographical string comparison).
4. Prints a header:
   ```text
   TODO items due in the next <N> days:
   -----------------------------------
   ```
5. Iterates through the sorted TODO items and prints each item whose `date` is less than or equal to `end_date`:
   ```text
   <todo.date> <person.name (15-char padded)> <todo.text>
   ```
   Stops iterating as soon as an item's `date` is greater than `end_date`.
