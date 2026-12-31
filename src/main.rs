use std::thread::sleep;
use std::time::Duration;
// mod time_utils;
// use time_utils::{formatted_date, get_now};
use blockclock_api::domain::Config;
use blockclock_api::{adapters, service};

// I need to find a way to regernate the spot price for every call in the loop, so this won't be static like the text and num objects. I was hoping to concat all composed urls but this is a dynamic value.
//
fn main() {
    let config: Config = match service::load_config() {
        Ok(config) => config,
        Err(error) => {
            eprint!("Could not load file: {error}");
            std::process::exit(1)
        }
    };

    let items = service::make_items(&config);

    loop {
        for item in &items {
            let result = service::show(
                item,
                &config.base_url,
                adapters::send,
                service::fetch_spot_price,
            );
            match result {
                Ok(()) => println!("Display {:#?}", &item),
                Err(e) => println!("Skipping {:#?} with error: {e}", &item),
            }

            sleep(Duration::from_secs(2 * 60));
        }
    }
}
