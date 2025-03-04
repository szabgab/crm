use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub enum Technology {
    Cpp,
    Elixir,
    Git,
    GitHub,
    GitLab,
    JavaScript,
    Perl,
    Python,
    Raku,
    Ruby,
    Rust,
    TypeScript,
}

#[derive(Deserialize, Debug)]
pub enum Relationship {
    Hosting,
    Speaker,
}

#[derive(Deserialize, Debug)]
pub enum Language {
    English,
    German,
    Hebrew,
    Hungarian,
    Italian,
    Ladino,
    Polish,
    Portuguese,
    Spanish,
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
    Boston,
    Dubai,
    London,
    Nuremberg,
    SanFrancisco,
    Zagreb,
}

#[derive(Deserialize, Debug)]
pub enum State {
    Bavaria,
    California,
}

#[derive(Deserialize, Debug)]
pub enum Country {
    Austria,
    Australia,
    Belgium,
    Canada,
    Croatia,
    CzechRepublic,
    Denmark,
    Egypt,
    France,
    Germany,
    Hungary,
    India,
    Israel,
    Italy,
    Japan,
    Jordan,
    Mexico,
    NewZealand,
    Norway,
    Poland,
    Portugal,
    Serbia,
    SouthAfrica,
    SouthKorea,
    Sweden,
    TheNetherlands,
    Turkey,
    UK,
    UAE,
    USA,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub date: String,
    pub text: String,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Todo {
    pub date: String,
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

pub fn read_people(path: &str) -> Vec<Person> {
    let mut people = vec![];
    let path = std::path::PathBuf::from(path).join("people");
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
                panic!("Invalid file extension {:?}", entry.path());
            }
            if !re.is_match(entry.file_name().to_str().unwrap()) {
                panic!("Invalid file name {:?}", path);
            }

            let content = std::fs::read_to_string(entry.path()).unwrap();
            // println!("file: {}", content);=
            let mut person: Person = serde_yml::from_str(&content)
                .unwrap_or_else(|err| panic!("{err}: Could not read {:?}", entry.path()));
            person.filename = entry.path().to_str().unwrap().to_string();
            people.push(person);
        });

    people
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
