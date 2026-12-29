# People Listing View Specification (`spec/tui-people.md`)

## 1. Overview

`PeopleListView` (`Screen::PeopleList`, implemented in `src/tui-people.rs`) is a dedicated TUI screen listing only `Person` records loaded from `<cm>/people/*.yaml`.

---

## 2. Data, Sorting & Filtering

- Displays one row per loaded `Person`, sorted alphabetically by `person.name` (with `company` and `country` as tiebreakers).
- Columns displayed for each person:
  - `🎂`: `🎂` when `person.birthday` is set (including partial `MM-DD` birthdays), empty otherwise
  - `FB`: `✓` when `person.facebook` is set, empty otherwise
  - `LI`: `✓` when `person.linkedin` is set, empty otherwise
  - `Name`: `person.name`
  - `Company`: resolved `Company::name` prefixed with `🏢 ` when `person.company` matches a loaded company filename, or the raw `person.company` string (or `-` if unset)
  - `Country`: `person.country` (or `-` if unset)
  - `Status`: `person.status` (configured under `[people].statuses`)
  - `How`:
    - The `how` field of the person's next `Todo` item (earliest `date`),
    - Or, if the person has no `Todo` items, the `how` field of the person's last `Event` item (latest `date`),
    - Or empty (`""`) if the person has neither `Todo` nor `Event` items.
- **Name, Country & Status filtering**:
  - Pressing `/` activates live filter mode (`Name/Country/Status Search: <query>_`).
  - Matches case-insensitively (including ASCII transliteration via `deunicode`) against `person.name`, `person.country`, or `person.status`.
  - Matching substrings inside the `Name`, `Country`, and `Status` columns are highlighted (black bold text on yellow background).

---

## 3. Layout

1. **Top Bar (Header)**:
   - Displays `CRM People | Showing: <N>` along with the active/applied name/country/status filter when present.
2. **Center Area (Table)**:
   - Full-width selectable table titled `People` with columns:
     - `🎂` (2 chars)
     - `FB` (2 chars)
     - `LI` (2 chars)
     - `Name` (24 chars)
     - `Company` (22 chars)
     - `Country` (18 chars)
     - `Status` (10 chars)
     - `How` (remaining width)
   - Selected row is tracked in `App::people_table_state` and styled with a `DarkGray` background.
3. **Bottom Bar (Footer)**:
   - Displays status messages, filter input hints when active, or navigation keybinding hints.

---

## 4. Navigation & Keybindings (`PeopleListView`)

- Reached via `Tab` / `Shift+Tab` in the list-view cycle (see `spec/tui.md`).
- See [spec/tui-people-keys.md](tui-people-keys.md).
