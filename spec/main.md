# CRM Project Specification

## Overview

`crm` is a command-line Customer Relationship Management (CRM) tool written in Rust:
- Reads YAML data files for people and companies from a local directory passed on the command line (`crm <path>`)
- Validates file schemas, locations, languages, technologies, and dates
- Provides CLI options to list upcoming/overdue TODO items and company-hosted meetups

---

## Configuration

The CRM data directory (`<cm>`) is passed as a required positional argument on the command line (`crm <path>`). Inside `<cm>`, the application reads:
- `<cm>/config.toml`: specifies `[tui]`, `[locations]`, and `[people]` (`Config`; skeleton in [config.toml.example](config.toml.example)).
- `<cm>/events.toml`: specifies event checklist tasks (`EventTasksConfig`; skeleton in [events.toml.example](events.toml.example)).
- `<cm>/google/contacts.csv`: optional read-only Google Contacts CSV export file used to populate the TUI Google Contacts listing view.

### Data Directory Configuration (`<cm>/config.toml` / `Config`)

| Field | Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `tui` | `TuiConfig` (`[tui]` table) | No | `TuiConfig::default()` | Optional table for TUI customization settings (see [spec/tui.md](tui.md)). |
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

- `languages` (`Vec<String>`, optional, default `[]`): Allowed language names for `Person::languages`.
- `technologies` (`Vec<String>`, optional, default `[]`): Allowed technology names for `Person::technologies`.
- `relationships` (`Vec<String>`, optional, default `[]`): Allowed relationship names for `Person::relationships`.
- `channels` (`Vec<String>`, optional, default `[]`): Allowed channel names for `Todo::how` and `Event::how`.
- `statuses` (`Vec<String>`, optional, default `[]`): Allowed status names for `Person::status`.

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

Under the directory `<cm>` passed on the command line, the application expects two subdirectories:

1. `<cm>/people/` — Contains YAML files describing individual contacts (`Person`). If `<cm>/people/` does not exist, `read_people` returns an empty `Vec`.
2. `<cm>/companies/` — Contains YAML files describing organizations (`Company`). If `<cm>/companies/` does not exist, `read_companies` returns an empty `Vec`.
3. `<cm>/items/` — Contains YAML files describing standalone items (`Item`). If `<cm>/items/` does not exist, `read_items` returns an empty `Vec`.

### File Filtering & Validation Rules
For `people/`, `companies/`, and `items/` directories:
- Non-file entries (such as subdirectories) are ignored.
- Files ending with `skeleton.yaml` or `.swp` are ignored.
- All other files **must** have the `.yaml` extension; otherwise, the program returns an error (`read_people`, `read_items`) or panics (`read_companies`).
- File names **must** match the regular expression `^[a-z-]+\.yaml$` for `people/` (only lowercase ASCII letters and hyphens before `.yaml`) and `^[a-z0-9-]+\.yaml$` for `companies/` and `items/` (lowercase ASCII letters, digits, and hyphens before `.yaml`). Any non-matching file name causes an error (`read_people`, `read_items`) or panic (`read_companies`).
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
| `company` | `String` | No | `None` | Associated company filename (e.g. `acme-corp.yaml` from `<cm>/companies/`) or free-text company name (displayed in the TUI by `Company::name` when matching a loaded company). |
| `home` | `String` | No | `None` | Personal website or homepage URL. |
| `linkedin` | `Option<String>` | No | — | LinkedIn profile URL or identifier. |
| `github` | `String` | No | `None` | GitHub username or URL. |
| `gitlab` | `String` | No | `None` | GitLab username or URL. |
| `crates` | `String` | No | `None` | crates.io profile/username. |
| `facebook` | `String` | No | `None` | Optional Facebook URL matching `^https://www.facebook.com/[a-zA-Z0-9.]+$`. Omitted from YAML when `None`. |
| `technologies` | `Vec<String>` | Yes | — | List of technologies associated with the person (validated against `[people].technologies`). |
| `relationships` | `Vec<String>` | No | `None` | List of relationship types with the user (validated against `[people].relationships`). |
| `status` | `String` | Yes | — | Current contact status (validated against `[people].statuses`). |
| `languages` | `Vec<String>` | No | `[]` | Spoken/written languages (validated against `[people].languages`). |
| `todo` | `Vec<Todo>` | No | `[]` | Scheduled follow-ups or tasks for this person. |
| `events` | `Vec<Event>` | Yes | — | Log of past interactions/events with this person. |
| `comment` | `String` | No | `None` | Free-form notes or comments. |

#### `Event` Structure
Represents a past interaction with a person.
- `date` (`String`, required): Date of the event in `YYYY.MM.DD` format (`%Y.%m.%d`). Must not be in the future relative to the current local date.
- `how` (`String`, required): Communication channel used (validated against `[people].channels`).
- `text` (`String`, required): Description of the interaction.

#### `Todo` Structure
Represents an action item or follow-up associated with a person.
- `date` (`String`, required): Due date in `YYYY.MM.DD` format (`%Y.%m.%d`). Overdue dates (in the past) are permitted.
- `how` (`String`, required): Planned communication channel (validated against `[people].channels`).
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
- `comments` (`String`, optional, default `None`): Free-form notes or comments about the meetup.

---

### 3. Item (`<cm>/items/*.yaml`)

Represents a standalone action item not tied to a specific person.

- `filename` (`String`, optional, skipped when serializing): Overwritten at runtime with the full path to the YAML file. New items are auto-named `YYYY-MM-DD-<slug-of-text>.yaml` (with `-2`, `-3`, ... on collision).
- `date` (`String`, required): Due date in `YYYY.MM.DD` format (`%Y.%m.%d`).
- `how` (`String`, required): Planned communication channel (validated against `[people].channels`).
- `text` (`String`, required): Description of the item (non-empty).
- `status` (`ItemStatus`, required): Status of the item (`todo`, `done`, or `skipped`).
- `repeat` (`Recurrence`, optional, default `none`, omitted when `none`): Recurrence schedule (`none`, `daily`, `weekly`, `monthly`, or `yearly`).

---

## Configured Value Lists

Valid `city`, `state`, and `country` values are configured under `[locations]`, and valid `languages`, `technologies`, `relationships`, `channels`, and `statuses` values are configured under `[people]` in `<cm>/config.toml`.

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

See [spec/cli.md](cli.md) for the full CLI specification (`src/cli.rs`), flags (`--todo`, `--meetups`, `--validate`, `--warn`), and TUI launch behavior.
