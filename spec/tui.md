# CRM Ratatui TUI Specification (`spec/tui.md`)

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

Launching the interactive Ratatui TUI (loading **all** TODO items) is the **default behavior** when `crm` is invoked with no command-line parameters (see [spec/cli.md](cli.md) for all CLI flags and invocation examples).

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
    MeetupsListView --> CompaniesListView : Tab (view all companies)
    CompaniesListView --> EventsListView : Tab (view all events)
    EventsListView --> PeopleListView : Tab (view all people; see spec/tui-people.md)
    PeopleListView --> TodoListView : Tab / Esc (return to TODOs)
    MeetupsListView --> TodoListView : t / m (return to TODOs)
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

See `spec/tui-todo.md` for the full specification of `TodoListView` (data, filtering, layout, and keybindings).

---

## 4b. Meetups List View (`MeetupsListView`)

See `spec/tui-meetups.md` for the full specification of `MeetupsListView` (implemented in `src/tui-meetups.rs`).

## 4c. Google Contacts List & Detail Views (`GoogleContactsListView`, `GoogleContactDetailView`)

See `spec/tui-google.md` for the full specification of `GoogleContactsListView` and the read-only `GoogleContactDetailView` (implemented in `src/tui-google.rs`).

### List View Switcher (`Ctrl+G`)
- Pressing `Ctrl+G` on any list view (`TodoListView`, `MeetupsListView`, `CompaniesListView`, `EventsListView`, `PeopleListView`, `GoogleContactsListView`) opens a centered **Go to View** popup listing all list views with hotkeys:
  - `[t] TODOs`
  - `[m] Meetups`
  - `[c] Companies`
  - `[e] Events`
  - `[p] People`
  - `[g] Google Contacts`
- `Up` / `Down`: Move selection in the popup list.
- `Enter`: Switch to the selected list view and close the popup.
- `t` / `m` / `c` / `e` / `p` / `g`: Immediately switch to the corresponding list view and close the popup.
- `Esc`: Close the popup without switching views.

---

## 5. Screen 2: Person Detail & Edit View (`PersonDetailView`)

Implemented in `src/tui-person.rs`. When the user presses `Enter` on a row in `TodoListView`, the screen switches to `PersonDetailView`, displaying the entire `Person` record and focusing the selected `Todo` entry.

### Layout
The full-screen view is divided into navigable sections:
1. **Header**: Shows `person.name`, `person.status`, and the underlying file path (`person.filename`).
2. **Profile & Metadata Section** (2-column grid of fields):
   - **Identity & Location**:
     - `name` (required)
     - `birthday` (`YYYY-MM-DD` or `MM-DD`)
     - `title`
     - `company` (when mapped to a company file, prefixes the value with `🏢 `, and if the company has a non-empty `url`, displays `🏢 <name> (<url>)`)
     - `status` (required, from `[people].statuses`)
     - `city` (from `[locations].cities`)
     - `state` (from `[locations].states`)
     - `country` (required, from `[locations].countries`)
   - **Links**:
     - `home`
     - `linkedin`
     - `github`
     - `gitlab`
     - `crates`
     - `facebook`
   - **Tags (Multi-select Lists)**:
     - `technologies` (from `[people].technologies`)
     - `relationships`
     - `languages` (from `[people].languages`)
   - **Comment**: `comment` (free-form text; multi-line or wrapped lines indent to align with the start of the comment text on the first line).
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
| `Ctrl+A` | Add a new item to the currently focused list section (`todo` or `events`) and immediately enter **Edit Mode** for it. |
| `d` | Delete the currently focused `Todo` or `Event` item from the draft (with `y/n` confirmation). |
| `x` | **Complete TODO quick action** (when focused on a `Todo` item): moves the focused `Todo` item into `person.events` keeping its `date`, `how`, and `text` (opening Edit Mode on the new event so the user can refine the note), removes the item from `person.todo`, and updates the draft when leaving Edit Mode. |
| `p` | Open the **Postpone TODO** popup for the focused `Todo` item, shifting its date to `max(today, todo.date) + N days`, re-sorting, and saving immediately. |
| `Ctrl+S` | Validate and save changes to the `.yaml` file, then return to `TodoListView` (stays on `PersonDetailView` with an error popup if validation/saving fails). |
| `Esc` / `<` | If there are unsaved changes, opens an **Unsaved Person** confirmation popup (**Save before closing** (`s`), **Keep editing** (`Esc`), **Forget about it** (`f`)); if unchanged, returns immediately to `TodoListView`. |

