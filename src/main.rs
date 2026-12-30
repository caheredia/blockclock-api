use std::thread::sleep;
use std::time::Duration;
// mod time_utils;
// use time_utils::{formatted_date, get_now};
use blockclock_api::domain::Config;
use blockclock_api::{domain, service};

/// I need to find a way to regernate the spot price for every call in the loop, so this won't be static like the text and num objects. I was hoping to concat all composed urls but this is a dynamic value.
///
fn main() {
    let toml_str = domain::read_toml_file();
    let config: Config = toml::from_str(&toml_str).expect("Invalid config, can't parse to string");
    println!("{:#?} ", config)

    // println!("Calling endpoints:\n");
    // for url in &internal_urls {
    //     println!("\t {:#?}", url)
    // }

    // loop {
    //     for url in &internal_urls {
    //         println!("URL: {:#?}", url);
    //         make_request(url);
    //         sleep(Duration::from_secs(2 * 60));
    //     }
    // }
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
