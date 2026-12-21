use serde_derive::Deserialize;
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::net::IpAddr;
use std::path::Path;

// primitive objects
//
#[derive(Debug, Deserialize)]
struct Endpoint {
    path: Option<String>,
}

/// Used as data class for `text` endpoint, left-aligned into 7 slots with symbol on the right
///
/// Can display `,`
///  1234567 (7 chars)    $    1 2 3 4 5 6 7 — sym dropped, no room
///  123456 (6)           $    1 2 3 4 5 6 $ — rightmost
///  12345 (5)            $    1 2 3 4 5 ␠ $ — rightmost
///  1234 (4)             $    1 2 3 4 ␠ ␠ $ — rightmost
///  123456 + pair=AB/CD  $    /AB/CD 2 3 4 5 6 $ — pair left, sym still right
#[derive(Debug, Deserialize)]
struct TextRequest {
    payload: String,
    pair: Option<String>,
    sym: Option<String>,
    tl: Option<String>,
    br: Option<String>,
}

/// Used as data data class for `number` endpoint, right-justified with symbol on the left
///
/// Can not display `,`
/// Request               Rendered contents       Notes
/// ━━━━━━━━━━━━━━━━━━━━  ━━━━━━━━━━━━━━━━━━━━━━  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
/// 123456                1 2 3 4 5 6             6 digits fit exactly
/// 123456 + sym=$        $ 1 2 3 4 5 6           sym left, no space
/// 12345 + sym=$         ␠ $ 1 2 3 4 5           sym left, one pad space
/// 99 + sym=$            ␠ ␠ ␠ ␠ $ 9 9           sym left, right-justified
/// 123456 + pair=AB/CD   /AB/CD 1 2 3 4 5 6      pair replaces leftmost digit
/// 1234567 + pair=AB/CD  /AB/CD ␠ 1. 2 3 5 /MIL  overflow garbles
/// sym=USD               ValueError: USD         crashes (render.py:280)
/// sym=bitcoin           ValueError: bitcoin     crashes (render.py:280)
#[derive(Debug, Deserialize)]
struct NumberRequest {
    number: u32,
    pair: Option<String>,
    sym: Option<String>,
    tl: Option<String>,
    br: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Config {
    ip: String,
    endpoints: Option<Vec<Endpoint>>,
    texts: Option<Vec<TextRequest>>,
    // port: Option<u16>,
    // password: Option<String>,
}

/// Converts a toml file to a string
pub fn read_toml_file() -> String {
    // read file
    let file_path =
        Path::new(env::current_dir().unwrap().to_str().unwrap()).join("src/config.toml");
    let mut file = match File::open(&file_path) {
        Ok(f) => f,
        Err(e) => panic!("no such file {} exception:{}", file_path.display(), e),
    };

    // convert toml to string
    let mut toml_str = String::new();
    match file.read_to_string(&mut toml_str) {
        Ok(s) => s,
        Err(e) => panic!("Error Reading file: {}", e),
    };
    return toml_str;
}

pub fn read_urls_from_toml_config(toml_str: String) -> Vec<String> {
    // parse toml
    let config: Config = match toml::from_str(&toml_str) {
        Ok(config) => config,
        Err(_) => panic!("Invalid config, can't parse to string"),
    };

    let ip: IpAddr = match config.ip.parse() {
        Ok(ip) => ip,
        Err(_) => panic!("Not a valid IP address"),
    };

    let endpoints = match config.endpoints {
        Some(e) => e,
        None => panic!("No Endpoints found"),
    };

    let texts = match config.texts {
        Some(t) => t,
        None => Vec::new(),
    };

    // append ip to path
    let mut urls = Vec::new();
    for endpoint in endpoints {
        match endpoint.path {
            Some(path) => urls.push(format!("http://{}/api/{}", ip.to_string(), path)),
            None => continue,
        }
    }
    // TODO
    //  Refactor this function to yield a lazy ureq
    let mut requests = Vec::new();

    for text in texts {
        let url = format!("http://{}/api/show/path{}", ip.to_string(), text.payload);
        let mut text_req = ureq::get(&url);

        // query params
        if let Some(pair) = text.pair {
            text_req = text_req.query("pair", &pair);
        };
        if let Some(sym) = text.sym {
            text_req = text_req.query("sym", &sym);
        };
        if let Some(tl) = text.tl {
            text_req = text_req.query("tl", &tl);
        };
        if let Some(br) = text.br {
            text_req = text_req.query("br", &br);
        };

        requests.push(text_req)
    }

    urls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_urls_from_toml_config_positive_case() {
        let config_str = "
            ip='127.0.0.1'
            [[endpoints]]
            path = 'show/text/Wow'
            [[endpoints]]
            path = 'pick/cm.markets.sats_per_dollar'
            ";
        assert_eq!(
            vec![
                "http://127.0.0.1/api/show/text/Wow",
                "http://127.0.0.1/api/pick/cm.markets.sats_per_dollar"
            ],
            read_urls_from_toml_config(config_str.to_string())
        );
    }

    #[test]
    #[should_panic(expected = "Invalid config, can't parse to string")]
    fn test_read_urls_from_toml_config_bad_config() {
        // bad config
        read_urls_from_toml_config("Not a valid config".to_string());
    }

    #[test]
    #[should_panic(expected = "No Endpoints found")]
    fn test_read_urls_from_toml_config_no_endpoints() {
        // missing endpoints
        read_urls_from_toml_config("ip='127.0.0.1'".to_string());
    }

    #[test]
    #[should_panic(expected = "Not a valid IP address")]
    fn test_read_urls_from_toml_config_bad_ip() {
        // missing endpoints
        read_urls_from_toml_config("ip='127.0.1'".to_string());
    }
}