#### Edit Mode & Input Widgets
Depending on the type of the focused field, entering **Edit Mode** presents an appropriate widget:
- **Text Fields** (`name`, `birthday`, `title`, `home`, `linkedin`, `github`, `gitlab`, `crates`, `facebook`, `todo.text`, `event.text`, `todo.date`, `event.date`):
  - Inline text input cursor supporting character insertion, `Backspace`, `Delete`, `Left`/`Right`, `Home`/`End`.
  - Clipboard & paste support:
    - `Ctrl+C`: Copy the entire field value to the app-level clipboard.
    - `Ctrl+X`: Cut the entire field value to the app-level clipboard and clear the field.
    - `Ctrl+V` / `Ctrl+Y`: Paste from the app-level clipboard at the cursor (newlines normalized to spaces).
    - Terminal bracketed paste (`Event::Paste`): Insert pasted OS clipboard text at the cursor (newlines normalized to spaces).
    - Other `Ctrl+...` and `Alt+...` combinations are ignored so they do not insert stray characters.
- **Company Field** (`company`):
  - Filterable company picker / free-text modal listing `<None / Clear>` (when filter is empty), loaded companies from `<cm>/companies/*.yaml` (storing the company's `<slug>.yaml` filename while displaying `Company::name`), and a `Use free text` option so arbitrary company names can still be entered.
  - Pressing `Ctrl+A` inside the company picker opens `NewCompanyView` (`spec/tui-company.md`) to add a new company, and returns to the originating `PersonDetailView` / `NewPersonView` company picker (with the new company highlighted) once saved or canceled.
- **Multi-Line Comment Field** (`comment`):
  - Powered by `tui-textarea::TextArea`: `Enter` inserts a newline, `Up`/`Down`/`Left`/`Right`/`Home`/`End` navigate across lines, `Ctrl+S` saves & closes, and `Esc` closes immediately if unchanged (or opens the confirmation popup if modified).
  - Text copied (`Ctrl+C`) or cut (`Ctrl+X`) in any `TextArea` is stored in the shared app-level clipboard so it can be pasted (`Ctrl+V` or `Ctrl+Y`) into any `TextArea` or single-line text input, and terminal bracketed paste (`Event::Paste`) inserts text at the cursor.
- **Single-Value Picker Fields** (`status`, `city`, `state`, `country`, `todo.how`, `event.how`):
  - Filterable popup picker listing all valid configured entries (`[people].statuses` for `status`, `[locations]` for `city`, `state`, and `country`), plus `<None>` for optional fields (`city`, `state`).
  - Typing filters options; `Up`/`Down`/`PageUp`/`PageDown` selects; `Enter` confirms selection and exits Edit Mode.
- **Multi-Value Lists** (`technologies`, `relationships`, `languages`):
  - Multi-select checklist popup of all configured entries (`[people].technologies`, `[people].relationships`, `[people].languages`).
  - `Up`/`Down`/`j`/`k`/`PageUp`/`PageDown` moves selection; `Space` toggles an entry on/off; `Enter` or `Esc` exits Edit Mode and updates the draft.
- **Unified Item Editor (`Edit Item`)** (`Todo` and `Event` items):
  - Displays:
    - `Status` (`TODO` or `DONE`, defaulting to `TODO` for new TODOs)
    - `Date` (`YYYY.MM.DD`)
    - `How` (`[people].channels`)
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
   - When committing a `Todo` or `Event` in `ItemEditor`, `text` must contain at least 5 visible (non-whitespace) characters, and `how` must have a valid channel selected (`Some(...)` from `[people].channels`); otherwise it is not committed (`Ctrl+S` shows an error popup dismissed via `Esc`, and `Esc` in `ItemEditor` cancels/reverts the item).
2. **Error Handling**:
   - If validation or saving fails, the TUI displays a centered **Error** popup window in the middle of the screen; pressing `Esc` dismisses the error popup (and pressing `Esc` again in Edit Mode reverts the invalid edit).
3. **Persistence**:
   - Changes to an existing `Person` are **not** auto-saved on each field edit.
   - When leaving `PersonDetailView` (`Esc` or `<`), if the draft differs from the loaded `Person`, the TUI opens the **Unsaved Person** confirmation popup with **Save before closing** (`s`), **Keep editing** (`Esc`), and **Forget about it** (`f`); choosing **Save before closing** validates, serializes to YAML via `serde_yml::to_string`, and writes atomically to `person.filename` before returning to `TodoListView` (if saving fails, an error popup is shown and the user stays on `PersonDetailView`).
   - Explicit `Ctrl+S` in `PersonDetailView` validates, saves the current draft to `person.filename`, and returns to `TodoListView` (or stays on `PersonDetailView` with an error popup if saving fails).

---

## 6. Screen 3: Create New Person View (`NewPersonView`)

Implemented in `src/tui-person.rs`. Pressing `Ctrl+A` in `TodoListView` opens a full-screen form for creating a new YAML file in `<cm>/people/`.

### Form Fields & Defaults
| Field | Initial Value | Validation Requirement |
| :--- | :--- | :--- |
| `name` | `""` | Non-empty string. |
| `filename` (stem) | Auto-derived from `name` | Must match `^[a-z-]+\.yaml$`, cannot be `skeleton.yaml`, and must not already exist in `<cm>/people/`. |
| `country` | `None` | **Required** (`Some(Country)` must be selected). |
| `linkedin` | `None` | Optional. |
| `status` | `"Active"` | **Required** (defaults to `"Active"`). |
| Optional fields | `None` / `[]` | Editable using the same widgets as `PersonDetailView`. |

### Filename Auto-Generation Rule
- While the user edits `name` (unless `filename` has been manually overridden):
  1. Transliterate `name` to ASCII using `deunicode` and convert to ASCII lowercase.
  2. Replace any sequence of non-`[a-z]` characters with a single `-`.
  3. Trim leading and trailing `-` characters.
  4. Append `.yaml` (e.g., `"Alice Smith"` → `"alice-smith.yaml"`).
- The user can also focus and edit the `filename` field directly.
- Immediately after committing `name` or `filename` in `NewPersonView`, if `<cm>/people/<filename>` already exists, a **Person Already Exists** popup is shown with three choices:
  - **View existing person** (`v` or `Enter` on option 1): opens `PersonDetailView` for the existing person so the user can inspect their details (leaving `PersonDetailView` returns to `NewPersonView`).
  - **Keep editing new person** (`Esc` or `Enter` on option 2): closes the popup and stays in `NewPersonView`.
  - **Forget about it** (`f` or `Enter` on option 3): discards the new person draft and returns to `TodoListView`.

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
   - `serde::Serialize` is derived on `Event`, `Todo`, and `Person` in `src/lib.rs` (`city`, `state`, `country`, `languages`, `technologies`, `relationships`, `status`, and `how` entries are serialized directly as strings).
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
     - `facebook`
     - `comment`
     - `technologies`
     - `languages`
     - `relationships`
     - `events`
     - `status`
     - `todo`
5. **List Indentation**:
   - YAML sequence items under `technologies`, `languages`, `relationships`, `events`, and `todo` are indented by 2 spaces (e.g., `  - Rust`, `  - date: ...` with nested keys at 4 spaces).
