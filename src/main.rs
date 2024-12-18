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
fn main() {
    let args = Cli::parse();
    let config_file = "config.toml";
    let config_str = std::fs::read_to_string(config_file).unwrap();
    let config: Config = toml::from_str(&config_str).unwrap();

    println!("query: {}", args.query);
    println!("config: {:?}", config);
}
