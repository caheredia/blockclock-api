use crate::adapters;
use crate::domain::{Config, Item};
use ureq::Agent;
use url::Url;

/// Loads Config from file
pub fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    let toml_str = adapters::read_toml_file()?;

    Ok(toml::from_str(&toml_str)?)
}

/// Convert Config to Items
pub fn make_items(config: &Config) -> Vec<Item> {
    let mut items = Vec::new();

    for text in &config.texts {
        items.push(Item::Text(text.clone()))
    }

    for numbers in &config.numbers {
        items.push(Item::Number(numbers.clone()))
    }

    items
}

/// Display item
/// The caller supplies the real sender:
///
///  show(item, &base_url, |url| {
///      agent.get(url).call()?;
///      Ok(())
///  })?;
///
pub fn show(
    item: &Item,
    base_url: &Url,
    push: impl FnOnce(String) -> Result<(), Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = match item {
        Item::Text(t) => t.compose_url(base_url)?,
        Item::Number(n) => n.compose_url(base_url)?,
        Item::BtcPrice(_) => todo!(),
    };

    push(url)
}

pub fn send(url: String) -> Result<(), Box<dyn std::error::Error>> {
    let agent: Agent = Agent::config_builder().build().into();
    agent.get(url).call()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_show() {
        let config_str = "
            base_url='http://127.0.0.1'

            [[texts]]
            payload = 'HiSam'
            pair = 'Happ/BDAY'
            tl = 'It is your anniversary'
            br = 'This one also has a limit'
            ";

        let config: Config = toml::from_str(config_str).unwrap();
        let item = &make_items(&config)[0];

        let mut recorded_url = None;

        show(&item, &config.base_url, |compose_url| {
            recorded_url = Some(compose_url);
            Ok(())
        })
        .unwrap();

        assert_eq!(
            Some("http://127.0.0.1/api/show/text/HiSam?pair=Happ%2FBDAY&tl=It+is+your+anniversary&br=This+one+also+has+a+limit"),
            recorded_url.as_deref()
        );
    }
}
