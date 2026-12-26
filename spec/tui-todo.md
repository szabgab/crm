# Main TODO List View Specification (`spec/tui-todo.md`)

## 1. Overview

`TodoListView` (`Screen::TodoList`, implemented in `src/tui-todo.rs`) is the default landing screen of the CRM TUI, showing due TODO items, upcoming birthdays, and people without TODO items or birthdays.

---

## 2. Data & Filtering

- By default (`todo_days == None`), the TUI loads and displays:
  - All TODO items across all loaded `Person` records
  - All standalone `Item` records from `<cm>/items/` with `status: todo` (displaying `"-"` for `Person`, `Company`, and `Country`)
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

---

## 3. Layout

1. **Top Bar (Header)**:
   - Displays the current view title, total matching row count (`Showing: <N>`), counts of dated items by status (`Overdue: <N>` in bold red, `Today: <N>` in bold green, `Later: <N>` in bold blue), and the search bar (when active or holding a filter).
2. **Center Area (Table)**:
   - Full-width selectable table with columns:
     | Column | Width | Source |
     | :--- | :--- | :--- |
     | `Date` | 11 chars | `todo.date` (`YYYY.MM.DD`; red if overdue, green if due today, blue if in the future) |
     | `Person` | 20 chars | `person.name` |
     | `Company` | 16 chars | Resolved `Company::name` prefixed with `🏢 ` when `person.company` matches a loaded company file, raw free-text string otherwise (or `-`) |
     | `Country` | 14 chars | `person.country` (or `-`) |
     | `How` | 10 chars | `todo.how` (or `-`) |
     | `Task` | Remaining | `todo.text` |
   - The currently selected row is tracked using `TableState` and styled with a `DarkGray` background.
3. **Bottom Bar (Footer)**:
   - Keybinding hints: `↑/↓: Navigate | PgUp/PgDn: ±<page_size> | Enter: Details | /: Search | m/Tab: Meetups | Ctrl+A: New | Del: Delete | h: Help | q: Quit`.

---

## 4. Keybindings (`TodoListView`)

See [spec/tui-todo-keys.md](tui-todo-keys.md).
