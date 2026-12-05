# Companies Listing View Specification (`spec/tui-companies.md`)

## 1. Overview

`CompaniesListView` (`Screen::CompaniesList`, implemented in `src/tui-companies.rs`) is a dedicated TUI screen listing all `Company` records loaded from `<cm>/companies/*.yaml`.

---

## 2. Data, Sorting & Filtering

- Displays one row per loaded `Company`, sorted alphabetically by `company.name` (with `url` as tiebreaker).
- Columns displayed for each company:
  - `Name`: `company.name`
  - `URL`: `company.url`
  - `Address`: `company.address` (or `-` if unset)
  - `Meetups`: `company.meetups.len()` (number of meetups for the company)
  - `Comments`: `company.comments` (or `""` if unset)
- **Live filtering**:
  - Pressing `/` activates live filter mode (`Search: <query>_`).
  - Matches case-insensitively (including ASCII transliteration via `deunicode`) against `company.name`, `company.url`, `company.address`, and `company.comments`.
  - Matching substrings inside `Name`, `URL`, `Address`, and `Comments` are highlighted (black bold text on yellow background).

---

## 3. Layout

1. **Top Bar (Header)**:
   - Displays `CRM Companies | Showing: <N>` along with the active/applied filter when present.
2. **Center Area (Table)**:
   - Full-width selectable table titled `Companies` with columns:
     - `Name` (24 chars)
     - `URL` (30 chars)
     - `Address` (24 chars)
     - `Meetups` (7 chars)
     - `Comments` (remaining width, min 16 chars)
   - Selected row is tracked in `App::companies_table_state` and styled with a `DarkGray` background.
3. **Bottom Bar (Footer)**:
   - Displays status messages, filter input hints when active, or navigation keybinding hints.

---

## 4. Navigation & Keybindings (`CompaniesListView`)

- Reached via `Tab` / `Shift+Tab` in the list-view cycle (see `spec/tui.md`).
- `Up` / `k`: Move selection up one row.
- `Down` / `j`: Move selection down one row.
- `PageUp` / `PageDown`: Jump `tui.page_size` rows up/down (clamped to bounds).
- `Home` / `End`: Jump to the first / last row.
- `Enter`: Open `CompanyDetailView` for the selected company (see `spec/tui-company.md`).
- `Ctrl+A`: Open `NewCompanyView` to add a new company (see `spec/tui-company.md`).
- `/`: Activate live filter input (`Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` navigate while typing; `Enter` applies; `Esc` clears).
- `Esc`: Clear an active filter, or return to `TodoListView` if no filter is active.
- `Tab` / `Shift+Tab`: Switch to the next / previous list view (see `spec/tui.md`).
- `h`: Open/close the Help popup.
- `q` / `Ctrl+C`: Quit the application.
