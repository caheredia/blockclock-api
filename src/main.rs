use std::thread::sleep;
use std::time::Duration;
// mod time_utils;
// use time_utils::{formatted_date, get_now};
mod adapters;
mod toml_utils;
use adapters::fetch_btc_usd_price;
use toml_utils::{read_toml_file, read_urls_from_toml_config};
use ureq::Agent;

fn main() {
    let toml_str = read_toml_file();
    let urls = read_urls_from_toml_config(toml_str).unwrap();
    println!("Calling endpoints:");

    for url in &urls {
        println!("\t {:#?}", url)
    }

    // let timestamp = get_now();
    // formatted_date(timestamp);
    let agent: Agent = Agent::config_builder().build().into();
    let amount = fetch_btc_usd_price(agent).unwrap();
    dbg!(&amount);
    println!("\t {:#?}", amount);

    loop {
        for url in &urls {
            println!("URL: {:#?}", url);
            make_request(url);
            sleep(Duration::from_secs(2 * 60));
        }
    }
}

fn make_request(url: &str) {
    match ureq::get(url).call() {
        Ok(response) => println!("response: {:#?}", response),
        Err(ureq::Error::StatusCode(code)) => {
            println!("code: {} ", code)
        }
        Err(_) => println!("Could not process request"),
    }
}
