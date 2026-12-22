use std::thread::sleep;
use std::time::Duration;
// mod time_utils;
// use time_utils::{formatted_date, get_now};
mod toml_utils;
use toml_utils::{read_toml_file, read_urls_from_toml_config};
use ureq::Request;

fn main() {
    let toml_str = read_toml_file();
    let requests = read_urls_from_toml_config(toml_str).unwrap();
    println!("Calling endpoints:");

    for request in &requests {
        println!("\t {:#?}", request)
    }

    // let timestamp = get_now();
    // formatted_date(timestamp);

    loop {
        for request in &requests {
            println!("URL: {:#?}", request.url());
            make_request(request);
            sleep(Duration::from_secs(2 * 60));
        }
    }
}

fn make_request(request: &Request) {
    match request.clone().call() {
        Ok(response) => println!("response: {:#?}", response),
        Err(ureq::Error::Status(code, response)) => {
            println!("code: {} response: {:#?}", code, response)
        }
        Err(_) => println!("Could not process request"),
    }
}
