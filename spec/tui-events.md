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
tasks = [
  "Agree upon the date",
  "Get the title of the talk from the speaker",
  "Create a registration page",
  "Upload the video recording",
]
```

### Rules
- Uses `#[serde(deny_unknown_fields)]` (`EventTasksConfig { pub tasks: Vec<String> }`).
- If `<cm>/events.toml` does not exist, it defaults to `tasks = []`.
- Every entry in `tasks` must be non-empty (after trimming) and unique; empty or duplicate task names fail loading/validation.
- Adding new tasks to `<cm>/events.toml` automatically makes them appear as remaining (unchecked) tasks on all existing events.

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
| `done_tasks` | `Vec<String>` | No | `[]` | Names of completed tasks from `<cm>/events.toml`. |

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
- Every entry in `done_tasks` should match a task defined in `<cm>/events.toml` (checked during `--validate` and when saving).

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
| Key | Action |
| :--- | :--- |
| `Up` / `Down` (`j` / `k`) | Move selection up / down. |
| `PageUp` / `PageDown` | Move selection up / down `tui.page_size` rows. |
| `Home` / `End` | Jump to first / last event. |
| `Enter` | Open `EventDetailView` for the selected event. |
| `Ctrl+A` | Open `NewEventView` to create a new event in `<cm>/events/`. |
| `Tab` / `Shift+Tab` | Switch to the next / previous list view (see `spec/tui.md`). |
| `h` | Open/close the Help popup. |
| `q` | Quit the application. |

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
   - Lists each task from `<cm>/events.toml` in configured order:
     - Completed (`task` in `done_tasks`): `[x] <task>` (styled green/dim).
     - Remaining (`task` not in `done_tasks`): `[ ] <task>` (highlighted as pending).
   - Pressing `Space` or `Enter` on a checklist item toggles whether that task is in `done_tasks` and immediately persists the updated YAML file.

#### Keybindings (`EventDetailView`)
| Key | Action |
| :--- | :--- |
| `Up` / `Down` (`j` / `k`) | Move focus between metadata fields and checklist tasks. |
| `PageUp` / `PageDown` | Move focus up / down `tui.page_size` items. |
| `Home` / `End` | Jump to first / last item. |
| `Tab` / `Shift+Tab` | Jump between Metadata section and Task Checklist section. |
| `Enter` / `e` | Edit focused metadata field, or toggle focused checklist task. |
| `Space` | Toggle focused checklist task between done (`[x]`) and remaining (`[ ]`). |
| `Ctrl+S` | Explicitly validate and save YAML file. |
| `h` | Open/close the Help popup. |
| `Esc` | Return to `EventsView`. |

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
