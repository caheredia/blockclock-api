# TODO
- add spot pricing: curl https://api.coinbase.com/v2/prices/BTC-USD/spot | jq .data.amount
  - How should we call this out in the config? tags: spot-price, time, temperature, etc. 
- Helpers for flashing light, and turning off lights
- Read in data from config and find timedelta
- add scheme to config, make "http" default
- look into src:Path for loading files
- https://spotlight.soy/detail?article_id=swpoxdmfd
- How should the program behave when no endpoints are present? A graceful shutdown or a panic?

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

Dislpay examples
- https://spotlight.soy/detail?article_id=swpoxdmfd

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
Display number with symbol
```console
  ❯ curl --http0.9 "http://192.168.33.210/api/show/number/1278?sym=USD" | jq
  % Total    % Received % Xferd  Average Speed  Time    Time    Time   Current
                                 Dload  Upload  Total   Spent   Left   Speed
100    220   0    220   0      0    109      0           00:02            118
{
  "rendered": {
    "number": null,
    "pair": null,
    "tl_text": null,
    "label": null,
    "contents": [
      " ",
      " ",
      "$",
      "1",
      "2",
      "7",
      "8"
    ],
    "string": null,
    "br_text": null,
    "is_error": false,
    "tag": "static.api"
  },
  "status": "Worked"
}
```

Display time
```console
curl --http0.9 "http://192.168.33.210/api/show/text/12:06PM"

{
  "rendered": {
    "number": null,
    "pair": null,
    "tl_text": null,
    "label": null,
    "contents": [
      "1",
      "2",
      ":",
      "0",
      "6",
      "P",
      "M"
    ],
    "string": null,
    "br_text": null,
    "is_error": false,
    "tag": "static.api"
  },
  "status": "Worked"
}
```
# BLOCKCLOCK mini: verified device behavior (firmware 1.2.3, tested 2026-12)

The display has 7 slots per line. Key facts found by testing against a real device:

Text endpoint (`/api/show/text/FOO`)
- payload is right-padded with spaces to 7 chars; overflow is trimmed from the LEFT
- `pair=` steals slot 0 and, because of pad-then-trim, ALWAYS eats the first
  character of the payload — even a 5-char one: `HiBab?pair=AB` renders
  `/AB i B a b ␠ ␠`, not a clean fit
- no-slash pairs (`pair=HAPP`) behave the same on this firmware; contrary to
  the docs' "top line" note, they still take slot 0 of the main line

Composing text + pair (the working recipe)
1. `GET /api/show/text/HiBaby?tl=It+is+your+anniversary`  — re-renders the whole line
2. `GET /api/ou_text/6/HAPP/BDAY`                         — patches slot 6 only

   result: `H i B a b y /HAPP/BDAY`, text intact, pair visible, tl line shown

- order matters: a full-line push clobbers ou_text patches, so always send
  `ou_text` AFTER the text call
- `ou_text` is max 4 chars per line (sometimes 5 if narrow); slot 0 is leftmost
- `/api/image/{0..6}/{name}` likewise places a logo/image in a specific slot

Rate limiting
- docs: update no more than once per minute; recommended pace is every 5 minutes
- exceeding it returns 429 with `{"error": "Please wait X seconds"}`;
  during e-ink animation you also get `{"error": "Display busy animating"}`
- observed cooldowns up to ~53s, consistent with a ~60s rolling window
- `/api/status` reads are NOT rate limited — poll freely
- each push (text or ou_text) counts against the limit; don't fire them
  back-to-back

Overwrites
- pushed data is replaced by the clock's normal pull data at the top of the
  next 5-minute interval (or less often) unless updates are set to manual
  via `/api/action/pause`

Firmware regression: sym= logo values (verified 2026-12, both firmwares)
- 1.2.3: `/api/show/number/99?sym=bitcoin` renders the literal string
  `bitcoin` into the slot and the device flips to `showing: "err.problem"`;
  `sym=$` still renders fine — the logo mapping (bitcoin/litecoin/USD) is
  broken regardless of available slots
- 1.2.2: same call renders `contents: [..., "=bitcoin", "9", "9"]` — the
  `=` prefix marks a logo glyph; restored via rollback on the Firmware page
- HTTP was flaky on 1.2.3 (empty replies, timeouts — web UI websocket kept
  dropping); on 1.2.2 after rollback, responses are fast and stable
- "Get Latest" would re-apply 1.2.3 and re-break the logos

## Example recipe session

```console
curl "http://192.168.33.210/api/show/text/HiBaby?tl=It+is+your+anniversary"
# wait out the rate limit (~60s)
curl "http://192.168.33.210/api/ou_text/6/HAPP/BDAY"
curl "http://192.168.33.210/api/status"
# contents: ["H","i","B","a","b","y","/HAPP/BDAY"]
```

LED flash behavior (verified 2026-12, firmware 1.2.2)
- "Flash Lights When Changing" (`led_chg`, set via the web UI) is enabled
  (red) on this device, but manual API pushes do NOT trigger it: pushing
  `/api/show/number/...` with changed content produces no flash
- the auto-flash appears tied to the clock's own interval/tag-rotation
  changes; with Update Rate set to Manual, nothing changes on its own, so
  the only flash left is the explicit endpoint
- `/api/lights/flash` runs the configured flash animation and returns
  {"status": "Flashed some lights"} ("Flashing disabled" if led_chg is Off);
  to light up on a push, call it explicitly right after the push
- the flash blocks the (single-threaded) HTTP server while it animates:
  observed 2-20s for the call itself, and follow-up requests queue behind
  it until the loop frees up
- `/api/lights/{RRGGBBWW|RGBW|RGB|off|white}` sets the LEDs directly
