# Company Detail & New Company View Specification (`spec/tui-company.md`)

## 1. Overview

`CompanyDetailView` (`Screen::CompanyDetail`, titled `Company Details`) and `NewCompanyView` (`Screen::NewCompany`, titled `Company Details`), implemented in `src/tui-company.rs`, provide full-screen viewing, creating, and editing of `<cm>/companies/*.yaml` files.

---

## 2. Entry & Exit

- **Entry**:
  - Pressing `Enter` on a row in `CompaniesListView` opens `CompanyDetailView` for that company.
  - Pressing `Ctrl+A` in `CompaniesListView` opens `NewCompanyView` with an empty `Company` draft.
  - Pressing `Ctrl+A` while selecting a company in `PersonDetailView` / `NewPersonView` opens `NewCompanyView` and returns to that person's company picker when saved or canceled.
- **Saving (`Ctrl+S`)**:
  - In `NewCompanyView`: validates `filename` (`^[a-z0-9-]+\.yaml$`, not `skeleton.yaml`, and not already existing in `<cm>/companies/`), validates `Company` (`name` and `url` non-empty; each meetup's `date` and `group` non-empty), writes `<cm>/companies/<filename>`, appends to `App::companies`, and returns to the originating screen (`CompaniesListView`, or the originating `PersonDetailView`/`NewPersonView` company picker with the new company selected).
  - In `CompanyDetailView`: validates `Company`, writes `<cm>/companies/<filename>`, updates `App::companies`, and returns to `CompaniesListView`.
- **Closing (`Esc` / `<`)**:
  - In `CompanyDetailView`, if no changes were made, returns immediately to `CompaniesListView`.
  - In `NewCompanyView` or when unsaved changes exist in `CompanyDetailView`, opens an **Unsaved Company** confirmation popup:
    - `s` / `Enter` on option 1: **Save before closing**
    - `Esc` / `Enter` on option 2: **Keep editing**
    - `f` / `Enter` on option 3: **Forget about it** (discards changes and returns to `CompaniesListView`)

---

## 3. Fields & Meetups

- **Metadata Fields**:
  - `Name*`: `company.name` (required; in `NewCompanyView`, auto-derives `filename` via `slugify_company_filename` until `filename` is manually edited).
  - `Filename*` (`NewCompanyView` only): `<slug>.yaml` under `<cm>/companies/`.
  - `URL*`: `company.url` (required).
  - `Address`: `company.address` (optional).
  - `Comments`: `company.comments` (optional; edited in a multi-line `tui-textarea::TextArea` modal where `Enter` inserts a newline, `Ctrl+S` saves, and `Esc` cancels; rendered across multiple lines with continuation lines aligned to the same starting column).
  - All single-line text modals (`Name`, `Filename`, `URL`, `Address`, meetup `Date`, meetup `Group`) and `TextArea` modals (`Comments`, meetup `Comments`) support `Ctrl+C` (copy), `Ctrl+X` (cut), `Ctrl+V` / `Ctrl+Y` (paste via shared app-level clipboard), and terminal bracketed paste (`Event::Paste`).
- **Meetups Section**:
  - Lists each `Meetup` entry (`[MEETUP] <date> — <group>`, with any `comments` rendered on indented continuation lines starting at the same column).
  - Inside the meetup editor modal, `Comments` is edited in a multi-line `tui-textarea::TextArea` (`Enter` inserts a newline, `Tab` switches fields, `Ctrl+S` saves, `Esc` cancels).

---

## 4. Navigation & Keybindings

- `Up` / `k`, `Down` / `j`: Move focus between fields and meetups.
- `PageUp` / `PageDown`: Jump `tui.page_size` items up/down.
- `Home` / `End`: Jump to the first / last item.
- `Tab` / `Shift+Tab`: Jump between Metadata fields and Meetups section.
- `Enter` / `e`: Open the edit modal for the focused field or meetup (`Date*`, `Group*`, `Comments`).
- `Ctrl+A`: Add a new meetup entry and immediately open the meetup editor modal.
- `d`: Delete the focused meetup entry (with confirmation popup).
- `Ctrl+S`: Validate and save the company YAML file, then return to `CompaniesListView`.
- `Esc` / `<`: Return to `CompaniesListView` (or open **Unsaved Company** prompt if modified/new).
- `h`: Open/close the Help popup.
- `q`: Quit the application.
