use crate::adapters;
use crate::domain::{Config, Item, NumberRequest, ValueRequest};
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

/// Fetches spot price from Coinbase and formats into an Item for displaying on Device
pub fn fetch_spot_price(value: ValueRequest) -> Result<NumberRequest, Box<dyn std::error::Error>> {
    let price_data = adapters::fetch_btc_usd_price()?;
    let num = NumberRequest {
        number: price_data.amount,
        pair: Some(format!("{}/{}", price_data.base, price_data.currency)),
        sym: value.sym,
        tl: value.tl,
        br: value.br,
    };
    Ok(num)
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
    fetch_price: impl FnOnce(ValueRequest) -> Result<NumberRequest, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = match item {
        Item::Text(t) => t.compose_url(base_url)?,
        Item::Number(n) => n.compose_url(base_url)?,
        Item::BtcPrice(v) => fetch_price(v.clone())?.compose_url(base_url)?,
    };

    push(url)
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

        show(
            &item,
            &config.base_url,
            |compose_url| {
                recorded_url = Some(compose_url);
                Ok(())
            },
            |_value| {
                Ok(NumberRequest {
                    number: 33,
                    pair: None,
                    sym: None,
                    tl: None,
                    br: None,
                })
            },
        )
        .unwrap();

        assert_eq!(
            Some("http://127.0.0.1/api/show/text/HiSam?pair=Happ%2FBDAY&tl=It+is+your+anniversary&br=This+one+also+has+a+limit"),
            recorded_url.as_deref()
        );
    }
}
