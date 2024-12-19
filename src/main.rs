use std::error::Error;
use std::fs::File;

use clap::Parser;
use serde::Deserialize;

#[derive(Parser)]
struct Cli {
    query: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct Config {
    google_contacts: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
#[serde(deny_unknown_fields)]
struct Record {
    #[serde(rename = "First Name")]
    first_name: String,

    #[serde(rename = "Middle Name")]
    middle_name: String,

    #[serde(rename = "Last Name")]
    last_name: String,

    #[serde(rename = "Phonetic First Name")]
    phonetic_first_name: String,

    #[serde(rename = "Phonetic Middle Name")]
    phonetic_middle_name: String,

    #[serde(rename = "Phonetic Last Name")]
    phonetic_last_name: String,

    #[serde(rename = "Name Prefix")]
    name_prefix: String,

    #[serde(rename = "Name Suffix")]
    name_suffix: String,

    #[serde(rename = "Nickname")]
    nickname: String,

    #[serde(rename = "File As")]
    file_as: String,

    #[serde(rename = "Organization Name")]
    organization_name: String,

    #[serde(rename = "Organization Title")]
    organization_title: String,

    #[serde(rename = "Organization Department")]
    organization_department: String,

    #[serde(rename = "Birthday")]
    birthday: String,

    #[serde(rename = "Notes")]
    notes: String,

    #[serde(rename = "Photo")]
    photo: String,

    #[serde(rename = "Labels")]
    labels: String,

    #[serde(rename = "E-mail 1 - Label")]
    email_1_label: String,

    #[serde(rename = "E-mail 1 - Value")]
    email_1_value: String,

    #[serde(rename = "E-mail 2 - Label")]
    email_2_label: String,

    #[serde(rename = "E-mail 2 - Value")]
    email_2_value: String,

    #[serde(rename = "E-mail 3 - Label")]
    email_3_label: String,

    #[serde(rename = "E-mail 3 - Value")]
    email_3_value: String,

    #[serde(rename = "E-mail 4 - Label")]
    email_4_label: String,

    #[serde(rename = "E-mail 4 - Value")]
    email_4_value: String,

    #[serde(rename = "Phone 1 - Label")]
    phone_1_label: String,

    #[serde(rename = "Phone 1 - Value")]
    phone_1_value: String,

    #[serde(rename = "Phone 2 - Label")]
    phone_2_label: String,

    #[serde(rename = "Phone 2 - Value")]
    phone_2_value: String,

    #[serde(rename = "Phone 3 - Label")]
    phone_3_label: String,

    #[serde(rename = "Phone 3 - Value")]
    phone_3_value: String,

    #[serde(rename = "Phone 4 - Label")]
    phone_4_label: String,

    #[serde(rename = "Phone 4 - Value")]
    phone_4_value: String,

    #[serde(rename = "Address 1 - Label")]
    address_1_label: String,

    #[serde(rename = "Address 1 - Formatted")]
    address_1_formatted: String,

    #[serde(rename = "Address 1 - Street")]
    address_1_street: String,

    #[serde(rename = "Address 1 - City")]
    address_1_city: String,

    #[serde(rename = "Address 1 - PO Box")]
    address_1_po_box: String,

    #[serde(rename = "Address 1 - Region")]
    address_1_region: String,

    #[serde(rename = "Address 1 - Postal Code")]
    address_1_postal_code: String,

    #[serde(rename = "Address 1 - Country")]
    address_1_country: String,

    #[serde(rename = "Address 1 - Extended Address")]
    address_1_extended_address: String,

    #[serde(rename = "Address 2 - Label")]
    address_2_label: String,

    #[serde(rename = "Address 2 - Formatted")]
    address_2_formatted: String,

    #[serde(rename = "Address 2 - Street")]
    address_2_street: String,

    #[serde(rename = "Address 2 - City")]
    address_2_city: String,

    #[serde(rename = "Address 2 - PO Box")]
    address_2_po_box: String,

    #[serde(rename = "Address 2 - Region")]
    address_2_region: String,

    #[serde(rename = "Address 2 - Postal Code")]
    address_2_postal_code: String,

    #[serde(rename = "Address 2 - Country")]
    address_2_country: String,

    #[serde(rename = "Address 2 - Extended Address")]
    address_2_extended_address: String,

    #[serde(rename = "Relation 1 - Label")]
    relation_1_label: String,

    #[serde(rename = "Relation 1 - Value")]
    relation_1_value: String,

    #[serde(rename = "Website 1 - Label")]
    website_1_label: String,

    #[serde(rename = "Website 1 - Value")]
    website_1_value: String,

    #[serde(rename = "Event 1 - Label")]
    event_1_label: String,

    #[serde(rename = "Event 1 - Value")]
    event_1_value: String,

    #[serde(rename = "Custom Field 1 - Label")]
    custom_field_1_label: String,

    #[serde(rename = "Custom Field 1 - Value")]
    custom_field_1_value: String,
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

    // TODO: case insensitive search ?
    for contact in contacts {
        if contact.first_name.contains(&args.query) || contact.last_name.contains(&args.query) {
            println!("{:?}", contact);

            // if first hit is found, exit
            //std::process::exit(0);
        }
    }
}
