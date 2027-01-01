# Event Organizer Specification (`crm`)

## 1. Overview

The Event Organizer feature helps manage upcoming and past events (e.g., meetups, talks, workshops) alongside the CRM contacts. It consists of:
1. An external task checklist configuration file (`<cm>/events.toml`) defining the ordered list of tasks required for each event.
2. Per-event YAML files (`<cm>/events/*.yaml`) storing event metadata and completed task names.
3. Dedicated TUI screens (`EventsView`, `EventDetailView`, and `NewEventView`) for browsing events, adding new events, editing event fields, and tracking which checklist tasks are done vs. remaining.

---

## 2. Task Checklist Configuration (`<cm>/events.toml`)

Located in the CRM data directory `<cm>` passed on the command line (see `events.toml.example` in the repository root for a skeleton configuration).

### Format
```toml
[[tasks]]
title = "Event Organization"
steps = [
  "Agree upon the date",
  "Get the title of the talk from the speaker",
  "Create a registration page",
  "Upload the video recording",
]
```

### Rules
- Uses `#[serde(deny_unknown_fields)]` (`EventTasksConfig { pub tasks: Vec<EventTask> }`, where `EventTask { pub title: String, pub steps: Vec<String> }`).
- If `<cm>/events.toml` does not exist, it defaults to `tasks = []`.
- Every task `title` must be non-empty (after trimming) and unique across tasks; empty or duplicate task titles fail loading/validation.
- Every step in `steps` must be non-empty (after trimming) and unique across all tasks; empty or duplicate step names fail loading/validation.
- Adding new steps to `<cm>/events.toml` automatically makes them appear as remaining (unchecked) steps on all existing events.

---

## 3. Event Data Model (`<cm>/events/*.yaml`)

Each event is stored as an individual YAML file in `<cm>/events/`.

### Schema (`OrganizedEvent`)
Uses `#[serde(deny_unknown_fields)]`.

| Field | YAML Type | Required | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `filename` | `String` | No | `""` (populated after load) | Runtime-only full path to the YAML file (`#[serde(skip_serializing)]`). |
| `title` | `String` | **Yes** | — | Event title or talk topic (must be non-empty). |
| `date` | `Option<String>` | No | `None` | Event date in `YYYY.MM.DD` format (`%Y.%m.%d`), optional until agreed. |
| `speakers` | `Vec<String>` | No | `[]` | List of speaker filenames (`<slug>.yaml` from `<cm>/people/*.yaml`), displayed in the TUI by `Person::name`. |
| `url` | `Option<String>` | No | `None` | Registration page or event URL. |
| `permalink` | `Option<String>` | No | `None` | Canonical / recording / event permalink URL. |
| `notes` | `Option<String>` | No | `None` | Free-form multi-line notes. |
   - `done_tasks` (`Vec<String>`, optional, default `[]`): Names of completed steps from `<cm>/events.toml`.

### Filename Rules
- Stored in `<cm>/events/<slug>.yaml`.
- Only `.yaml` files are loaded (ignoring `skeleton.yaml` and editor swap files such as `.swp`).
- Filenames must match `^[a-z0-9-]+\.yaml$` and cannot be `skeleton.yaml`.
- **Auto-generation from `title`**:
  1. Transliterate `title` to ASCII using `deunicode`.
  2. Convert to ASCII lowercase.
  3. Replace any sequence of non-`[a-z0-9]` characters with a single `-`.
  4. Trim leading and trailing `-` characters.
  5. Append `.yaml` (e.g., `"Rust Async Talk"` → `"rust-async-talk.yaml"`).

### YAML Serialization Rules
- `filename` is excluded (`#[serde(skip_serializing)]`).
- All other fields are always written in fixed order: `title`, `date`, `speakers`, `url`, `permalink`, `notes`, `done_tasks`.
- `None` optional fields (`date`, `url`, `permalink`, `notes`) are written with an empty value after the colon (e.g., `date:`) rather than `null`.
- Empty list fields (`speakers`, `done_tasks`) are written as `[]`.

### Validation Rules
- `title` must be non-empty (after trimming).
- `date`, when `Some(...)`, must parse as a valid `%Y.%m.%d` date via `chrono::NaiveDate::parse_from_str`. Both past and future dates are permitted.
- Every filename in `speakers` must match an existing person file in `<cm>/people/*.yaml`.
- Every entry in `done_tasks` should match a step defined in `<cm>/events.toml` (checked during `--validate` and when saving).

---

## 4. CLI Integration (`--validate`)

