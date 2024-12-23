use std::error::Error;
use std::fs::File;

use clap::Parser;
use google_contacts_csv::Record;
use serde::Deserialize;

use crm::read_cm_data;

#[derive(Parser)]
struct Cli {
    query: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct Config {
    google_contacts: String,
    cm: String,
}

fn read_google_contatcs_file(filepath: &str) -> Result<Vec<Record>, Box<dyn Error>> {
    let mut records: Vec<Record> = vec![];
    match File::open(filepath) {
        Ok(file) => {
            let mut rdr = csv::Reader::from_reader(file);
            for result in rdr.deserialize() {
                let record: Record = result?;
                records.push(record);
            }
        }
        Err(error) => panic!("Error opening file {}: {}", filepath, error),
    }
    Ok(records)
}
fn main() {
    let args = Cli::parse();
    let config_file = "config.toml";
    let config_str = std::fs::read_to_string(config_file).unwrap();
    let config: Config = toml::from_str(&config_str).unwrap();

    println!("query: {}", args.query);
    println!("config: {:?}", config);

    let contacts = read_google_contatcs_file(&config.google_contacts).unwrap();
    let people = read_cm_data(config.cm.as_str());

    // TODO: case insensitive search ?
    for contact in contacts {
        if contact.first_name.contains(&args.query) || contact.last_name.contains(&args.query) {
            //println!("{:?}", contact);

            // if first hit is found, exit
            //std::process::exit(0);
        }
    }

    println!("People:");
    for person in people {
        //if person.name.contains(&args.query) {
        println!("{:?}", person);
        //}
    }
}
