# TODO
- create struct for number and text objects
- Helpers for flashing light, and turning off lights
- Read in data from config and find timedelta
- add scheme to config, make "http" default
- look into src:Path for loading files
- add password as argument in config
- add port as argument in config
- add spot pricing: curl https://api.coinbase.com/v2/prices/BTC-USD/spot | jq .data.amount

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
address = "192.168.33.210"
number = '4069'

r = requests.get(
     f'http://{address}/api/show/number/{number}',
     params={
         "pair": "YT/SUBS",
         "sym": "$", 
         "tl": "NEW VIDEOS EVERY MONDAY AT 10AM EST",
         "br": "RHETT YOUTUBE SUBSCRIBERS",
     }
 )
print(r.url)
print(r.json())
```
For `$` use `%24` or let `params=` handle it


# Example API calls

```console
❯ curl --digest "http://192.168.33.210/api/status"

{"tags": ["cm.bitnodes.reachable_bitcoin_nodes", "datetime.local.date", "cm.markets.sats_per_dollar"], "is_micro": false, "showing": "cm.markets.sats_per_dollar", "version": "1.2.2", "rendered": {"number": 5925.0, "pair": ["SATS", "1USD"], "tl_text": "Value of one US Dollar, expressed in Satoshis", "label": "Value of one US Dollar, expressed in Satoshis", "contents": ["/SATS/1USD", " ", " ", "5", "9", "2", "5"], "string": null, "br_text": null, "is_error": false, "tag": "cm.markets.sats_per_dollar"}, "menu_active": false}
```

Display a number with a pair
```console
curl --http0.9 --digest "http://192.168.33.210/api/show/number/12999?pair=USD/BTC&sym=$"
```
