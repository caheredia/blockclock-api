use serde::{de::Error as _, Deserialize as _, Deserializer};
use serde_derive::Deserialize;
use std::{env, fs, io};
use ureq::Agent;

/// Converts a toml file to a string
pub fn read_toml_file() -> io::Result<String> {
    let file_path = env::current_dir()?.join("src/config.toml");

    fs::read_to_string(file_path)
}

pub const COINBASE_BTC_PRICE: &str = "https://api.coinbase.com/v2/prices/BTC-USD/spot";

fn deserialize_int_from_decimal_string<'de, D>(d: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(d)?; // borrowed, no allocation
    s.parse::<f64>().map(|f| f as u32).map_err(D::Error::custom)
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct PriceData {
    #[serde(deserialize_with = "deserialize_int_from_decimal_string")]
    pub amount: u32,
    pub base: String,
    pub currency: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiResponse<T> {
    data: T,
}

fn fetch_btc_usd_price_generic(
    fetch: impl Fn(&str) -> Result<String, ureq::Error>,
) -> Result<PriceData, ureq::Error> {
    let response = fetch(COINBASE_BTC_PRICE)?;
    let respons_json: ApiResponse<PriceData> = serde_json::from_str(&response)?;

    Ok(respons_json.data)
}

pub fn fetch_btc_usd_price() -> Result<PriceData, ureq::Error> {
    let agent: Agent = Agent::config_builder().build().into();
    fetch_btc_usd_price_generic(|url| {
        let response = agent.get(url).call()?.body_mut().read_to_string()?;

        Ok(response)
    })
}

/// Send instructions in the form of http request to device
pub fn send(url: String) -> Result<(), Box<dyn std::error::Error>> {
    let agent: Agent = Agent::config_builder().build().into();
    agent.get(url).call()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetch_btc_usd_price() {
        let fake = |url: &str| {
            assert_eq!(url, "https://api.coinbase.com/v2/prices/BTC-USD/spot");

            Ok(r#"{"data":{"amount":"87250.00","base":"BTC","currency":"US"}}"#.to_string())
        };

        let result = fetch_btc_usd_price_generic(&fake).unwrap();

        assert_eq!(
            result,
            PriceData {
                amount: 87250,
                base: "BTC".to_string(),
                currency: "US".to_string()
            }
        );
    }
}
