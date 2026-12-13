# TUI Config Editor Specification (`spec/tui-config.md`)

## 1. Overview

`ConfigView` (`Screen::Config`, implemented in `src/tui-config.rs`) is a dedicated TUI screen for viewing and editing `<cm>/config.toml` (`tui`, `locations`, and `people` sections).

---

## 2. Entry & Exit

- **Entry**:
  - Pressing `Alt+c` from any list view (see `spec/tui.md`) opens `ConfigView` and records the originating screen so `Esc` / save returns to it.
- **Saving (`Ctrl+S`)**:
  - Validates `tui.page_size` (`>= 1`) and all list fields.
  - Applies any pending renames to affected `Person` records, validates them, and saves their `<cm>/people/*.yaml` files.
  - Serializes the updated `Config` with `toml::to_string_pretty` and writes `<cm>/config.toml` atomically (creating it if missing; TOML comments are not preserved).
  - Updates `App::tui_config`, `App::locations`, `App::people_config`, and `App::people`, then returns to the originating list view with a status message.
- **Closing (`Esc`)**:
  - If there are no unsaved changes (and no pending renames), returns immediately to the originating list view.
  - If there are unsaved changes, opens an **Unsaved Config** confirmation popup with three choices:
    - `s` / `Enter` on option 1: **Save before closing** (runs the save flow and returns on success, or displays an error and stays in `ConfigView`).
    - `Esc` / `Enter` on option 2: **Keep editing** (closes popup and stays in `ConfigView`).
    - `f` / `Enter` on option 3: **Forget about it** (discards draft changes and returns to the originating list view).

---

## 3. Main `ConfigView` Screen

- Displays the 9 configurable fields as a selectable list:
  - `tui.page_size`: integer `usize >= 1`
  - `locations.countries`: item count and preview
  - `locations.states`: item count and preview
  - `locations.cities`: item count and preview
  - `people.languages`: item count and preview
  - `people.technologies`: item count and preview
  - `people.relationships`: item count and preview
  - `people.channels`: item count and preview
  - `people.statuses`: item count and preview
- Navigation & Actions:
  - `Up` / `k`, `Down` / `j`: Move selection up/down.
  - `Home` / `End`: Jump to first/last field.
  - `Enter` / `e`:
    - On `tui.page_size`: opens a single-line text input modal; validates a positive integer (`>= 1`).
    - On any of the 5 list fields: opens the **Config List Editor** for that field.
  - `Ctrl+S`: Save `<cm>/config.toml` (and any renamed values in `people/*.yaml`) and return.
  - `Esc`: Return to originating list (or prompt if unsaved changes exist).
  - `h`: Open/close the Help popup.
  - `q`: Quit the application.

---

## 4. Config List Editor (`countries`, `states`, `cities`, `languages`, `technologies`)

- Displays items sorted alphabetically (case-insensitively, with exact-string tiebreak).
- Navigation & Filtering:
  - `Up` / `k`, `Down` / `j`: Move selection up/down.
  - `PageUp` / `PageDown`: Jump `tui.page_size` items up/down.
  - `Home` / `End`: Jump to first/last item.
  - `/`: Activate live case-insensitive filter (with `deunicode` matching and substring highlighting); `Enter` applies filter, `Esc` clears filter.
  - `Esc`: Close the list editor (or clear active filter first) and return to `ConfigView`.
- Editing Actions:
  - `Ctrl+A`: Open a text input modal to add a new value. Trims whitespace; rejects empty strings and duplicate entries; keeps list sorted.
  - `Enter` / `e`: Open a text input modal to rename the selected value. Trims whitespace; rejects empty strings and duplicate entries; keeps list sorted. Records the rename so saving `ConfigView` updates all `Person` records referencing the old value.
  - Text input modals (`page_size` and list item add/rename) support `Ctrl+C` (copy), `Ctrl+X` (cut), `Ctrl+V` / `Ctrl+Y` (paste via shared app-level clipboard), and terminal bracketed paste (`Event::Paste`).
  - `d`: Delete the selected value.
    - Checks all loaded `Person` records in `App::people` for references to that value in the corresponding field (`country`, `state`, `city`, `languages`, or `technologies`).
    - If any `Person` uses the value, deletion is **blocked** and an error popup explains how many people reference it.
    - If unused, removes the value from the draft list.
