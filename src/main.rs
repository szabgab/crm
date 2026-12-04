use std::error::Error;
use std::fs::File;

use google_contacts_csv::Record;

#[allow(dead_code)]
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

fn main() -> anyhow::Result<()> {
    crm::cli::run()
}