When `crm --validate` is run:
- Loads and validates `<cm>/events.toml` (if present).
- Loads and validates all `<cm>/events/*.yaml` files (if `<cm>/events/` exists) against the loaded `people` and `EventTasksConfig`.
- Exits with a non-zero status and descriptive error message if any file fails schema, filename, date, speaker, or task validation.

---

## 5. TUI Screens & Behavior

### Top-Level Navigation (`Tab`)
- Pressing `Tab` / `Shift+Tab` cycles forward/backward through the top-level list views (see `spec/tui.md`).

---

### Screen A: `EventsView` (Events List)

#### Layout
1. **Header**: Title (`Events`), total count of loaded events.
2. **Table**:
   | Column | Width | Source |
   | :--- | :--- | :--- |
   | `Date` | 12 chars | `event.date` (`YYYY.MM.DD`), or `TBD` when `None` |
   | `Title` | Min(24) | `event.title` |
   | `Speakers` | 24 chars | Speaker names (`Person::name`) resolved from `event.speakers` filenames, joined by `, ` (or `-` when empty) |
   | `Tasks` | 14 chars | `<done_count>/<total_count> done` (highlighted green when all tasks are done) |
3. **Sorting**:
   - Events are sorted chronologically by `date` ascending, with undated (`TBD`) events placed first (or grouped consistently) and ties broken alphabetically by `title`.
4. **Footer**:
   - Keybinding hints: `↑/↓: Navigate | PgUp/PgDn: ±<page_size> | Enter: Details | Ctrl+A: New | Tab: TODOs | h: Help | q: Quit`.

#### Keybindings (`EventsView`)
See [spec/tui-events-keys.md](tui-events-keys.md).

---

### Screen B: `EventDetailView`

Displays and edits all fields and the task checklist for an `OrganizedEvent`.

#### Layout
1. **Header**: Event `title`, task completion summary (`Done: <done>/<total>`), and `filename`.
2. **Metadata Fields**:
   - `Title*` (required text input)
   - `Date` (optional `YYYY.MM.DD` text input)
   - `Speakers` (filterable multi-select checklist popup populated from loaded `Person::name` values):
     - Type to search with `deunicode`-aware matching
     - `Up`/`Down`/`PageUp`/`PageDown` selects
     - `Space` toggles
     - `Enter`/`Esc` saves
   - `URL` (text input)
   - `Permalink` (text input)
   - `Notes` (multi-line text editor):
     - `Enter` inserts newline
     - `Ctrl+S` saves & closes
     - `Esc` opens Unsaved confirmation popup
   - All text edit modals (`Title`, `Filename`, `Date`, `URL`, `Permalink`, `Notes`) support:
     - `Ctrl+C` (copy), `Ctrl+X` (cut), `Ctrl+V` / `Ctrl+Y` (paste via shared app-level clipboard)
     - Terminal bracketed paste (`Event::Paste`)
     - Newlines are preserved in `Notes` and normalized to spaces in single-line fields.
3. **Task Checklist Section**:
   - Lists each task `title` from `<cm>/events.toml` as a section header followed by its `steps` in configured order:
     - Completed (`step` in `done_tasks`): `[x] <step>` (styled green).
     - Remaining (`step` not in `done_tasks`): `[ ] <step>` (highlighted as pending).
   - Pressing `Space` or `Enter` on a checklist step toggles whether that step is in `done_tasks` and immediately persists the updated YAML file.

#### Keybindings (`EventDetailView`)
See [spec/tui-event-detail-keys.md](tui-event-detail-keys.md).

---

### Screen C: `NewEventView`

Opened by pressing `Ctrl+A` in `EventsView`.

#### Defaults & Behavior
- Initialized with:
  - `title: ""`
  - `date: None`
  - `speakers: []`
  - `url: None`
  - `permalink: None`
  - `notes: None`
  - `done_tasks: []`
- Includes an editable `Filename` field auto-derived from `title` (unless manually edited).
- Reuses the same field editors and checklist toggling as `EventDetailView`.
- Saving (`Ctrl+S` or `Save` action):
  - Validates `filename` (`^[a-z0-9-]+\.yaml$`, not `skeleton.yaml`, does not already exist in `<cm>/events/`)
  - Validates all fields (`title`, `date`, `speakers`, `done_tasks`)
  - Creates `<cm>/events/` if needed
  - Writes the YAML file
  - Transitions to `EventDetailView` (or `EventsView`)
- Pressing `Esc` opens the **Unsaved New Event** confirmation popup:
  - **Save before closing**
  - **Keep editing**
  - **Forget about it**
