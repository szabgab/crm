# Meetups / Companies Listing View Specification (`spec/tui-meetups.md`)

## 1. Overview

`MeetupsListView` (`Screen::MeetupsList`, implemented in `src/tui-meetups.rs`) lists all meetups across all loaded `<cm>/companies/*.yaml` files (matching the `--meetups` CLI output), sorted in ascending order by `meetup.date` (with `group` and `company_name` as tiebreakers).

---

## 2. Layout

1. **Top Bar (Header)**:
   - Displays `CRM Meetups | Total: <N>`.
2. **Center Area (Table)**:
   - 3-column selectable table titled `Meetups`:
     - `Date` (12 chars)
     - `Group` (24 chars)
     - `Company` (remaining width, min 20 chars)
   - Selected row is tracked in `App::meetups_table_state` and highlighted with a `DarkGray` background.
3. **Bottom Bar (Footer)**:
   - Displays `↑/↓: Navigate | PgUp/PgDn: ±<page_size> | t/m: TODOs | Tab: Next | h: Help | q: Quit`.

---

## 3. Navigation & Keybindings (`MeetupsListView`)

- Reached via `m` from `TodoListView`, or via `Tab` / `Shift+Tab` in the list-view cycle (see `spec/tui.md`).
- See [spec/tui-meetups-keys.md](tui-meetups-keys.md).
