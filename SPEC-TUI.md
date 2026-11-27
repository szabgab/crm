# CRM Ratatui TUI Specification (`SPEC-TUI.md`)

## 1. Overview

This document specifies the terminal user interface (TUI) for the `crm` application, built with [`ratatui`](https://ratatui.rs/) and `crossterm`.

The TUI allows users to:
1. View all TODO items across all people (followed by people without TODO items) in an interactive table.
2. Navigate through items using the `Up`/`Down` and `PageUp`/`PageDown` keys, and filter items via a live search bar (`/`).
3. Press `Enter` on any item to open a full-screen **Person Detail & Edit View** with that TODO item focused.
4. Edit any field of the `Person` record (including profile metadata, enum fields, `todo` items, and `events`), mark TODO items as completed (moving them to `events`), and persist changes to the `.yaml` file when leaving the person page (or via `Ctrl+S`).
5. Create new person YAML files in `<cm>/people/` via an interactive form with automatic filename slug generation and validation.

---

## 2. CLI Integration

Launching the interactive Ratatui TUI (loading **all** TODO items) is the **default behavior** when `crm` is invoked with no command-line parameters:

| Flag / Option | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| *(no arguments)* | — | — | Launches the interactive Ratatui TUI loading **all** TODO items. |
| `--todo <N>` | `Option<u8>` | `None` | Non-interactive CLI mode: prints TODO items that have passed or are due in `N` days. |
| `--meetups` | `bool` | `false` | Non-interactive CLI mode: prints all company meetups sorted by date. |
| `--validate` | `bool` | `false` | Run all configuration, schema, and date validations, then exit immediately without launching the TUI. |
| `--warn` | `bool` | `false` | Non-interactive CLI mode: warn on `stderr` for every `event` and `todo` item missing a `how` field. |

### Invocation Examples
- `cargo run` — Launches the TUI loading **all** TODO items.
- `cargo run -- --validate` — Validates `~/.crm.toml`, `<cm>/config.toml`, and all YAML files, then exits.
- `cargo run -- --warn` — Validates files and prints warnings for every `event` and `todo` item missing `how`.
- `cargo run -- --todo 7` — Runs the non-interactive CLI output for TODO items due within 7 days.
- `cargo run -- --meetups` — Runs the non-interactive CLI output listing company meetups.

### Configuration (`<cm>/config.toml`)
TUI settings live under an optional `[tui]` TOML table in `<cm>/config.toml` (`crm::TuiConfig`):

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `page_size` | `usize` | `20` | Number of rows moved by `PageUp` / `PageDown` in `TodoListView` (values `< 1` are clamped to `1`). |

Example (`<cm>/config.toml`):
```toml
[tui]
page_size = 15
```

---

## 3. Architecture & Application State

### Dependencies
- `ratatui` — TUI rendering and widgets (`Table`, `List`, `Paragraph`, `Block`, `Layout`, `Clear`, `Popup`).
- `crossterm` — Terminal backend (raw mode, alternate screen, keyboard event polling).
- `serde` (`Serialize` derive added alongside `Deserialize` on `Person`, `Todo`, `Event`, and all enums in `src/lib.rs`).

### Screen States
The TUI operates as a full-screen view state machine with four primary screens:

```mermaid
stateDiagram-v2
    [*] --> TodoListView
    TodoListView --> MeetupsListView : m / Tab (view all meetups)
    MeetupsListView --> EventsListView : Tab (view all events)
    EventsListView --> PeopleListView : Tab (view all people; see SPEC-PEOPLE.md)
    PeopleListView --> TodoListView : Tab / Esc (return to TODOs)
    MeetupsListView --> TodoListView : t / m / Esc (return to TODOs)
    MeetupsListView --> [*] : q
    TodoListView --> PersonDetailView : Enter (open selected item's Person)
    PersonDetailView --> TodoListView : Esc / < (if unchanged, or via Save/Forget prompt)
    PersonDetailView --> FieldEditMode : Enter / e (edit focused field or item)
    FieldEditMode --> PersonDetailView : Enter / Esc (validates & updates draft)
    TodoListView --> NewPersonView : n (create new person file)
    NewPersonView --> TodoListView : Save / Cancel (Esc)
    TodoListView --> [*] : q
```

---

## 4. Screen 1: Main TODO List View (`TodoListView`)

### Data & Filtering
- By default (`todo_days == None`), the TUI loads and displays:
  - All TODO items across all loaded `Person` records
  - Upcoming person birthdays (next occurrence on or after `today`):
    - `Person` cell: `"🎂 <name>"` with white text on a magenta background
    - `Task` cell: `"Birthday (turning <age>)"` (or `"Birthday"` if birth year is omitted)
    - `How` cell: `"-"`
  - Followed by all people who do not have any TODO items or a birthday
- TODO and birthday rows come first, sorted in ascending chronological order by `date` (overdue items first, then items due soonest).
- People without any TODO items or birthday are listed after the TODO rows:
  - Sorted alphabetically by `person.name`
  - Showing **only** the `Person`, `Company`, and `Country` columns (`Date`, `How`, and `Task` are left empty)
  - Pressing `Enter` on a person row opens `PersonDetailView` for that person
- Row color coding relative to today's local date:
  - **Overdue** (`todo.date < today`): `Date` cell highlighted in bold red.
  - **Due today** (`todo.date == today`): `Date` cell highlighted in green.
  - **Future** (`todo.date > today`): `Date` cell highlighted in blue.
  - **Selected row**: Highlighted with a `DarkGray` background so red, green, blue, and yellow search highlights remain readable.
- When a search query is active (`/`), search runs across both TODO rows and people without TODO items, filtering case-insensitively (with ASCII letters also matching characters that transliterate to them via `deunicode`) where the query matches any of:
  - `person.name`
  - `person.company` (if present)
  - `todo.text` (for TODO rows)
- As the user types a search term (and while a filter is active), every matching span of the search query inside the `Person`, `Company`, and `Task` columns is highlighted (black bold text on yellow background).

### Layout
1. **Top Bar (Header)**:
   - Displays the current view title, total matching row count (`Showing: <N>`), counts of dated items by status (`Overdue: <N>` in bold red, `Today: <N>` in bold green, `Later: <N>` in bold blue), and the search bar (when active or holding a filter).
2. **Center Area (Table)**:
   - Full-width selectable table with columns:
     | Column | Width | Source |
     | :--- | :--- | :--- |
     | `Date` | 11 chars | `todo.date` (`YYYY.MM.DD`; red if overdue, green if due today, blue if in the future) |
     | `Person` | 20 chars | `person.name` |
     | `Company` | 16 chars | `person.company` (or `-`) |
     | `Country` | 14 chars | `person.country` (or `-`) |
     | `How` | 10 chars | `todo.how` (or `-`) |
     | `Task` | Remaining | `todo.text` |
   - The currently selected row is tracked using `TableState` and styled with a `DarkGray` background.
3. **Bottom Bar (Footer)**:
   - Keybinding hints: `↑/↓: Navigate | PgUp/PgDn: ±<page_size> | Enter: Details | /: Search | m/Tab: Meetups | a: New | d: Delete | h: Help | q: Quit`.

### Keybindings (`TodoListView`)

| Key | Action |
| :--- | :--- |
| `Up` / `k` | Move selection up one row. |
| `Down` / `j` | Move selection down one row. |
| `PageUp` | Move selection up `tui.page_size` rows (default `20`, clamped to the first row). |
| `PageDown` | Move selection down `tui.page_size` rows (default `20`, clamped to the last row). |
| `Home` | Jump selection to the first row. |
| `End` | Jump selection to the last row. |
| `Enter` | Open full-screen `PersonDetailView` for the selected row's `Person`, with focus initially placed on that specific `Todo` item. |
| `/` | Focus the search input bar. Typing filters the list live; `Up`/`Down`, `PageUp`/`PageDown`, and `Home`/`End` navigate the filtered list while in search mode; `Enter` keeps the filter and returns focus to the table; `Esc` clears the filter. |
| `m` / `Tab` | Switch to `MeetupsListView` to view all company meetups. |
| `p` | Open the **Postpone TODO** popup for the selected `Todo` item: choose a preset (`a`: +1d, `b`: +3d, `c`: +7d, `d`: +14d, `e`: +30d, or `Up`/`Down` + `Enter`) or type custom digits + `Enter` to add days to `max(today, todo.date)` and save immediately. |
| `a` | Open the `NewPersonView` form to create a new YAML file in `<cm>/people/`. |
| `d` | Open a **Confirm Delete Person** popup for the selected row's `Person` (no default action; requires pressing `y` to permanently delete the `.yaml` file or `n` / `Esc` to cancel). |
| `h` | Open/close a centered **Help** popup listing all keys and their actions for the current screen (available from any non-input screen; dismissed via `Esc`, `h`, `q`, `?`, or `Enter`). |
| `q` | Exit the TUI and restore the terminal. |
| `Esc` | If a search filter is active, clears the filter and restores the full list (does not quit the application). |

---

## 4b. Meetups List View (`MeetupsListView`)

Lists all meetups across all loaded `<cm>/companies/*.yaml` files (matching the `--meetups` CLI output), sorted in ascending order by `meetup.date`.

### Layout
1. **Top Bar (Header)**: Displays `CRM Meetups | Total: <N>`.
2. **Center Area (Table)**: 3-column selectable table (`Date`, `Group`, `Company`), with the selected row highlighted using a `DarkGray` background.
3. **Bottom Bar (Footer)**: `↑/↓: Navigate | PgUp/PgDn: ±<page_size> | t/m/Tab/Esc: TODOs | h: Help | q: Quit`.

### Keybindings (`MeetupsListView`)

| Key | Action |
| :--- | :--- |
| `Up` / `k` | Move selection up one row. |
| `Down` / `j` | Move selection down one row. |
| `PageUp` | Move selection up `tui.page_size` rows (clamped to the first row). |
| `PageDown` | Move selection down `tui.page_size` rows (clamped to the last row). |
| `Home` | Jump selection to the first row. |
| `End` | Jump selection to the last row. |
| `t` / `m` / `Tab` / `Esc` | Switch back to `TodoListView`. |
| `h` | Open/close the **Help** popup window. |
| `q` | Exit the TUI and restore the terminal. |

---

## 5. Screen 2: Person Detail & Edit View (`PersonDetailView`)

When the user presses `Enter` on a row in `TodoListView`, the screen switches to `PersonDetailView`, displaying the entire `Person` record and focusing the selected `Todo` entry.

### Layout
The full-screen view is divided into navigable sections:
1. **Header**: Shows `person.name`, `person.status`, and the underlying file path (`person.filename`).
2. **Profile & Metadata Section** (2-column grid of fields):
   - **Identity & Location**:
     - `name` (required)
     - `birthday` (`YYYY-MM-DD` or `MM-DD`)
     - `title`
     - `company`
     - `status` (required, Enum)
     - `city` (from `[locations].cities`)
     - `state` (from `[locations].states`)
     - `country` (required, from `[locations].countries`)
   - **Links**:
     - `home`
     - `linkedin`
     - `github`
     - `gitlab`
     - `crates`
   - **Tags (Multi-select Lists)**:
     - `technologies` (from `[people].technologies`)
     - `relationships`
     - `languages` (from `[people].languages`)
   - **Comment**: `comment` (free-form text).
3. **TODOs & Events Section (`person.todo` and `person.events`)**:
   - Combined chronological list of all `Todo` and `Event` entries (`date`, `how`, `text`), sorted together **oldest first** by `date`.
   - Entries are prefixed with `[TODO] ` or `[EVENT]` using the same tag width so the date and subsequent values align vertically.
   - `Todo` dates are color-coded the same way as the main list (red if overdue, green if due today, blue if in the future), and multi-line or wrapped items indent the 2nd and subsequent lines to align with the start of `text` on the first line.
   - Initially focused on the `Todo` item that was selected in `TodoListView`.
5. **Footer / Status Bar**:
   - Displays mode indicator (`VIEW` vs `EDIT`), transient status messages (e.g. `Item deleted.`, cleared on the next key press), and context-sensitive keybindings.
   - Errors (including unmapped/invalid key presses in non-input views) are displayed in a centered **Error** popup window in the middle of the screen and dismissed with `Esc`.

### Navigation & Editing Behavior

#### View Mode Keybindings
| Key | Action |
| :--- | :--- |
| `Up` / `Down` (`j` / `k`) | Move focus between fields and list items. |
| `PageUp` / `PageDown` | Move focus up/down `tui.page_size` items (clamped to first/last item). |
| `Home` / `End` | Jump focus to the first / last item. |
| `Tab` / `Shift+Tab` | Jump between sections (Metadata → TODOs → Events). |
| `Enter` / `e` | Enter **Edit Mode** for the currently focused field, `Todo`, or `Event`. |
| `a` | Add a new item to the currently focused list section (`todo` or `events`) and immediately enter **Edit Mode** for it. |
| `d` | Delete the currently focused `Todo` or `Event` item from the draft (with `y/n` confirmation). |
| `x` | **Complete TODO quick action** (when focused on a `Todo` item): moves the focused `Todo` item into `person.events` keeping its `date`, `how`, and `text` (opening Edit Mode on the new event so the user can refine the note), removes the item from `person.todo`, and updates the draft when leaving Edit Mode. |
| `p` | Open the **Postpone TODO** popup for the focused `Todo` item, shifting its date to `max(today, todo.date) + N days`, re-sorting, and saving immediately. |
| `Ctrl+S` | Validate and save changes to the `.yaml` file, then return to `TodoListView` (stays on `PersonDetailView` with an error popup if validation/saving fails). |
| `Esc` / `<` | If there are unsaved changes, opens an **Unsaved Person** confirmation popup (**Save before closing** (`s`), **Keep editing** (`Esc`), **Forget about it** (`f`)); if unchanged, returns immediately to `TodoListView`. |

#### Edit Mode & Input Widgets
Depending on the type of the focused field, entering **Edit Mode** presents an appropriate widget:
- **Text Fields** (`name`, `birthday`, `title`, `company`, `home`, `linkedin`, `github`, `gitlab`, `crates`, `todo.text`, `event.text`, `todo.date`, `event.date`):
  - Inline text input cursor supporting character insertion, `Backspace`, `Delete`, `Left`/`Right`, `Home`/`End`.
- **Multi-Line Comment Field** (`comment`):
  - Powered by `tui-textarea::TextArea`: `Enter` inserts a newline, `Up`/`Down`/`Left`/`Right`/`Home`/`End` navigate across lines, `Ctrl+S` saves & closes, and `Esc` closes immediately if unchanged (or opens the confirmation popup if modified).
- **Single-Value Picker Fields** (`status`, `city`, `state`, `country`, `todo.how`, `event.how`):
  - Filterable popup picker listing all valid enum variants (or configured `[locations]` entries for `city`, `state`, and `country`), plus `<None>` for optional fields (`city`, `state`, `how`).
  - Typing filters options; `Up`/`Down` selects; `Enter` confirms selection and exits Edit Mode.
- **Multi-Value Lists** (`technologies`, `relationships`, `languages`):
  - Multi-select checklist popup of all valid variants (or configured `[people].technologies` / `[people].languages` entries).
  - `Space` toggles a variant on/off; `Enter` or `Esc` exits Edit Mode and updates the draft.
- **Unified Item Editor (`Edit Item`)** (`Todo` and `Event` items):
  - Displays:
    - `Status` (`TODO` or `DONE`, defaulting to `TODO` for new TODOs)
    - `Date` (`YYYY.MM.DD`)
    - `How` (`Channel`)
    - `Text` (powered by `tui-textarea::TextArea`)
  - Keybindings & editing:
    - In `Text`, `Enter` inserts a newline and `Up`/`Down`/`Left`/`Right`/`Home`/`End` navigate across lines
    - `Ctrl+S` saves & closes from any field
    - `Esc` closes immediately if no changes were made, or opens the **Unsaved Item** confirmation popup (**Save before closing**, **Keep editing**, **Forget about it**) if modified
    - Active `Date` field shows a `|` cursor marker with `Left`/`Right`/`Home`/`End`/`Delete`/`Backspace` editing
    - `Tab` / `Shift+Tab` cycles fields (`Status` → `Date` → `How` → `Text`)
    - On `Status`, `Up`/`Down`/`Left`/`Right`/`Space` (or `t`/`d`) toggles between `TODO` and `DONE`; saving with `DONE` stores the item in `person.events` (moving it from `person.todo` if it was a TODO)

#### Validation in Edit Mode & Saving on Leaving Person Page
When the user leaves **Edit Mode** (by pressing `Enter` or `Esc` after editing a field, `Todo`, or `Event`), the TUI validates and updates the in-memory draft without auto-saving to disk:
1. **Validation**:
   - Required strings (`name`) must be non-empty.
   - Optional `birthday`, when set, must be a valid calendar date in `YYYY-MM-DD` or `MM-DD` format.
   - `country` must be `Some(...)` and present in `[locations].countries`; optional `state` and `city`, when set, must be present in `[locations].states` and `[locations].cities`.
   - `todo.date` must parse as a valid `%Y.%m.%d` date via `chrono::NaiveDate::parse_from_str`, and `person.todo` is kept sorted in ascending chronological order by date.
   - `event.date` must parse as a valid `%Y.%m.%d` date, must **not** be in the future (`<= Local::now().date_naive()`), and `person.events` is kept sorted in ascending chronological order by date.
   - When committing a `Todo` or `Event` in `ItemEditor`, `text` must contain at least 5 visible (non-whitespace) characters, and `how` must have a valid `Channel` selected (`Some(...)`); otherwise it is not committed (`Ctrl+S` shows an error popup dismissed via `Esc`, and `Esc` in `ItemEditor` cancels/reverts the item).
2. **Error Handling**:
   - If validation or saving fails, the TUI displays a centered **Error** popup window in the middle of the screen; pressing `Esc` dismisses the error popup (and pressing `Esc` again in Edit Mode reverts the invalid edit).
3. **Persistence**:
   - Changes to an existing `Person` are **not** auto-saved on each field edit.
   - When leaving `PersonDetailView` (`Esc` or `<`), if the draft differs from the loaded `Person`, the TUI opens the **Unsaved Person** confirmation popup with **Save before closing** (`s`), **Keep editing** (`Esc`), and **Forget about it** (`f`); choosing **Save before closing** validates, serializes to YAML via `serde_yml::to_string`, and writes atomically to `person.filename` before returning to `TodoListView` (if saving fails, an error popup is shown and the user stays on `PersonDetailView`).
   - Explicit `Ctrl+S` in `PersonDetailView` validates, saves the current draft to `person.filename`, and returns to `TodoListView` (or stays on `PersonDetailView` with an error popup if saving fails).

---

## 6. Screen 3: Create New Person View (`NewPersonView`)

Pressing `a` in `TodoListView` opens a full-screen form for creating a new YAML file in `<cm>/people/`.

### Form Fields & Defaults
| Field | Initial Value | Validation Requirement |
| :--- | :--- | :--- |
| `name` | `""` | Non-empty string. |
| `filename` (stem) | Auto-derived from `name` | Must match `^[a-z-]+\.yaml$`, cannot be `skeleton.yaml`, and must not already exist in `<cm>/people/`. |
| `country` | `None` | **Required** (`Some(Country)` must be selected). |
| `linkedin` | `None` | Optional. |
| `status` | `Status::Active` | **Required** (defaults to `Active`). |
| Optional fields | `None` / `[]` | Editable using the same widgets as `PersonDetailView`. |

### Filename Auto-Generation Rule
- While the user edits `name` (unless `filename` has been manually overridden):
  1. Transliterate `name` to ASCII using `deunicode` and convert to ASCII lowercase.
  2. Replace any sequence of non-`[a-z]` characters with a single `-`.
  3. Trim leading and trailing `-` characters.
  4. Append `.yaml` (e.g., `"Alice Smith"` → `"alice-smith.yaml"`).
- The user can also focus and edit the `filename` field directly.

### Saving a New Person
- When the user finishes editing and triggers Save (or leaves the form's edit flow via the `Save` action / `Ctrl+S`):
  1. Validates `filename` against `^[a-z-]+\.yaml$` and checks `!Path::new(&full_path).exists()`.
  2. Validates all required `Person` fields (`name`, `country`, `status`) and any `todo`/`events` dates.
  3. Writes the serialized YAML to `<cm>/people/<filename>`.
  4. Appends the new `Person` to the in-memory `Vec<Person>` and transitions to `PersonDetailView` (or back to `TodoListView`).
- Pressing `Esc` in `NewPersonView` opens an **Unsaved New Person** confirmation popup with three choices: **Save before closing** (`s` or `Enter` on option 1), **Keep editing** (`Esc` or `Enter` on option 2), and **Forget about it** (`f` or `Enter` on option 3, discarding the draft and returning to `TodoListView`).

---

## 7. YAML Serialization Rules

To ensure files created or modified by the TUI remain 100% compatible with `read_people` and `#[serde(deny_unknown_fields)]`:

1. **`Serialize` Derive**:
   - `serde::Serialize` is derived on `Relationship`, `Status`, `Channel`, `Event`, `Todo`, and `Person` in `src/lib.rs` (`city`, `state`, `country`, `languages`, and `technologies` entries are serialized directly as strings).
2. **Exclude Runtime-Only `filename`**:
   - Annotate `Person::filename` with `#[serde(skip_serializing)]` so the file path is never written into the YAML content.
3. **Include Empty & Optional Fields**:
   - All fields are always written to the YAML file so every saved `Person` file has the complete schema.
   - `None` optional fields are written with an empty value after the colon (e.g., `home:`, `title:`) rather than `null`, while empty list fields (`technologies`, `languages`, `events`, `todo`) are written as `[]`.
4. **Hard-Coded Field Order**:
   - Saved `Person` YAML files emit top-level keys in the following fixed order (matching `Person`'s struct field order in `src/lib.rs`):
     - `name`
     - `birthday`
     - `home`
     - `linkedin`
     - `title`
     - `company`
     - `city`
     - `state`
     - `country`
     - `github`
     - `gitlab`
     - `crates`
     - `comment`
     - `technologies`
     - `languages`
     - `relationships`
     - `events`
     - `status`
     - `todo`
5. **List Indentation**:
   - YAML sequence items under `technologies`, `languages`, `relationships`, `events`, and `todo` are indented by 2 spaces (e.g., `  - Rust`, `  - date: ...` with nested keys at 4 spaces).
