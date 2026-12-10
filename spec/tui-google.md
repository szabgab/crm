

# Google Contacts List View (`GoogleContactsListView`)

Implemented in `src/tui-google.rs`.

## Data Source (Read-Only)
- Loaded from `google/contacts.csv` inside the CRM data directory passed on the command line (`<cm>/google/contacts.csv`).
- Reads the CSV file in read-only mode; the CSV file is never modified by `crm`.
- If `<cm>/google/contacts.csv` does not exist, the list is empty.
- CSV header:
```
First Name,Middle Name,Last Name,Phonetic First Name,Phonetic Middle Name,Phonetic Last Name,Name Prefix,Name Suffix,Nickname,File As,Organization Name,Organization Title,Organization Department,Birthday,Notes,Photo,Labels,E-mail 1 - Label,E-mail 1 - Value,E-mail 2 - Label,E-mail 2 - Value,E-mail 3 - Label,E-mail 3 - Value,E-mail 4 - Label,E-mail 4 - Value,Phone 1 - Label,Phone 1 - Value,Phone 2 - Label,Phone 2 - Value,Phone 3 - Label,Phone 3 - Value,Phone 4 - Label,Phone 4 - Value,Phone 5 - Label,Phone 5 - Value,Address 1 - Label,Address 1 - Formatted,Address 1 - Street,Address 1 - City,Address 1 - PO Box,Address 1 - Region,Address 1 - Postal Code,Address 1 - Country,Address 1 - Extended Address,Address 2 - Label,Address 2 - Formatted,Address 2 - Street,Address 2 - City,Address 2 - PO Box,Address 2 - Region,Address 2 - Postal Code,Address 2 - Country,Address 2 - Extended Address,Relation 1 - Label,Relation 1 - Value,Website 1 - Label,Website 1 - Value,Event 1 - Label,Event 1 - Value,Custom Field 1 - Label,Custom Field 1 - Value
```

## Layout & Columns
- **Header**: Displays `CRM Google Contacts | Showing: <count>` and the active or applied search query when non-empty.
- **Table Columns**:
  - `First Name`
  - `Middle Name`
  - `Last Name`
- Rows are sorted by `First Name`, then `Middle Name`, then `Last Name`.
- Matching substrings in `First Name`, `Middle Name`, and `Last Name` are highlighted when a search query is present.

## Keybindings
- `Up` / `k`, `Down` / `j`: Move selection up/down one row.
- `PageUp` / `PageDown`: Jump `page_size` rows up/down.
- `Home` / `End`: Jump to first/last row.
- `Enter`: Open the read-only `GoogleContactDetailView` for the selected contact.
- `/`: Enter search mode (matches across `First Name`, `Middle Name`, and `Last Name`, case-insensitive & deunicoded; `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` navigate while typing, `Enter` applies, `Esc` clears).
- `Esc`: When a search filter is applied, clears the filter and restores the full list.
- `Tab` / `Shift+Tab`: Cycle to next/previous list view.
- `Ctrl+G`: Open the view switcher popup (`[g] Google Contacts`).
- `h`: Open/close help window.
- `q`: Quit.

---

# Google Contact Detail View (`GoogleContactDetailView`)

Implemented in `src/tui-google.rs` as a read-only viewer for individual contacts.

## Layout
- **Header**: Displays `Google Contact: <display_name> | Read-Only` (falling back to `Nickname`, `Organization Name`, or `(Unnamed Contact)` if all name parts are empty).
- **Body**: Displays all non-empty CSV fields for the contact (names, phonetic names, prefix/suffix, nickname, file-as, organization/title/department, birthday, labels, e-mails 1–4, phones 1–5, addresses 1–2, relation, website, event, custom field, notes, photo). Multi-line values such as `Notes` are indented cleanly across lines.
- **Footer**: Shows scrolling and navigation shortcuts.

## Keybindings
- `Up` / `k`, `Down` / `j`: Scroll up/down one line.
- `PageUp` / `PageDown`: Scroll `page_size` lines up/down.
- `Home` / `End`: Jump to top/bottom.
- `Esc` / `<`: Return to `GoogleContactsListView`.
- `h`: Open/close help window.
- `q`: Quit.
