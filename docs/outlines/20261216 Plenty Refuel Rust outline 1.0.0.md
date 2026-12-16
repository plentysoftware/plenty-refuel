20261216 · Plenty Refuel Rust outline · 1.0.0

# Plenty Refuel 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the Refuel helper, 16 December 2026, after reading the design handover 1.0.0, the family review answers (14 Dec), the new apps and privacy answers 1.2.0 (R1 to R4) and the rebuild playbook 1.0.0. **Builds:** Plenty Refuel 0.1.0 (beta), a new Australia-only app on Plenty Core, its own repo (`plentysoftware/plenty-refuel`, branch `rust`) and its own F-Droid repo (`refuel.plentysoftware.org`, set up at release). Every answer already given is reused; new questions are only in §11.

## 1. What changes from the handover (Declan's answers of 16 December)

| Handover said | Now | Why |
|---|---|---|
| Home-screen name "Plenty Refuel" (15 Q1) | **Refuel** (home screen and short name); Plenty Refuel in listings | R1 |
| Settings › "Fuel prices by state" (7.9) | Settings › **Fuel data**: every state listed, Victoria and the NT with their limits said plainly. Tapping a state: a short outline (what's in it, how often, limits), then the key box with a step-by-step how-to (§4). Same how-tos in Plenty Connect's admin pages (web and app) and on the website | R2 |
| State keys: Declan's sign-ups first (15 Q2) | Everyone sets up their own. With Plenty Connect, an admin sets them server-wide, like Home Assistant; without a server, each person adds them on the phone | R2 |
| Charging networks only once they agree (15 Q3) | Every charger location from OpenStreetMap, Open Charge Map and the government lists from day one; a network's own feed only where its terms allow public use (none found today) | R3 |
| F-Droid `refuel.plentysoftware.org/repo` (15 Q6) | Yes; DNS done (CNAME to plentysoftware.github.io, proxied); repo `plenty-refuel-fdroid` on GitHub Pages like Price Tracker's, made at release | R4 |
| MapLibre (15 Q4) | Yes (family answer 59). One map piece in Plenty Core, shared with Find | Q59 |

## 2. Takeover

None: a new app. App ID `org.plentysoftware.refuel` (debug `.debug`), app key `refuel`, version 0.1.0, version code 10 (× 10 + 1/2/3 per processor), the family's release key.

## 3. The repo

`crates/refuel` (the engine, plain Rust, tested on a computer: **done**, §5) · `crates/logic` (the app logic through the `Phone` trait) · `crates/app` (Slint screens on `plenty-ui`, its own workspace) · `android/` (manifest naming `org.plentysoftware.shell.PlentyActivity`, widget and shortcut stubs, `proguard-rules.pro` keeping `org.plentysoftware.shell.**` and the manifest classes, `-dontwarn androidx.activity.result.contract.ActivityResultContract`) · `plenty-core` submodule on `refuel-core` · `build.yml` and `release.yml` (release to its own F-Droid repo, prepared, not published).

## 4. The sources, checked on their official pages (16 December 2026)

Queensland first (Declan's state, tested at the pump).

### Queensland: Fuel Price Reporting (fuelpricesqld.com.au)
- **Gives:** every station's price for every fuel; `9999` = out of that fuel. Stations must report within 30 minutes of a change.
- **Key:** a security token (a GUID) from registering as a **data consumer**; sent as `Authorization: FPDAPI SubscriberToken=<token>`. Cost: a nominal $1 on demand (licence 1.4).
- **Endpoints** (API guide v1.7, Nov 2026), base `https://fppdirectapi-prod.fuelpricesqld.com.au`: `/Subscriber/GetCountryFuelTypes?countryId=21`, `/Subscriber/GetCountryBrands?countryId=21` and `/Subscriber/GetFullSiteDetails?countryId=21&geoRegionLevel=3&geoRegionId=1` (daily); `/Price/GetSitesPrices?countryId=21&geoRegionLevel=3&geoRegionId=1` (at most once a minute). Prices in tenths of a cent (1969 = 196.9c).
- **Sign-up steps:** 1. Open fuelpricesqld.com.au, choose Data consumer. 2. Fill in the form (name, email, Data consumer). 3. Accept the Fuel Price Data Licence. 4. Wait for the email with the token. 5. Paste it into Refuel (or the Plenty Connect admin page) and Save.
- **Credit:** "Based on or contains data provided by the State of Queensland (Department of Energy and Climate) 2026…" (licence 4.3, in full on the station screen and About). No government logos; keep state data apart from other sources.
- **Report a wrong price:** https://notify-fuel-prices.treasury.qld.gov.au/

### New South Wales, ACT and Tasmania: NSW Fuel API (FuelCheck)
- **Gives:** every FuelCheck price: NSW, Tasmania (v2, `states=NSW|TAS`) and the ACT stations that joined FuelCheck (voluntary since Nov 2022).
- **Key:** API key and secret from your own app on api.nsw.gov.au; free plan **2,500 calls a month** (confirmed). Token: `GET https://api.onegov.nsw.gov.au/oauth/client_credential/accesstoken?grant_type=client_credentials` with Basic key:secret, lasts about 12 hours. Data calls send `Authorization: Bearer`, `apikey`, `transactionid`, `requesttimestamp` (UTC `dd/MM/yyyy hh:mm:ss AM`).
- **Endpoints:** `GET /FuelCheckRefData/v2/fuel/lovs?states=NSW|TAS` (stations, weekly; also needs `if-modified-since`), `GET /FuelPriceCheck/v2/fuel/prices?states=NSW|TAS` (first call of the day), `…/prices/new` (after). Prices c/L with one decimal; codes U91, P95 (U95), P98 (U98), E10, E85, DL (Diesel), PDL (Premium diesel), LPG.
- **Sign-up steps:** 1. api.nsw.gov.au › Sign up › Create a new account. 2. Tap the activation link (can take a day). 3. My Account › Add a new App. 4. Name it, choose Fuel API, Create APP. 5. Wait for the approval email; open the app for its API Key and Secret. 6. Paste both and Save.
- **Report:** https://www.service.nsw.gov.au/transaction/report-fuel-price-mismatch

### Western Australia: FuelWatch
- **Gives:** today's prices and tomorrow's (published by 2:30 pm WA time; prices hold 24 hours from 6 am). **No key.**
- **Endpoint:** `https://www.fuelwatch.wa.gov.au/fuelwatch/fuelWatchRSS?Product=<1,2,4,5,6,10,11>&Day=today|tomorrow` (whole state). No E10 product.
- **Credit:** FuelWatch named as the source with a link to www.fuelwatch.wa.gov.au.
- **Report:** https://www.fuelwatch.wa.gov.au/contact (1300 30 40 54).

### South Australia: Fuel Pricing Information Scheme
- **Gives:** prices, opening hours, out of stock (`9999`); report within 30 minutes.
- **Key:** subscriber token from registering as a **data publisher** (the only kind); $1.10 on demand. Same API as Queensland, base `https://fppdirectapi-prod.safuelpricinginformation.com.au`, `geoRegionId=4`.
- **Sign-up steps:** 1. Read the Data Publisher terms (safuelpricinginformation.com.au/publishers.html). 2. Fill in the registration form. 3. Wait for the token email. 4. Paste and Save.
- **Terms that shape the app:** prices free to people (they are); the statement "Based on or contains data provided by the State of South Australia…"; people must be able to complain to the state at once if a price isn't current (Report a wrong price on every SA station).
- **Report:** https://forms.sa.gov.au/#/form/6029c6a9ad9c5a1dd463e6db (131 882).

### Victoria: Servo Saver Public API (Service Victoria)
- **Gives:** every station's prices, **at least 24 hours old** (so every Victorian price says "Yesterday's price"); `isAvailable: false` = out.
- **Key:** an API Consumer ID (`x-consumer-id`), new UUID per call (`x-transactionid`), a User-Agent. At most 10 calls a minute; Refuel calls once a day.
- **Endpoints:** base `https://api.fuel.service.vic.gov.au/open-data/v1`: `/fuel/prices`, `/fuel/reference-data/brands`.
- **Sign-up steps:** 1. Open the Servo Saver Public API page, tap Apply. 2. Agree to the terms and fill in the form. 3. Wait for the Consumer ID email (Service Victoria says there are delays). 4. Paste and Save.
- **Credit:** "© State of Victoria accessed via the Victorian Government Service Victoria Platform" (CC BY 4.0). The data may not be changed before it's shown.
- **Report:** in the Service Victoria app's Servo Saver ("report an issue"); Refuel links consumer.vic.gov.au's fuel price reporting page.

### Northern Territory
- **No API for apps** (MyFuel NT is a website only). Shown as "Not offered", with a link to MyFuel NT. Contact for an API: NT Consumer Affairs, consumer@nt.gov.au, 1800 019 319.

### Chargers (R3)
- **Open Charge Map:** `https://api.openchargemap.io/v3/poi?countrycode=AU&boundingbox=(N,W),(S,E)`, key in `X-API-Key` from your own OCM account, CC BY 4.0 (not BY-SA as the handover said). Types 25/1036 Type 2, 33 CCS2, 2 CHAdeMO.
- **OpenStreetMap:** Overpass `amenity=charging_station` by fixed 0.5° square; ODbL. The public Overpass server discourages app use, so with Plenty Connect the server fetches it for the household; alone, Refuel asks only for the squares it needs, once a month each (§11 Q2).
- **Government lists:** QLD TMR CSV (CC BY 4.0, last changed Sept 2022), NSW TfNSW CSV (CC BY, file address read from its CKAN listing), VIC DEECA WFS GeoJSON (CC BY 3.0 AU, 152 government-funded sites).
- **Networks:** no network publishes an open feed (Tesla, Evie, Chargefox checked); their sites come from the open sources.

## 5. The engine (`crates/refuel`): built, 74 tests pass

Money in tenths of a cent then cents (half up); fuels and the starred bar with Other; records (`car`, `place`, `discount`, `alert`, `fillup`, unknown fields kept); fill-up cost; worth the drive (straight line × 1.3); **charge time and cost with §8.4's worked example** (77 kWh, 20→80%, 350 kW, car 175 kW: about 24 min, 46.2 kWh, $28.18); AC losses; time rounding; L/100 km, kWh/100 km, cost per km, this month in the person's zone; freshness (live, old at 3 days, hidden at 14, Victoria's yesterday, WA's tomorrow, out of stock); discounts never below zero; Cheapest and Closest like with like; chargers merged (50 m, same operator, most official field wins); the NSW budget (Sydney months, tokens counted, slowed and used-up words); history (changes only, pruning, Trends' days and brands); alerts (once per drop, re-arm, quiet hours); fill-ups CSV both ways and the `PLENTYREFUEL1:` file; settings and phone-only keys; every parser against saved sample answers; **the privacy test** (no request carries a position finer than the grid).

## 6. Plenty Core pieces (branch `refuel-core`, worktree `~/plenty/plenty-core-refuel`)

Checked against main (0.28.0), `talk-core` and `bookmarks-core`: no name clashes.

| # | Piece | Where |
|---|---|---|
| 1 | **Call budget helper** (built): per key per month, persisted, `spacing` gives slowed/stopped | `plenty-sync::budget` |
| 2 | **The shared map** (Refuel and Find): MapLibre Native in a small shell library `android-map` (as `android-camera`), drawn under the see-through Rust screen; labelled pins (pill, accent "best" pill with a star, ringed chosen pin), clustering, my-location dot, go to my location, tap a pin → Rust, the credit line drawn by `plenty-ui`; tiles from Plenty Connect's maps when the server offers them, else OpenFreeMap | shell `map`, `plenty-ui::pins` |
| 3 | **`ChipsWithMore`**: starred chips, then a dashed Other chip with a menu in sections, a 48dp star a row, footer, look once; chips that don't fit move into the menu | `plenty-ui` |
| 4 | **`NumbersRow` units**: a value's unit as a smaller second line | `plenty-ui` |
| 5 | **Band chart**: a line with a min–max band and a second dashed line, with its spoken summary | `plenty-ui::chart` |

## 7. Plenty Connect (branch `refuel-connect`, the **Rust server** that ships since 0.30.0)

`refuel` collection (cars may be shared); feature `refuel-prices` (admin's server-wide keys and how-tos on the web page and the app's admin pages, fetching on a schedule, changes-only history, the NSW budget, `/refuel/v1/sources|stations|prices|history|area`; keys never sent to phones); `refuel-chargers` (weekly merged list, `/refuel/v1/chargers?state=`); Home Assistant sensors `plenty_refuel_<place>_<fuel>_cheapest`; black-box tests through a draft PR, never Declan's server.

## 8. The app's screens, in build order

First open, Step 1 and 2, Use Plenty Connect?; Map (the shared map, pins, the floating card); Nearby fuel and charging; a station, a charger, the calculator; Saved; Trends; Fill-ups and its forms; Add an alert, a discount, a car; Settings in the family order (§7 of the handover, **Fuel data** per R2, each state's page); widgets (Cheapest nearby, Saved stations) and three shortcuts.

## 9. How long

Part A (laptop): outline, engine, Core pieces, logic and screens with a green Build, Plenty Connect's pieces with green tests, the website pages: one long session and a follow-on. Part B (the Pixel): every screen, Townsville prices against the pump, screenshots.

## 10. Held, each with the suggestion being built

- **Plenty Connect map tiles:** Find's tiles feature doesn't exist yet (the server keeps CoMaps regions only). Suggestion: the map piece takes any style address; OpenFreeMap until Find adds a tiles feature, then Refuel uses it with no change.
- **Charging networks' own feeds:** none public. Suggestion: the Charging networks page says "None yet"; added if one publishes an open feed.

## 11. Truly new questions

1. **Queensland and South Australia say their API is for server-to-server calls**, "not intended to be called by large numbers of end users directly via websites or Apps", and Queensland's public-app licence is for *publishers*. A person using their own consumer token on their own phone is "for their own purposes" (licence 2.1), at one call a refresh. **Suggestion (built):** keep the phone key box for both, saying the token is for the person alone; recommend Plenty Connect (one call for the household) in the how-to; Plenty Software doesn't register as a publisher. If you'd rather, the phone box can be dropped for QLD and SA, leaving them server-only.
2. **Overpass (OpenStreetMap) discourages direct app use.** **Suggestion (built):** server fetches it for households; a phone alone asks per 0.5° square at most once a month, and the OpenStreetMap switch says so.
3. **Queensland's and SA's licences let the state ask for usage numbers** (monthly people by region). Refuel keeps none. **Suggestion:** answer "Refuel keeps no usage numbers" if ever asked; nothing built.
