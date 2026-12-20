# TODO
- create struct for number and text objects
- Read in data from config and find timedelta
- add scheme to config, make "http" default
- look into src:Path for loading files
- add password as argument in config
- add port as argument in config

 1. One countdown: read a name and target date from TOML; calculate
    remaining calendar days.
 2. A display formatter: turn that into a compact number plus labels.
 3. A reliable update loop: send only when the display changes, enforce
    five-minute spacing, and handle network failures and 429s.
 4. Multiple milestones: select the nearest upcoming one.
 5. Outlook integration: replace or supplement local dates with fetched
    events.

# Resources
Ureq examples
- https://github.com/algesten/ureq
- https://crates.io/crates/ureq/2.5.0

Parsing toml files, tests included
- https://docs.rs/toml/latest/toml/
- https://github.com/toml-rs/toml/blob/main/crates/toml/examples/decode.rs

Blockclock mini push API
- https://blockclockmini.com/api

# Python Examples
- https://www.notion.so/BLOCKCLOCKmini-API-05f6c24cf71748098094508ca5b2dd7a

Numbers:
```python
request = requests.get(
   f'http://{address}/api/show/number/{number}',
   params={
       "pair": pair,
       "sym": sym,
       "tl": tl,
       "br": br,
   },
   timeout=10,
)
```


# Example API calls
```console
❯ curl --digest "http://192.168.10.138/api/status"  

{"tags": ["cm.bitnodes.reachable_bitcoin_nodes", "datetime.local.date", "cm.markets.sats_per_dollar"], "is_micro": false, "showing": "datetime.local.date", "version": "1.2.2", "rendered": {"number": null, "pair": ["DATE", null], "tl_text": "Local Date", "label": "Local Date", "contents":["D", "e", "c", " ", "2", "6", "/DATE/2022"], "string": null, "br_text": null, "is_error": false, "tag": "datetime.local.date"}, "menu_active":false}
```

```console
❯ curl --digest "http://192.168.10.138/api/status"

{"tags": ["cm.bitnodes.reachable_bitcoin_nodes", "datetime.local.date", "cm.markets.sats_per_dollar"], "is_micro": false, "showing": "cm.markets.sats_per_dollar", "version": "1.2.2", "rendered": {"number": 5925.0, "pair": ["SATS", "1USD"], "tl_text": "Value of one US Dollar, expressed in Satoshis", "label": "Value of one US Dollar, expressed in Satoshis", "contents": ["/SATS/1USD", " ", " ", "5", "9", "2", "5"], "string": null, "br_text": null, "is_error": false, "tag": "cm.markets.sats_per_dollar"}, "menu_active": false}

```
Example with `Hi You` does not work. Spaces are not rendered correctly.
```console
❯ curl --digest "http://192.168.10.138/api/status"

{"tags": ["cm.bitnodes.reachable_bitcoin_nodes", "datetime.local.date", "cm.markets.sats_per_dollar"], "is_micro": false, "showing": "static.api", "version": "1.2.2", "rendered": {"number": null, "pair": null, "tl_text": null, "label": null, "contents": ["i", "%", "2", "0", "Y", "o", "u"], "string": null, "br_text": null, "is_error": false, "tag": "static.api"}, "menu_active": false}
```
