use crate::domain;
use crate::domain::Config;

/// Loads Config from file
pub fn load_config() -> Config {
    let toml_str = domain::read_toml_file();

    let config: Config = toml::from_str(&toml_str).expect("Invalid config, can't parse to string");

    println!("{:#?} ", config);

    config
}
