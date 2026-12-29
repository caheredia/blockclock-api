use std::thread::sleep;
use std::time::Duration;
// mod time_utils;
// use time_utils::{formatted_date, get_now};
mod adapters;
mod toml_utils;
use toml_utils::{generate_urls_from_toml_config, read_toml_file};

fn main() {
    let toml_str = read_toml_file();
    let internal_urls = generate_urls_from_toml_config(toml_str).unwrap();

    println!("Calling endpoints:\n");
    for url in &internal_urls {
        println!("\t {:#?}", url)
    }

    loop {
        for url in &internal_urls {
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
