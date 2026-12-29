use serde_derive::Deserialize;
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use url::Url;

// primitive objects

/// Used as data class for `text` endpoint. The display has 7 slots.
/// Text is right-padded with spaces to 7 chars, then trimmed from the
/// LEFT when the content doesn't fit (e.g. when `pair` takes a slot).
///
/// Verified empirically against firmware 1.2.3 (2026-12):
///
/// Request                          Rendered contents         Notes
/// ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  ━━━━━━━━━━━━━━━━━━━━━━━   ━━━━━━━━━━━━━━━━━━━━━━━━━━
/// HiBaby                           H i B a b y ␠             right-padded, fits
/// HiBaby7                          H i B a b y 7             7 chars fit exactly
/// HiBaby  + pair=AB/CD             /AB/CD i B a b y ␠        pair steals slot 0;
///                                                             H left-trimmed away
/// HiBab   + pair=AB                /AB i B a b ␠ ␠           even short payloads
///                                                             lose their first char
/// HiBaby  + pair=HAPP              /HAPP i B a b y ␠         no-slash pair still
///                                                             steals slot 0 (no
///                                                             separate top line)
/// HiBaby, then ou_text/6/HAPP/BDAY H i B a b y /HAPP/BDAY    ou_text patches a
///                                                             single slot; send it
///                                                             AFTER the text call
///
/// Takeaways:
/// - never combine `pair` with a text payload: pad-then-trim always
///   costs the first character, regardless of payload length
/// - to show text and a pair together: send `text/...` first (it
///   re-renders the whole line), then `/api/ou_text/{slot}/{over}/{under}`
///   (max 4 chars per line, sometimes 5 if narrow) which composes into
///   one slot without disturbing the rest
/// - `tl=` (top left) and `br=` (bottom right) render as separate
///   tiny-text lines and do not consume main slots
/// - dots and commas combine with the left-adjacent character, so e.g.
///   "1,234,567" fits in 7 slots ("1," and "4," share a position)
/// - pushes are rate limited to at most 1/minute (docs recommend every
///   5 minutes); a 429 body is {"error": "Please wait X seconds"} or
///   {"error": "Display busy animating"} — wait and retry
/// - `/api/status` reads are not rate limited
///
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
/// sym=bitcoin (1.2.3)   "bitcoin" (literal)     logo mapping broken: renders
///                                               text, device flips to
///                                               showing "err.problem"
/// sym=bitcoin (1.2.2)   "=bitcoin"              renders the logo glyph;
///                                               `=` prefix marks it special
///
/// Verified against firmware 1.2.3 (2026-12): number/0 + pair=Happ/BDAY
/// renders ['/HAPP/BDAY', '␠', '␠', '␠', '␠', '␠', '0'] — pair takes slot 0,
/// number right-justified in the remaining six. Verified 2026-12 on both
/// firmwares: sym=bitcoin is broken on 1.2.3 (literal text + err.problem)
/// and works on 1.2.2 (=bitcoin marker); sym=$ works on both. Remaining
/// rows are from notes/docs and were not re-verified.
#[derive(Debug, Deserialize)]
struct NumberRequest {
    number: u32,
    pair: Option<String>,
    sym: Option<String>,
    tl: Option<String>,
    br: Option<String>,
}
// TODO: add a frequency parameter
#[derive(Debug, Deserialize)]
struct Config {
    base_url: String,
    texts: Option<Vec<TextRequest>>,
    numbers: Option<Vec<NumberRequest>>,
}

/// Builds an array of query parameters
fn build_query_params<'a>(pairs: &[(&'a str, Option<&'a String>)]) -> Vec<(&'a str, &'a String)> {
    let mut params = Vec::new();

    for &(key, value) in pairs {
        if let Some(value) = value {
            params.push((key, value));
        }
    }
    params
}

