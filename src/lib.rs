use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub mod tui;

pub const DEFAULT_TUI_PAGE_SIZE: usize = 20;

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct TuiConfig {
    #[serde(default = "default_tui_page_size")]
    pub page_size: usize,
}

fn default_tui_page_size() -> usize {
    DEFAULT_TUI_PAGE_SIZE
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            page_size: DEFAULT_TUI_PAGE_SIZE,
        }
    }
}

impl TuiConfig {
    pub fn effective_page_size(&self) -> usize {
        self.page_size.max(1)
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub cm: String,
    #[serde(default)]
    pub tui: TuiConfig,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Technology {
    AI,
    Android,
    Clojure,
    Cpp,
    Dart,
    DotNet,
    Elixir,
    Flutter,
    Git,
    GitHub,
    GitLab,
    Golang,
    Java,
    JavaScript,
    NodeJS,
    Perl,
    PHP,
    Postgres,
    Python,
    Raku,
    Ruby,
    Rust,
    Scala,
    TypeScript,
    Zig,
    Web3,
}

impl Technology {
    pub const ALL: &'static [Self] = &[
        Self::AI,
        Self::Android,
        Self::Clojure,
        Self::Cpp,
        Self::Dart,
        Self::DotNet,
        Self::Elixir,
        Self::Flutter,
        Self::Git,
        Self::GitHub,
        Self::GitLab,
        Self::Golang,
        Self::Java,
        Self::JavaScript,
        Self::NodeJS,
        Self::Perl,
        Self::PHP,
        Self::Postgres,
        Self::Python,
        Self::Raku,
        Self::Ruby,
        Self::Rust,
        Self::Scala,
        Self::TypeScript,
        Self::Zig,
        Self::Web3,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AI => "AI",
            Self::Android => "Android",
            Self::Clojure => "Clojure",
            Self::Cpp => "Cpp",
            Self::Dart => "Dart",
            Self::DotNet => "DotNet",
            Self::Elixir => "Elixir",
            Self::Flutter => "Flutter",
            Self::Git => "Git",
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
            Self::Golang => "Golang",
            Self::Java => "Java",
            Self::JavaScript => "JavaScript",
            Self::NodeJS => "NodeJS",
            Self::Perl => "Perl",
            Self::PHP => "PHP",
            Self::Postgres => "Postgres",
            Self::Python => "Python",
            Self::Raku => "Raku",
            Self::Ruby => "Ruby",
            Self::Rust => "Rust",
            Self::Scala => "Scala",
            Self::TypeScript => "TypeScript",
            Self::Zig => "Zig",
            Self::Web3 => "Web3",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relationship {
    Client,
    Family,
    Friend,
    Hosting,
    Organizer,
    Speaker,
    Sponsor,
    Student,
}

impl Relationship {
    pub const ALL: &'static [Self] = &[
        Self::Client,
        Self::Family,
        Self::Friend,
        Self::Hosting,
        Self::Organizer,
        Self::Speaker,
        Self::Sponsor,
        Self::Student,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Client => "Client",
            Self::Family => "Family",
            Self::Friend => "Friend",
            Self::Hosting => "Hosting",
            Self::Organizer => "Organizer",
            Self::Speaker => "Speaker",
            Self::Sponsor => "Sponsor",
            Self::Student => "Student",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Arabic,
    Chinese,
    Dutch,
    English,
    French,
    German,
    Hebrew,
    Hungarian,
    Italian,
    Japanese,
    Korean,
    Ladino,
    Persian,
    Polish,
    Portuguese,
    Spanish,
    Turkish,
}

impl Language {
    pub const ALL: &'static [Self] = &[
        Self::Arabic,
        Self::Chinese,
        Self::Dutch,
        Self::English,
        Self::French,
        Self::German,
        Self::Hebrew,
        Self::Hungarian,
        Self::Italian,
        Self::Japanese,
        Self::Korean,
        Self::Ladino,
        Self::Persian,
        Self::Polish,
        Self::Portuguese,
        Self::Spanish,
        Self::Turkish,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Arabic => "Arabic",
            Self::Chinese => "Chinese",
            Self::Dutch => "Dutch",
            Self::English => "English",
            Self::French => "French",
            Self::German => "German",
            Self::Hebrew => "Hebrew",
            Self::Hungarian => "Hungarian",
            Self::Italian => "Italian",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Ladino => "Ladino",
            Self::Persian => "Persian",
            Self::Polish => "Polish",
            Self::Portuguese => "Portuguese",
            Self::Spanish => "Spanish",
            Self::Turkish => "Turkish",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Active,
    Bad,
    Dormant,
    Scheduled,
    Waiting,
}

impl Status {
    pub const ALL: &'static [Self] = &[
        Self::Active,
        Self::Bad,
        Self::Dormant,
        Self::Scheduled,
        Self::Waiting,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Bad => "Bad",
            Self::Dormant => "Dormant",
            Self::Scheduled => "Scheduled",
            Self::Waiting => "Waiting",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum City {
    Aarhus,
    Austin,
    Barcelona,
    Berlin,
    Boston,
    Boulder,
    Budapest,
    Calgary,
    Cracow,
    Delft,
    Dubai,
    Haifa,
    Herzeliya,
    Knightdale,
    Lisbon,
    London,
    Madrid,
    Milan,
    Modiin,
    Munich,
    #[serde(rename = "New York")]
    NewYork,
    Nuremberg,
    Oranjestad,
    Paris,
    Portland,
    #[serde(rename = "San Francisco")]
    SanFrancisco,
    Seattle,
    Split,
    Stockholm,
    #[serde(rename = "Tel Aviv")]
    TelAviv,
    #[serde(rename = "The Hague")]
    TheHague,
    Tokyo,
    Vienna,
    Zagreb,
}

impl City {
    pub const ALL: &'static [Self] = &[
        Self::Aarhus,
        Self::Austin,
        Self::Barcelona,
        Self::Berlin,
        Self::Boston,
        Self::Boulder,
        Self::Budapest,
        Self::Calgary,
        Self::Cracow,
        Self::Delft,
        Self::Dubai,
        Self::Haifa,
        Self::Herzeliya,
        Self::Knightdale,
        Self::Lisbon,
        Self::London,
        Self::Madrid,
        Self::Milan,
        Self::Modiin,
        Self::Munich,
        Self::NewYork,
        Self::Nuremberg,
        Self::Oranjestad,
        Self::Paris,
        Self::Portland,
        Self::SanFrancisco,
        Self::Seattle,
        Self::Split,
        Self::Stockholm,
        Self::TelAviv,
        Self::TheHague,
        Self::Tokyo,
        Self::Vienna,
        Self::Zagreb,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Aarhus => "Aarhus",
            Self::Austin => "Austin",
            Self::Barcelona => "Barcelona",
            Self::Berlin => "Berlin",
            Self::Boston => "Boston",
            Self::Boulder => "Boulder",
            Self::Budapest => "Budapest",
            Self::Calgary => "Calgary",
            Self::Cracow => "Cracow",
            Self::Delft => "Delft",
            Self::Dubai => "Dubai",
            Self::Haifa => "Haifa",
            Self::Herzeliya => "Herzeliya",
            Self::Knightdale => "Knightdale",
            Self::Lisbon => "Lisbon",
            Self::London => "London",
            Self::Madrid => "Madrid",
            Self::Milan => "Milan",
            Self::Modiin => "Modiin",
            Self::Munich => "Munich",
            Self::NewYork => "New York",
            Self::Nuremberg => "Nuremberg",
            Self::Oranjestad => "Oranjestad",
            Self::Paris => "Paris",
            Self::Portland => "Portland",
            Self::SanFrancisco => "San Francisco",
            Self::Seattle => "Seattle",
            Self::Split => "Split",
            Self::Stockholm => "Stockholm",
            Self::TelAviv => "Tel Aviv",
            Self::TheHague => "The Hague",
            Self::Tokyo => "Tokyo",
            Self::Vienna => "Vienna",
            Self::Zagreb => "Zagreb",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    // Germany
    Bavaria,

    // UK
    England,

    // USA
    California,
    Colorado,
    Florida,
    #[serde(rename = "New York")]
    NewYork,
    #[serde(rename = "North Carolina")]
    NorthCarolina,
    Oregon,
    Texas,
    Washington,
}

impl State {
    pub const ALL: &'static [Self] = &[
        Self::Bavaria,
        Self::England,
        Self::California,
        Self::Colorado,
        Self::Florida,
        Self::NewYork,
        Self::NorthCarolina,
        Self::Oregon,
        Self::Texas,
        Self::Washington,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Bavaria => "Bavaria",
            Self::England => "England",
            Self::California => "California",
            Self::Colorado => "Colorado",
            Self::Florida => "Florida",
            Self::NewYork => "New York",
            Self::NorthCarolina => "North Carolina",
            Self::Oregon => "Oregon",
            Self::Texas => "Texas",
            Self::Washington => "Washington",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Country {
    Argentina,
    Armenia,
    Aruba,
    Austria,
    Australia,
    Azerbaijan,
    Bangladesh,
    Belgium,
    Bolivia,
    Brazil,
    Bulgaria,
    Cambodia,
    Canada,
    China,
    Colombia,
    Croatia,
    #[serde(rename = "Czech Republic")]
    CzechRepublic,
    Cyprus,
    Denmark,
    Egypt,
    Estonia,
    Finland,
    France,
    Georgia,
    Germany,
    Greece,
    #[serde(rename = "Hong Kong")]
    HongKong,
    Hungary,
    India,
    Indonesia,
    Ireland,
    Israel,
    Italy,
    Japan,
    Jordan,
    Kazakhstan,
    Kenya,
    Korea,
    Laos,
    Luxembourg,
    Malaysia,
    Mexico,
    Nepal,
    #[serde(rename = "New Zealand")]
    NewZealand,
    Nigeria,
    #[serde(rename = "North Macedonia")]
    NorthMacedonia,
    Norway,
    Pakistan,
    Philippines,
    Poland,
    Portugal,
    Russia,
    Serbia,
    Singapore,
    Slovenia,
    #[serde(rename = "South Africa")]
    SouthAfrica,
    #[serde(rename = "South Korea")]
    SouthKorea,
    Spain,
    Sweden,
    Switzerland,
    Taiwan,
    Thailand,
    #[serde(rename = "The Netherlands")]
    TheNetherlands,
    Turkey,
    Uruguay,
    Ukraine,
    UK,
    UAE,
    USA,
    Vietnam,
}

impl Country {
    pub const ALL: &'static [Self] = &[
        Self::Argentina,
        Self::Armenia,
        Self::Aruba,
        Self::Austria,
        Self::Australia,
        Self::Azerbaijan,
        Self::Bangladesh,
        Self::Belgium,
        Self::Bolivia,
        Self::Brazil,
        Self::Bulgaria,
        Self::Cambodia,
        Self::Canada,
        Self::China,
        Self::Colombia,
        Self::Croatia,
        Self::CzechRepublic,
        Self::Cyprus,
        Self::Denmark,
        Self::Egypt,
        Self::Estonia,
        Self::Finland,
        Self::France,
        Self::Georgia,
        Self::Germany,
        Self::Greece,
        Self::HongKong,
        Self::Hungary,
        Self::India,
        Self::Indonesia,
        Self::Ireland,
        Self::Israel,
        Self::Italy,
        Self::Japan,
        Self::Jordan,
        Self::Kazakhstan,
        Self::Kenya,
        Self::Korea,
        Self::Laos,
        Self::Luxembourg,
        Self::Malaysia,
        Self::Mexico,
        Self::Nepal,
        Self::NewZealand,
        Self::Nigeria,
        Self::NorthMacedonia,
        Self::Norway,
        Self::Pakistan,
        Self::Philippines,
        Self::Poland,
        Self::Portugal,
        Self::Russia,
        Self::Serbia,
        Self::Singapore,
        Self::Slovenia,
        Self::SouthAfrica,
        Self::SouthKorea,
        Self::Spain,
        Self::Sweden,
        Self::Switzerland,
        Self::Taiwan,
        Self::Thailand,
        Self::TheNetherlands,
        Self::Turkey,
        Self::Uruguay,
        Self::Ukraine,
        Self::UK,
        Self::UAE,
        Self::USA,
        Self::Vietnam,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Argentina => "Argentina",
            Self::Armenia => "Armenia",
            Self::Aruba => "Aruba",
            Self::Austria => "Austria",
            Self::Australia => "Australia",
            Self::Azerbaijan => "Azerbaijan",
            Self::Bangladesh => "Bangladesh",
            Self::Belgium => "Belgium",
            Self::Bolivia => "Bolivia",
            Self::Brazil => "Brazil",
            Self::Bulgaria => "Bulgaria",
            Self::Cambodia => "Cambodia",
            Self::Canada => "Canada",
            Self::China => "China",
            Self::Colombia => "Colombia",
            Self::Croatia => "Croatia",
            Self::CzechRepublic => "Czech Republic",
            Self::Cyprus => "Cyprus",
            Self::Denmark => "Denmark",
            Self::Egypt => "Egypt",
            Self::Estonia => "Estonia",
            Self::Finland => "Finland",
            Self::France => "France",
            Self::Georgia => "Georgia",
            Self::Germany => "Germany",
            Self::Greece => "Greece",
            Self::HongKong => "Hong Kong",
            Self::Hungary => "Hungary",
            Self::India => "India",
            Self::Indonesia => "Indonesia",
            Self::Ireland => "Ireland",
            Self::Israel => "Israel",
            Self::Italy => "Italy",
            Self::Japan => "Japan",
            Self::Jordan => "Jordan",
            Self::Kazakhstan => "Kazakhstan",
            Self::Kenya => "Kenya",
            Self::Korea => "Korea",
            Self::Laos => "Laos",
            Self::Luxembourg => "Luxembourg",
            Self::Malaysia => "Malaysia",
            Self::Mexico => "Mexico",
            Self::Nepal => "Nepal",
            Self::NewZealand => "New Zealand",
            Self::Nigeria => "Nigeria",
            Self::NorthMacedonia => "North Macedonia",
            Self::Norway => "Norway",
            Self::Pakistan => "Pakistan",
            Self::Philippines => "Philippines",
            Self::Poland => "Poland",
            Self::Portugal => "Portugal",
            Self::Russia => "Russia",
            Self::Serbia => "Serbia",
            Self::Singapore => "Singapore",
            Self::Slovenia => "Slovenia",
            Self::SouthAfrica => "South Africa",
            Self::SouthKorea => "South Korea",
            Self::Spain => "Spain",
            Self::Sweden => "Sweden",
            Self::Switzerland => "Switzerland",
            Self::Taiwan => "Taiwan",
            Self::Thailand => "Thailand",
            Self::TheNetherlands => "The Netherlands",
            Self::Turkey => "Turkey",
            Self::Uruguay => "Uruguay",
            Self::Ukraine => "Ukraine",
            Self::UK => "UK",
            Self::UAE => "UAE",
            Self::USA => "USA",
            Self::Vietnam => "Vietnam",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Conference,
    Course,
    Email,
    Facebook,
    LinkedIn,
    Meeting,
    Meetup,
    Other,
    Phone,
    Teams,
    Telegram,
    Twitter,
    Zoom,
    WhatsApp,
}

impl Channel {
    pub const ALL: &'static [Self] = &[
        Self::Conference,
        Self::Course,
        Self::Email,
        Self::Facebook,
        Self::LinkedIn,
        Self::Meeting,
        Self::Meetup,
        Self::Other,
        Self::Phone,
        Self::Teams,
        Self::Telegram,
        Self::Twitter,
        Self::Zoom,
        Self::WhatsApp,
    ];

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Conference => "Conference",
            Self::Course => "Course",
            Self::Email => "Email",
            Self::Facebook => "Facebook",
            Self::LinkedIn => "LinkedIn",
            Self::Meeting => "Meeting",
            Self::Meetup => "Meetup",
            Self::Other => "Other",
            Self::Phone => "Phone",
            Self::Teams => "Teams",
            Self::Telegram => "Telegram",
            Self::Twitter => "Twitter",
            Self::Zoom => "Zoom",
            Self::WhatsApp => "WhatsApp",
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub name: String,
    pub home: Option<String>,
    pub linkedin: String,
    pub title: Option<String>,
    pub company: Option<String>,
    pub city: Option<City>,
    pub state: Option<State>,
    pub country: Option<Country>,
    pub github: Option<String>,
    pub gitlab: Option<String>,
    pub crates: Option<String>,
    pub comment: Option<String>,
    pub technologies: Vec<Technology>,
    #[serde(default = "get_default_languages")]
    pub languages: Vec<Language>,
    pub relationships: Option<Vec<Relationship>>,
    pub events: Vec<Event>,
    pub status: Status,
    #[serde(default = "get_default_todo")]
    pub todo: Vec<Todo>,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Meetup {
    pub date: String,
    pub group: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Company {
    #[serde(default = "get_empty_string", skip_serializing)]
    pub filename: String,
    pub name: String,
    pub url: String,
    pub address: Option<String>,
    pub comments: Option<String>,
    pub meetups: Vec<Meetup>,
}

fn get_empty_string() -> String {
    String::new()
}

fn get_default_languages() -> Vec<Language> {
    vec![]
}

fn get_default_todo() -> Vec<Todo> {
    vec![]
}

pub fn slugify_person_filename(name: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = true;
    for ch in name.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_lowercase() {
            slug.push(lower);
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        String::new()
    } else {
        format!("{slug}.yaml")
    }
}

pub fn validate_person_filename(filename: &str) -> anyhow::Result<()> {
    if filename == "skeleton.yaml" {
        return Err(anyhow::anyhow!("Filename cannot be 'skeleton.yaml'"));
    }
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$")?;
    if !re.is_match(filename) {
        return Err(anyhow::anyhow!(
            "Invalid filename '{filename}': must match ^[a-z-]+\\.yaml$"
        ));
    }
    Ok(())
}

pub fn collect_missing_how_warnings(people: &[Person]) -> Vec<String> {
    let mut sorted_people: Vec<&Person> = people.iter().collect();
    sorted_people.sort_by(|a, b| a.filename.cmp(&b.filename));

    let mut warnings = Vec::new();
    for person in sorted_people {
        for event in &person.events {
            if event.how.is_none() {
                warnings.push(format!(
                    "WARNING: missing 'how' in event ({}) for '{}' ({}): {}",
                    event.date, person.name, person.filename, event.text
                ));
            }
        }
        for todo in &person.todo {
            if todo.how.is_none() {
                warnings.push(format!(
                    "WARNING: missing 'how' in todo ({}) for '{}' ({}): {}",
                    todo.date, person.name, person.filename, todo.text
                ));
            }
        }
    }
    warnings
}

pub fn validate_person_dates_and_order(person: &Person, today: NaiveDate) -> anyhow::Result<()> {
    let mut prev_event_date: Option<NaiveDate> = None;
    for event in &person.events {
        let date = NaiveDate::parse_from_str(&event.date, "%Y.%m.%d").map_err(|err| {
            anyhow::anyhow!(
                "Invalid event date '{}' in '{}' (expected YYYY.MM.DD): {err}",
                event.date,
                person.filename
            )
        })?;
        if date > today {
            return Err(anyhow::anyhow!(
                "Event date '{}' cannot be in the future (today is {}) in '{}'",
                event.date,
                today.format("%Y.%m.%d"),
                person.filename
            ));
        }
        if let Some(prev) = prev_event_date {
            if date < prev {
                return Err(anyhow::anyhow!(
                    "Events are not sorted by date ascending in '{}': '{}' comes after '{}'",
                    person.filename,
                    event.date,
                    prev.format("%Y.%m.%d")
                ));
            }
        }
        prev_event_date = Some(date);
    }

    let mut prev_todo_date: Option<NaiveDate> = None;
    for todo in &person.todo {
        let date = NaiveDate::parse_from_str(&todo.date, "%Y.%m.%d").map_err(|err| {
            anyhow::anyhow!(
                "Invalid todo date '{}' in '{}' (expected YYYY.MM.DD): {err}",
                todo.date,
                person.filename
            )
        })?;
        if let Some(prev) = prev_todo_date {
            if date < prev {
                return Err(anyhow::anyhow!(
                    "Todo items are not sorted by date ascending in '{}': '{}' comes after '{}'",
                    person.filename,
                    todo.date,
                    prev.format("%Y.%m.%d")
                ));
            }
        }
        prev_todo_date = Some(date);
    }

    Ok(())
}

pub fn validate_person(person: &Person, today: NaiveDate) -> anyhow::Result<()> {
    if person.name.trim().is_empty() {
        return Err(anyhow::anyhow!("Person name cannot be empty"));
    }
    if person.country.is_none() {
        return Err(anyhow::anyhow!("Country is required"));
    }
    if person.linkedin.trim().is_empty() {
        return Err(anyhow::anyhow!("LinkedIn field cannot be empty"));
    }
    validate_person_dates_and_order(person, today)?;
    Ok(())
}

const NULLABLE_PERSON_KEYS: &[&str] = &[
    "home",
    "title",
    "company",
    "city",
    "state",
    "country",
    "github",
    "gitlab",
    "crates",
    "comment",
    "relationships",
];

const LIST_PERSON_KEYS: &[&str] = &[
    "technologies",
    "languages",
    "relationships",
    "events",
    "todo",
];

pub fn serialize_person_yaml(person: &Person) -> anyhow::Result<String> {
    let raw = serde_yml::to_string(person)?;
    let mut current_top_key = "";
    let mut out = String::with_capacity(raw.len() + 64);

    for line in raw.lines() {
        if line.is_empty() {
            out.push('\n');
            continue;
        }
        let is_top_level = !line.starts_with(' ') && !line.starts_with('-');
        if is_top_level {
            current_top_key = line.split(':').next().unwrap_or("");
            if let Some(key) = line.strip_suffix(": null") {
                if NULLABLE_PERSON_KEYS.contains(&key) {
                    out.push_str(key);
                    out.push_str(":\n");
                    continue;
                }
            }
            out.push_str(line);
            out.push('\n');
            continue;
        }

        if LIST_PERSON_KEYS.contains(&current_top_key) {
            out.push_str("  ");
        }
        if matches!(current_top_key, "events" | "todo") {
            if let Some(prefix) = line.strip_suffix("how: null") {
                if prefix.chars().all(|c| c == ' ' || c == '-') {
                    out.push_str(prefix);
                    out.push_str("how:\n");
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }

    Ok(out)
}

pub fn save_person(person: &Person, today: NaiveDate) -> anyhow::Result<()> {
    validate_person(person, today)?;
    let path = Path::new(&person.filename);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid file path '{}'", person.filename))?;
    validate_person_filename(file_name)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let yaml = serialize_person_yaml(person)?;
    std::fs::write(path, yaml)?;
    Ok(())
}

pub fn read_people(path: &str) -> anyhow::Result<Vec<Person>> {
    let mut people = vec![];
    let path = std::path::PathBuf::from(path).join("people");
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$")?;
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let path_str = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid path"))?;
        if path_str.ends_with("skeleton.yaml") || path_str.ends_with(".swp") {
            continue;
        }
        if !path_str.ends_with(".yaml") {
            return Err(anyhow::anyhow!("Invalid file extension {:?}", path));
        }
        if !re.is_match(
            entry
                .file_name()
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid file name"))?,
        ) {
            return Err(anyhow::anyhow!("Invalid file name {:?}", path));
        }

        let content = std::fs::read_to_string(&path)?;
        let mut person: Person =
            serde_yml::from_str(&content).map_err(|err| anyhow::anyhow!("in {path:?} {err}"))?;
        person.filename = path_str.to_string();
        if person.country.is_none() {
            return Err(anyhow::anyhow!("Missing country for file name {:?}", path));
        }
        people.push(person);
    }

    Ok(people)
}

pub fn read_companies(path: &str) -> Vec<Company> {
    let mut companies = vec![];
    let path = std::path::PathBuf::from(path).join("companies");
    let re = regex::Regex::new(r"^[a-z-]+\.yaml$").unwrap();
    std::fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_file())
        .for_each(|entry| {
            // TODO verify that we have actual values in the name and other fields and not just the field.
            let path = entry.path();
            let path = path.to_str().unwrap();
            if path.ends_with("skeleton.yaml") {
                return;
            }
            if path.ends_with(".swp") {
                return;
            }
            if !path.ends_with(".yaml") {
                panic!("Invalid file extension {:?}", path);
            }
            if !re.is_match(entry.file_name().to_str().unwrap()) {
                panic!("Invalid file name {:?}", path);
            }

            let content = std::fs::read_to_string(entry.path()).unwrap();
            // println!("file: {}", content);
            let mut company: Company = serde_yml::from_str(&content)
                .unwrap_or_else(|err| panic!("{err}: Could not read {:?}", entry.path()));
            company.filename = entry.path().to_str().unwrap().to_string();
            companies.push(company);
        });

    companies
}
