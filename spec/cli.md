# Command-Line Interface Specification (`spec/cli.md`)

## 1. Overview

The CLI is implemented with `clap` (`Parser` derive) in `src/cli.rs`. Running `crm <path>` with a required CRM data directory path and **no option flags** validates the configuration and data files and launches the interactive Ratatui TUI (see [spec/tui.md](tui.md)).

---

## 2. Arguments, Flags & Options (`Cli`)

- `<PATH>` (`String`, required positional argument):
  - Path to the CRM data directory (`<cm>`) holding `config.toml`, `events.toml`, `people/`, `companies/`, `events/`, `items/`, and optional `google/contacts.csv`.
  - If `<PATH>` does not exist or is not a directory, the CLI prints a clear error message to `stderr` (`CRM path '<path>' does not exist` or `CRM path '<path>' is not a directory`) and exits with a non-zero status.

- `--todo <N>` (`Option<u8>`, default `None`):
  - Show TODO items that have passed or are due within `N` days from now (non-interactive CLI mode).
- `--meetups` (`bool`, default `false`):
  - List all meetups across all companies, sorted by date (non-interactive CLI mode).
- `--validate` (`bool`, default `false`):
  - Run all configuration, schema, file-naming, and date validations, then exit immediately with status `0` if valid (or non-zero on error).
- `--warn` (`bool`, default `false`):
  - Print a warning to `stderr` for every person whose `company` is free text rather than a loaded company filename (non-interactive CLI mode; can also be combined with `--validate`, `--meetups`, or `--todo`).
- `-V`, `--version`:
  - Print version information.
- `-h`, `--help`:
  - Print help information.

### Invocation Examples

- `cargo run -- /path/to/cm` — Launches the TUI loading **all** TODO items.
- `cargo run -- /path/to/cm --validate` — Validates `<cm>/config.toml`, `<cm>/events.toml`, `<cm>/google/contacts.csv` (if present), and all YAML files, then exits.
- `cargo run -- /path/to/cm --warn` — Validates files and prints warnings for every person with a free-text `company`.
- `cargo run -- /path/to/cm --todo 7` — Runs the non-interactive CLI output for TODO items due within 7 days.
- `cargo run -- /path/to/cm --meetups` — Runs the non-interactive CLI output listing company meetups.

---

## 3. Flag Behaviors

### Behavior of `--warn`

When `--warn` is passed:
1. After loading and validating all data files, scans every `Person` (sorted by filename) for:
   - `company` values that do not match any loaded company filename in `<cm>/companies/*.yaml` (free-text company names).
2. Prints each warning to `stderr` in the format:
   ```text
   WARNING: free-text company '<person.company>' for '<person.name>' (<person.filename>)
   ```
3. Does not launch the TUI; exits with status `0` after any other requested CLI output (`--meetups` / `--todo`) completes.

### Behavior of `--validate`

When `--validate` is passed:
1. Loads `<cm>/config.toml`, `<cm>/events.toml`, and `<cm>/google/contacts.csv` (if present), reads all companies, people, organized events, and standalone items from `<cm>`, and validates all fields, references, and dates.
2. Exits immediately with status `0` (without launching the TUI or printing meetups/TODOs), or exits with a non-zero error/panic if any validation fails.

### Behavior of `--meetups`

When `--meetups` is passed:
1. Collects all `(Company, Meetup)` pairs from the loaded companies.
2. Sorts them in ascending order by `meetup.date` (lexicographical string comparison).
3. Prints a header `Meetups:` followed by each entry formatted as:
   ```text
   <meetup.date> <meetup.group (15-char padded)> <company.name>
   ```

### Behavior of `--todo <N>`

When `--todo <N>` is passed:
1. Computes `end_date = Local::now() + Duration::days(N as i64)` (prints `end_date` to stderr via `dbg!`) and formats its date as `YYYY.MM.DD`.
2. Collects items across all loaded people and standalone items:
   - All `(Todo, person.name)` pairs
   - All standalone `Item` records from `<cm>/items/` with `status: todo` (displayed with `"-"` as the person name)
   - Each person's next upcoming `birthday` occurrence on or after today (as `"Birthday (turning <age>)"`, or `"Birthday"` when birth year is omitted)
3. Sorts the items in ascending order by `todo.date` (lexicographical string comparison).
4. Prints a header:
   ```text
   TODO items due in the next <N> days:
   -----------------------------------
   ```
5. Iterates through the sorted TODO items and prints each item whose `date` is less than or equal to `end_date`:
   ```text
   <todo.date> <person.name (15-char padded)> <todo.text>
   ```
   Stops iterating as soon as an item's `date` is greater than `end_date`.