impl TextRequest {
    fn query_string(&self, ip: &str) -> Result<String, url::ParseError> {
        let params = build_query_params(&[
            ("pair", self.pair.as_ref()),
            ("sym", self.sym.as_ref()),
            ("tl", self.tl.as_ref()),
            ("br", self.br.as_ref()),
        ]);

        let base_url = format!("{ip}/api/show/text/{}", &self.payload);

        let url = Url::parse_with_params(&base_url, params)?;
        Ok(url.as_str().to_string())
    }
}

impl NumberRequest {
    fn query_string(&self, ip: &str) -> Result<String, url::ParseError> {
        let params = build_query_params(&[
            ("pair", self.pair.as_ref()),
            ("sym", self.sym.as_ref()),
            ("tl", self.tl.as_ref()),
            ("br", self.br.as_ref()),
        ]);

        let base_url = format!("{ip}/api/show/number/{}", &self.number);

        let url = Url::parse_with_params(&base_url, params)?;
        Ok(url.as_str().to_string())
    }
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

pub fn generate_urls_from_toml_config(
    toml_str: String,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // parse toml
    let config: Config = toml::from_str(&toml_str).expect("Invalid config, can't parse to string");

    let base_url: Url = Url::parse(&config.base_url).expect("Not a valid base URL");
    // TODO look for one liner to unpack this
    let texts = match config.texts {
        Some(t) => t,
        None => Vec::new(),
    };

    let numbers = match config.numbers {
        Some(n) => n,
        None => Vec::new(),
    };

    let mut requests = Vec::new();

    for text in texts {
        let text_url = base_url
            .join(&format!("api/show/text/{}", text.payload))
            .map_err(|e| format!("Invalid URL {}", e))?;

        let mut text_req = ureq::get(text_url.as_str());
        // TODO: Refactor query params into helper function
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

    for num in numbers {
        let num_url = base_url
            .join(&format!("api/show/number/{}", num.number))
            .map_err(|e| format!("Invalid URL {}", e))?;

        let mut num_req = ureq::get(num_url.as_str());

        // query params
        if let Some(pair) = num.pair {
            num_req = num_req.query("pair", &pair);
        };
        if let Some(sym) = num.sym {
            num_req = num_req.query("sym", &sym);
        };
        if let Some(tl) = num.tl {
            num_req = num_req.query("tl", &tl);
        };
        if let Some(br) = num.br {
            num_req = num_req.query("br", &br);
        };

        requests.push(num_req)
    }

    let urls: Vec<String> = requests
        .iter()
        .map(|r| r.uri_ref().unwrap().to_string())
        .collect();
    return Ok(urls);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_urls_from_toml_config_text() {
        let config_str = "
            base_url='http://127.0.0.1'

            [[texts]]
            payload = 'HiSam'
            pair = 'Happ/BDAY'
            tl = 'It is your anniversary'
            br = 'This one also has a limit'
            ";
        let config: Config = toml::from_str(config_str).unwrap();
        let text = &config.texts.unwrap()[0];

        assert_eq!(
            "http://127.0.0.1/api/show/text/HiSam?pair=Happ%2FBDAY&tl=It+is+your+anniversary&br=This+one+also+has+a+limit",
            text.query_string(&config.base_url).unwrap()
        );
    }

    #[test]
    fn test_read_urls_from_toml_config_numbers() {
        let config_str = "
            base_url='http://127.0.0.1'

            [[numbers]]
            number = 1299
            tl = 'The money'
            sym = 'USD'
            ";

        let config: Config = toml::from_str(config_str).unwrap();
        let num = &config.numbers.unwrap()[0];

        assert_eq!(
            "http://127.0.0.1/api/show/number/1299?sym=USD&tl=The+money",
            num.query_string(&config.base_url).unwrap()
        );
    }

    #[test]
    #[should_panic(expected = "Invalid config, can't parse to string")]
    fn test_read_urls_from_toml_config_bad_config() {
        // bad config
        generate_urls_from_toml_config("Not a valid config".to_string());
    }

    #[test]
    #[should_panic(expected = "Not a valid base URL: RelativeUrlWithoutBase")]
    fn test_read_urls_from_toml_config_bad_ip() {
        // missing endpoints
        generate_urls_from_toml_config("base_url='127.0.1'".to_string());
    }
}
