use serde::Deserialize;

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
pub enum Status {
    Active,
    Bad,
    Dormant,
    Scheduled,
    Waiting,
}

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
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

#[derive(Deserialize, Debug)]
pub enum Channel {
    Conference,
    Course,
    Email,
    Facebook,
    LinkedIn,
    Meeting,
    Meetup,
    Phone,
    Teams,
    Telegram,
    Twitter,
    Zoom,
    WhatsApp,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
    pub how: Option<Channel>,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default = "get_empty_string")]
    pub filename: String,
    pub name: String,
    pub title: Option<String>,
    pub city: Option<City>,
    pub state: Option<State>,
    pub country: Option<Country>,
    pub company: Option<String>,
    pub home: Option<String>,
    pub linkedin: String,
    pub github: Option<String>,
    pub gitlab: Option<String>,
    pub crates: Option<String>,
    pub technologies: Vec<Technology>,
    pub relationships: Option<Vec<Relationship>>,
    pub status: Status,

    #[serde(default = "get_default_languages")]
    pub languages: Vec<Language>,
    #[serde(default = "get_default_todo")]
    pub todo: Vec<Todo>,
    pub events: Vec<Event>,
    pub comment: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Meetup {
    pub date: String,
    pub group: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Company {
    #[serde(default = "get_empty_string")]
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
