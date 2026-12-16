20261215 · Plenty Refuel design handover · 1.0.0

# Plenty Refuel: design handover

**For:** Claude Code, building Plenty Refuel in Rust on Plenty Core. **From:** the Plenty Refuel design chat, 14 and 15 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0, the new-app starter 3.2.0, the 9 December 2026 fuel app research chat, and the Plenty Find map decisions. **Replaces:** nothing (first handover).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory (the definition of done)
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

1. **The job:** build Plenty Refuel 0.1.0, a new Android app that shows **fuel prices** (U91, U95, U98, E10, E85, Diesel, Premium diesel, LPG) from each Australian state's official price feed, and **EV chargers** (plugs, output, network, price) from OpenStreetMap, Open Charge Map and the government charger lists, with a **charge calculator**, your **cars**, your **discounts**, **price alerts**, **trends**, **fill-ups** and **widgets**.
2. **It works alone and with Plenty Connect.** On its own, the phone fetches the states it has keys for (plus WA, which needs none) and every charger source. With Plenty Connect, the household's server fetches the states the admin has keys for and keeps 12 months of history for everyone. Local first, always.
3. **Its own brand, not a Plenty App:** Declan keeps the Plenty Apps family free of Australia-only apps. Refuel has its own repo (`plentysoftware/plenty-refuel`) and its own F-Droid repo, but **follows this Standard in full** (look, Settings, words, Rust, Plenty Core, Plenty Connect), like Little Joey.
4. **Never change without a design chat:** the bars and tabs, the starred-fuel bar with **Other**, the colours, the icon, the Settings order, any wording on screen. New screens, settings or features go in `docs/STATUS.md` under Open questions.
5. **Privacy line that must hold:** the person's location never leaves the phone. Refuel downloads each state's whole list (or the household server's copy) and picks the nearby stations itself. Never send coordinates to a government feed, Open Charge Map or OpenStreetMap; ask them by state or by a coarse fixed grid square (§8.9).
6. **Where to ask:** questions go in `docs/STATUS.md` under Open questions; decisions you make go under Decisions made for Declan (Standard rule 0.3).

---

## 2. Decisions Declan made

| Decision | Why | When |
|---|---|---|
| Name **Plenty Refuel** (not Plenty Fuel) | "Refuel" covers petrol, diesel, LPG and electricity | 14 December 2026 |
| Its own repo and own F-Droid repo, under Plenty Software, **not** in the Plenty Apps family | The Plenty Apps family has no Australia-only apps | 14 December 2026 |
| Follows the Plenty look in full (icons, logo, Settings, frame) | Uniformity | 14 December 2026 |
| Works **standalone and with Plenty Connect**, local as much as possible | Local first | 14 December 2026 |
| Every state with an open feed; **Victoria included, labelled "Yesterday's prices"** | Victoria's open feed runs 24 hours late | 14 December 2026 |
| No crowdsourced prices | A small circle can't keep prices current; government feeds are good | 9 December 2026 |
| Price history kept **12 months by default**, longer if chosen | His plan | 9 December 2026 |
| Each household gets its own state keys; Declan's keys never ship in code | Keys in open-source code break state terms | 9 and 14 December 2026 |
| Chargers from OpenStreetMap **and** Open Charge Map **and** official sources (government lists; networks such as RACV/Chargefox, Evie when they agree) | Not OSM alone | 14 December 2026 |
| Charge calculator: battery kWh, now %, target %, car's limits, charger kW, price | His ask | 14 December 2026 |
| **All suggested features in:** cars, discounts, "worth the drive?", price alerts, trends, WA tomorrow prices, out-of-stock, report a wrong price, fill-ups, directions to Plenty Maps, widget, Home Assistant sensors | "Add all features" | 14 December 2026 |
| Same map as Plenty Find (OpenStreetMap tiles from Plenty Connect, OpenFreeMap when there's no server) | One map piece for the company | 14 December 2026 |
| Fuel names **U91, U95, U98, E10, E85, Diesel, Premium diesel, LPG** (never P95/P98) | U91 is petrol too; consistent naming | 14 December 2026 |
| The top bar shows **only starred fuels and charging**, then an **Other** button with a menu of the rest (each with a star) | No sideways scrolling; your usual fuels only | 14 December 2026 |
| Colours: **ocean blue #164E7A** bars, **orange #FF8A3D** accent | Declan rejected violet, teal, olive and light blue | 14 December 2026 |
| Icon **A, the steel jerry can**: an old-school steel can with its pressed X, an orange charge bolt on its side and a fuel gauge on full above it | His idea; option A chosen | 15 December 2026 |
| App layout approved: Map · Nearby · Saved · Trends · Fill-ups | Approved with the chip change | 14 December 2026 |

---

## 3. The app: what stays the same

| Thing | Value |
|---|---|
| Full name | Plenty Refuel |
| Short name (Settings header, words) | Refuel |
| Home-screen name | **Plenty Refuel** (own brand, like Little Joey); see §15 Q1 |
| App ID | `org.plentysoftware.refuel` (debug `.debug`) |
| Repo | `plentysoftware/plenty-refuel` (Declan creates it) |
| F-Droid repo | its own, `refuel.plentysoftware.org/repo` (see §15 Q6) |
| Signing | the family's one release key (`PLENTY_KEYSTORE_B64` …) |
| App colour | `#164E7A` (white text and icons on it, 8.7 : 1) |
| Accent | `#FF8A3D` (dark text on it 8.1 : 1; on true black 9.0 : 1) |
| Pill behind the chosen tab | the app colour mixed 25% with white |
| Theme default | True black |
| Bottom bar | **Map · Nearby · Saved · Trends · Fill-ups** (5 tabs, icons map, list, star, trend line, drop) |
| Launcher icon | `Plenty Refuel.svg` (steel jerry can, gauge, orange bolt, on `#164E7A`), themed icon `Plenty Refuel themed.svg` |
| Version | 0.1.0 (beta) |
| Android | 8.0 or newer |
| Licence | GPL-3.0 |

---

## 4. Today's app against the Standard

New app: skipped.

---

## 5. The screens

Every screen follows the layout sheet: true black background, app-colour bars with curved corners, rounded cards (`#1C1C1E` in True black), grey labels, one accent main action. Pictures are named `20261215 Plenty Refuel <nn> <screen>.png`. **Numbers in the pictures are test data; §8's rules win** where a picture's sum differs.

### 5.1 The top bar on every main tab (shared)

- Title = the tab's name, then icons in order (only those that apply): **Charge calculator** (Nearby, when Charging is chosen) · filter · sort · ⋮ · **cog last**.
- Search bar under the title saying what it searches ("Search a place or station", "Search stations", "Search chargers and networks", "Search saved", "Search fill-ups").
- **The fuel bar** (Map, Nearby, Saved, Trends): the person's **starred** choices as chips (chosen one filled white with app-colour text, others outlined white), then **Other** (dashed outline, a small bolt, a ⏷). With the test data: `U91` · `⚡ Charging` · `⚡ Other ⏷`.
  - **Other** opens a `PlentyMenu` card under it (picture 02): **Fuel** U91, U95, U98, E10, E85, Diesel, Premium diesel, LPG; **Charging** ⚡ Charging (your car's plugs), ⚡ CCS2 fast, ⚡ Type 2, ⚡ CHAdeMO. Each row: tap the name to look once (the chip bar shows it as a temporary chosen chip until another is chosen); tap its **star** (48dp) to star or unstar it. Footer line: "Starred ones stay in the bar. Tap a name to look once."
  - Only fuels a state reports appear (E85 and Premium diesel are hidden where no source offers them).
  - Starred chips are never more than fit without scrolling at the current text size; any that don't fit move into Other (with their star kept).
- Fill-ups' chip bar is the cars instead: each car, then **All cars**.

### 5.2 Picture 01 · Map

- Full-screen map (the shared map piece, §12) under the top bar. Price pins: a dark rounded pill with the price ("196.9"); the **cheapest in view** is an accent pill with a star and the price; the chosen pin has a white ring. Charging mode shows kW pins ("350") with the same rules (fastest for your car gets the accent).
- **Go to my location** round button (48dp) at the right, above the card.
- Map credit line: "© OpenStreetMap contributors · OpenFreeMap" (or the server's tile credit).
- The chosen station's **card** floats above the bottom bar: initial in a circle, name, "1.2 km · Open until 10 pm", "Fill up about $98.20 · 9 min ago", price large on the right with "U91 c/L". Tap opens the station (picture 04). No pull-up sheet.

### 5.3 Picture 02 · Map with Other open

As 5.1. The rest of the screen dims; tap outside or Back closes the menu.

### 5.4 Picture 03 · Nearby (fuel)

- Under the bar, two pills: the **car** ("Family hybrid · 55 L ⏷", tap to switch cars) and the **area** ("Within 5 km", tap for 2, 5, 10, 20 km).
- Line: "Cheapest first · cents a litre" (follows the sort).
- Station cards: initial · name · "distance · opening hours" · third line: "Fill up about $96.30 · 4 min ago", or "With your 4c discount · 20 min ago" (then the discounted price, the full price crossed out under it), or "Out of U91 · reported 2 hr ago" (price shown as "None", greyed). Right: price; tags **Cheapest** (accent pill, price in accent) or **Closest** (grey word).
- Victoria: every price carries a small grey "Yesterday's price" line instead of the "x min ago" time. WA shows "Tomorrow: 189.9" under today's price after 2:30 pm.
- Sort (shared picker): Price · Distance · Fill-up cost · Last updated. Filter: brands (hide any), open now, show out of stock.

### 5.5 Picture 04 · A station

Sub-screen bar: back · station name · ☆ Save · ⋮ (Share · Report a wrong price · Hide this brand). Cards, top to bottom:
1. Address line and "1.2 km away · Open until 10 pm today".
2. **Prices**: one row per fuel: fuel name (your car's fuel tagged **Your fuel** in an accent pill), "9 min ago", price. WA adds "Tomorrow" rows; Victoria shows "Yesterday's prices" in this card's title.
3. **Your car**: "Fill up, about 50 L" and the cost; then the **worth the drive?** line, e.g. "United Condon is 4c cheaper but 1.2 km further. You'd save about $1.70 after the extra fuel." (or "This is the cheapest near you.").
4. **Last 30 days** chart of your fuel here, "Low 189.9 · High 209.9", spoken summary.
- Pinned at the foot: **Directions** (full-width accent button; opens Plenty Maps if installed, else Android's chooser, per Map and list › Directions open in), then the link **Report a wrong price** (opens the state's own report page, §8.8) and the source credit ("From Queensland's fuel price reporting").

### 5.6 Picture 05 · Nearby (charging)

As 5.4 with **⚡ Charging** chosen. Pills: car ("Family EV · 77 kWh ⏷"), plugs ("CCS2 and Type 2": your car's plugs, tap to change), networks ("All networks"). Line: "Fastest for your car first · 20% to 80%" (the range from the calculator's last values). Cards: network initial · site name · "6.8 km · CCS2 · 4 plugs · 61c/kWh" · "About 24 min · about $28.20" · right: kW large, "kW" under. Free chargers say "Free". Where a network shows prices only in its app: "price in Tesla's app".

### 5.7 Picture 06 · A charger

Bar: back · site name · Charge calculator · ☆ · ⋮. Cards: network and address, "6.8 km away · Open 24 hours · 61c/kWh"; **plugs** (one row per plug type: plug icon, "CCS2", "DC fast · 4 plugs · fits your car" or "not for your car", output "350 kW", greyed when it doesn't fit); **your car** ("Family EV · 20% to 80%", **About 24 min** large, "46.2 kWh · about $28.20 · your car takes up to 175 kW, so that's its top speed here. Slower above 80%.", link **Change the numbers** → calculator); **live availability** ("Whether a plug is free right now is only in Evie's own app." + outlined **Open the Evie app**, opens the network's app or its website). Pinned **Directions**, then **Report a problem** (opens the source: OSM note, OCM comment page, or the network's site) and the credit ("From Open Charge Map" / "From OpenStreetMap" / the government list / the network).

### 5.8 Picture 07 · Charge calculator

Bar: back · "Charge calculator" · ⋮ (Save these numbers to the car · Reset). Card 1: **Car** (picker, "Family EV ›"), **Battery you can use** (stepper, kWh), **Fastest it takes on DC** (kW), **Fastest it takes on AC** (kW). Label "This charge": **Charge now** (slider, %), **Charge to** (slider, %), **Charger (kW)** chips 7 · 22 · 50 · 150 · 250 · 350 · Other (Other opens the `NumberKeypad`), **Price** (c a kWh, keypad). Result card (a darker blue-grey card, `#1A2A38`): **About 24 min** large, "46.2 kWh added · about $28.20", "Top speed here is your car's 175 kW. Slower past 80%, and in the cold or heat." Everything updates live. Opened from a charger, it starts with that charger's kW and price.

### 5.9 Picture 08 · First open

`FirstOpen`: the icon, **Plenty Refuel**, "Fuel prices and chargers near you, from official sources. Your cars and saved places stay on this phone. No ads, no tracking, no account.", **Start fresh** · **Bring in a backup** · **Join Plenty Connect** · Read the privacy policy. "Use Plenty Connect?" replaces it when another Plenty app on the phone has joined (What Refuel syncs: Your cars · Saved stations and chargers · Discounts and alerts · Fill-ups · Settings).

### 5.10 Picture 09 · First open, Step 1 of 2

"Step 1 of 2" · **What do you drive?** · "Refuel stars your fuel and works out fill-up costs and charge times. You can add more cars later." · `BigChoices` (one chosen): Petrol · Diesel · LPG · Electric · Plug-in hybrid · **Next** · **Skip for now**.
**Step 2 of 2** (no picture; same layout): **Your car** · for fuel: the fuel (choice cards U91, U95, U98, E10, Diesel, Premium diesel, LPG, E85) and tank size (`NumberKeypad`, litres); for electric: plugs (tick list Type 2, CCS2, CHAdeMO) and battery you can use (kWh); a plug-in hybrid gets both. **Done** · **Skip for now**. Done saves the car as the main car and stars its fuel and "Charging (your car's plugs)". Location permission is asked when Map or Nearby first needs it, not here.

### 5.11 Picture 10 · Saved

Bar: Saved · sort · ⋮ · cog; "Search saved"; the fuel bar. Labels **Stations** (cards: name, distance and hours, "Down 3.0 since yesterday" / "Same as yesterday" / "Up 2.0 since yesterday", price), **Chargers** (cards with your car's time), **Places** (Home, Work and any place saved from search: "Cheapest U91 within 5 km: 192.9"). Long-press selects (✕ · count · Delete to bin, Move earlier, Move later). Empty: "Star a station, charger or place to keep it here." with **Find a station** (goes to Nearby).

### 5.12 Picture 11 · Trends

Bar: Trends · ⋮ · cog; "Search a place"; the fuel bar. Pills: area ("Within 5 km of Home ⏷": Home, Work, a saved place, a typed suburb) and period (7 days, 30 days, 3 months, 12 months). `NumbersRow`: Average today · Cheapest today · 30-day low. Chart card: the area's daily **average** (accent line with a min–max band) and the **cheapest station** each day (dashed blue-grey line), legend, spoken summary. **Average by brand today** list. Footer: "What prices did, from Queensland's fuel price reporting. Not a forecast." Without Plenty Connect, history starts from the day the phone began collecting (it says "History on this phone since 15 December 2026").

### 5.13 Picture 12 · Fill-ups

Bar: Fill-ups · filter · sort · ⋮ · cog; "Search fill-ups"; chips: each car, **All cars**. `NumbersRow`: This month (money) · L/100 km (or kWh/100 km for an EV, both for a hybrid on two cards) · Per km. Month labels; cards: place · "Wednesday 9 December · 41.2 L at 192.9" · "590 km since the last fill · 6.1 L/100 km" · total and fuel. Home charges show "Charged at home" with kWh at the home price. **+** (accent) → Add a fill-up. Empty: "Your fill-ups and charges show here." · **Add a fill-up**.

### 5.14 Picture 13 · Add a fill-up (form)

Bar: back · "Add a fill-up". **Car** · `Segmented` **Fuel | Charge** · Where (nearby stations first, or type), When (date and time pickers), Litres (or kWh), Price (c a litre / c a kWh), Total (worked out; editable: "Worked out for you; change it if the pump said otherwise"), Odometer, **Filled the tank** (switch; needed for L/100 km), Discount used (picker of your discounts). Pinned **Save**. Opening from a station prefills Where and its current price.

### 5.15 Picture 14 · Add an alert (form)

Bar: back · "Add an alert". "Tell me when" · `Segmented` **Fuel | Charging** · Fuel (or plug) · **Price is under** (keypad, c a litre / c a kWh). "Where" choice cards: **Near Home** · **Near Work** · **A saved station** · **Anywhere I am** · Within (km) · Name (filled in by itself). Note: "Anywhere I am checks only while Refuel is open, and never sends your location." Pinned **Save**. A second kind, **a drop at a saved station** ("United Condon drops 5c"), is made from the station's ⋮ › Alert me when it drops.

### 5.16 Picture 15 · Widgets

**Cheapest nearby** (4×2): icon, "Cheapest U91 nearby", age, big price, station and distance, two next-cheapest. **Saved stations** (4×2, list widget): up to 5 saved stations/chargers with price and change. Both follow Make it yours › Widget style. "Nearby" for a widget means **near Home** (or the last place Refuel was opened, if no Home); no background location.

### 5.17 Station and charger forms not drawn

- **Add a discount** (from Settings › Discounts): Name · How much (c a litre) · At (Every station / chosen brands, tick list) · Use (Every time / Once, until used) · Pinned **Save**.
- **A state key** is picture S10 (South Australia). Every keyed state has the same page: steps, the official sign-up link, a `TextBox` for the key, the data credit, pinned **Save**.

### 5.18 Settings

Pictures S00 to S16; listed row by row in §7.

---

## 6. New in this release

First release: everything is new. Approved features: §2. Nothing beyond them.

---

## 7. Settings

### 7.1 The main page (Standard §8.1), picture S00

Header card: the icon on an app-colour tile, **Refuel**, "Your cars, fuels, prices and how Refuel syncs".

1. Plenty Connect › · Other ways to sync ›
2. Your data › · Backups › · Recycle bin ›
3. Refuel's own, under three labels:
   - **Your cars:** Your cars › · Fill-ups › · Discounts ›
   - **Prices:** Fuels and chargers › · Price alerts › · Map and list › · Trends and history ›
   - **Where prices come from:** Fuel prices by state › · Charger maps ›
4. Notifications ›
5. Permissions ›
6. Look and feel: Make it yours › · Accessibility › · Language and region › · Format ›
7. Privacy and security ›
8. (no Advanced)
9. Help and About: Help · Send feedback · About · Plenty Software

### 7.2 Your cars (S01) and Add a car (S02)

List of cars (row: name, "Plug-in hybrid · U91 · 55 L · Type 2 up to 6.6 kW", value "Main car" on the main one); tap opens the car form; long-press selects; delete goes to the bin with Undo. Pinned **Add a car**.

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Main car | any car · the first car added | `cars.main` | no |
| Switch cars on Nearby | on/off · on | `cars.switch_on_nearby` | no |

Car form fields (record fields, §9): Name · Runs on (Petrol, Diesel, LPG, Electric, Plug-in hybrid) · Fuel · Tank size (L) · Usual fill-up (L, default 90% of the tank; shown under Tank size as "Fill-ups usually: 50 L") · Uses about (L/100 km; kWh/100 km for electric; Fill-ups replaces it with the real figure once it has two full fills) · Battery you can use (kWh) · Plugs (Type 2, CCS2, CHAdeMO) · Fastest on AC (kW) · Fastest on DC (kW or None). Pinned **Save**.

### 7.3 Fill-ups (S03)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Odometer on each fill-up | on/off · on | `fillups.odometer` | no |
| Home electricity price | c a kWh · 30c | `fillups.home_kwh_price` | no |
| Remind me to log a fill-up | on/off · off | `fillups.remind` | no |

Footer: "Export fill-ups as CSV under Your data."

### 7.4 Discounts (S04)

List of discounts ("Supermarket docket · 4c · At the brands on the docket · until used"); pinned **Add a discount**.

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Show prices with discounts taken off | on/off · on | `discounts.apply` | no |

### 7.5 Fuels and chargers (S05)

Two cards of star rows (Fuel: U91…LPG; Charging: Charging (your car's plugs), CCS2 fast, Type 2, CHAdeMO). Footer: "Hold a starred one in the bar and drag it to change the order."

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| (each star) | on/off · the main car's fuel and charging | `fuels.starred` (ordered list) | no |
| Star my main car's fuels by itself | on/off · on | `fuels.follow_main_car` | no |

### 7.6 Price alerts (S06)

List of alerts; pinned **Add an alert**.

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Check every | 15 min, 30 min, 1 h, 3 h · 30 min | `alerts.interval` | no |
| Quiet hours | off, or a from–to time · 10 pm – 6 am | `alerts.quiet` | no |

### 7.7 Map and list (S07)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Opens on | Map, Nearby · Map | `list.opens_on` | no |
| Search within | 2, 5, 10, 20 km · 5 km | `list.radius_km` | no |
| Nearby sorts by | Price, Distance, Fill-up cost, Last updated · Price | `list.sort` | no |
| Map style | Follows the theme, Light, Dark · Follows the theme | `map.style` | no |
| Show closed stations | on/off · off | `list.show_closed` | no |
| Show stations out of your fuel | on/off · on | `list.show_out_of_stock` | no |
| Hide brands | tick list · none | `list.hidden_brands` | no |
| Directions open in | Plenty Maps, Another maps app, Ask each time · Plenty Maps if installed, else Ask each time | `directions.app` | yes |
| "Worth the drive?" line | on/off · on | `list.worth_the_drive` | no |

### 7.8 Trends and history (S08)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| Keep price history on this phone | 1 month, 3 months, 12 months, Until I delete · 3 months | `history.phone_months` | yes |
| Kept on Plenty Connect | shown only; the admin's setting · 12 months | — | — |
| Trends area | Home, Work, a saved place · Home (within the Search within radius) | `trends.area` | no |
| Show WA's tomorrow prices | on/off · on | `trends.wa_tomorrow` | no |

### 7.9 Fuel prices by state (S09) and a state key (S10)

One row per source, value = status ("Live", "Add a key", "Not offered"), with lines: Queensland ("Your server's key" / "Key on this phone"), New South Wales, ACT and Tasmania, Western Australia ("Tomorrow's prices too · no key needed"), South Australia, Victoria ("Yesterday's prices: Victoria releases them a day late"), Northern Territory ("The NT doesn't share prices with apps yet"). Footer: "Keys you add stay in this phone's secure storage and are never synced. Your location stays on this phone: Refuel downloads each state's list and picks the nearby stations itself."

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| (each state's key) | text, in the Keystore | `sources.<state>.key` (Keystore alias) | **yes, never synced, never in backups** |
| (each state on/off) | follows Going online | `online.<state>` | no |
| Refresh every | 15 min, 30 min, 1 h · 30 min on the phone alone (the NSW call budget, §8.10) | `sources.refresh` | yes |
| Only refresh on Wi-Fi | on/off · off | `sources.wifi_only` | yes |

### 7.10 Charger maps (S11)

| Row | Values · default | Key | Phone-only |
|---|---|---|---|
| OpenStreetMap | on/off · on ("No key needed") | `chargers.osm` | no |
| Open Charge Map | on/off · on ("Key on this phone · its credit shows on each charger") | `chargers.ocm` (key: Keystore, phone-only) | key phone-only |
| Government charger lists | on/off · on ("Queensland, New South Wales and Victoria") | `chargers.gov` | no |
| Charging networks | page: networks that share their lists with Plenty Software, each with a switch · "None yet" | `chargers.networks` | no |
| Refresh charger lists | Every day, Every week, Every month · Every week | `chargers.refresh` | yes |

Footer: "Whether a plug is free right now is only in each network's own app. Refuel opens it for you."

### 7.11 Notifications (S12)

Each kind has a switch (Standard §8.8); channel ids in brackets.

| Kind | Default | Key (channel) |
|---|---|---|
| Price alerts | on | `notify.alerts` (`refuel.alerts`) |
| Big changes at saved stations (10c or more) | on | `notify.big_changes` (`refuel.big_changes`) |
| WA's tomorrow prices (about 2:30 pm, saved WA stations) | off | `notify.wa_tomorrow` (`refuel.wa_tomorrow`) |
| A price source stopped working | on | `notify.source_problem` (`refuel.source_problem`) |
| Fill-up reminders | off | `notify.fillup_reminder` (`refuel.fillup_reminder`) |

Then **Android's notification settings**.

### 7.12 Permissions (S13)

Location (Allowed / Not allowed; "So Map and Nearby show what's close. Only while Refuel is open, never sent") · Notifications ("For price alerts") · note "Refuel never asks for your location in the background, your contacts, camera or files." · App permissions.

### 7.13 Make it yours (S14)

Widgets: Add the Cheapest nearby widget · Add the Saved stations widget · Widget style (Match the app, Light, Dark · Match the app) · "Hold the Refuel icon for Nearby, Charging and Charge calculator." Then Theme (True black) · App colour (#164E7A) · Accent (#FF8A3D) · Same colours in every Plenty app (off) · Style · Corners · Spacing · Names under the tabs (on). Plenty Core's page.

### 7.14 Privacy and security (S15)

App lock (off) · Hide from screenshots (on). **Going online**, each with its own switch: Your Plenty Connect server · Queensland fuel prices (fuelpricesqld.com.au) · NSW, ACT and Tasmania fuel prices (api.nsw.gov.au) · WA FuelWatch (fuelwatch.wa.gov.au) · South Australian fuel prices · Victoria (Service Victoria) · Open Charge Map · OpenStreetMap charger search · Map tiles ("OpenFreeMap, when your server has no maps"). A state without a key shows its switch off and greyed until a key is added. Then What leaves this phone · Our promise.

### 7.15 Plenty Connect (S16)

Plenty Core's page with: status card · **Sync now** · Sync in the background (every 15 min) · Encrypted link. Label **Prices from your server**: "Prices from <server> › QLD, NSW, WA" ("Your server fetches these for everyone, so you need no keys for them") · **Use the server's prices first** (on; `connect.server_prices_first`). Label **What this app sends**: Your cars · Starred fuels and chargers · Saved stations and chargers · Discounts · Price alerts · Fill-ups · Settings (all on). **Stays on this phone** card: "Stays on this phone, never sent: the state keys you added here, downloaded map areas and this phone's own settings." Disconnect this app · Leave the server (red).

### 7.16 Plenty Core's pages, unchanged

Other ways to sync · Your data (Choose what to export / import with ticks: Cars, Saved, Discounts, Alerts, Fill-ups, Settings, Plenty Connect details · Transfer between devices · **Other apps and files:** Export fill-ups as CSV · Bring in fill-ups from a CSV · **On this phone:** What's stored · Reset all settings) · Backups · Recycle bin · Accessibility · Language and region · Format · Help · Send feedback · About (credits: every crate; Open Charge Map (CC BY-SA 4.0), OpenStreetMap contributors (ODbL), OpenFreeMap; Queensland Government, Transport for NSW, FuelWatch WA, Government of South Australia, Service Victoria data credits as their terms say; Privacy last).

---

## 8. Rules the engine must keep

### 8.1 Money and units

- Fuel prices are stored as **tenths of a cent per litre** (`i64`; 196.9c = 1969). Charging prices as tenths of a cent per kWh. Totals in whole cents (`i64`), rounded half up. Never floating point for money.
- Shown as "196.9" (c a litre) in lists, "$98.20" for money, "61c/kWh" or "61c a kWh" in words. Litres and km follow Format's units.

### 8.2 Fill-up cost

`fill_litres` = the car's Usual fill-up (default: tank × 0.9, rounded to whole litres). Cost = price × fill_litres, with the person's discount taken off when **Show prices with discounts taken off** is on and the discount applies to that brand. Shown as "Fill up about $98.20".

### 8.3 Worth the drive?

Compared with the **closest station with your fuel**: saving = (closest price − this price) × fill_litres − extra fuel cost; extra fuel cost = 2 × (this distance − closest distance) × uses (L/100 km) / 100 × this price. Distances are straight-line × 1.3 unless the map piece gives road distance. Show the line only when the saving is at least 50c either way; words: "<Station> is 4c cheaper but 1.2 km further. You'd save about $1.70 after the extra fuel." / "…You'd lose about $0.40 driving there." / "This is the cheapest near you."

### 8.4 Charge time (the calculator and every charger card)

- Energy added `E` = battery_usable × (to% − from%) / 100 (kWh).
- **DC:** power at each state of charge = min(charger kW, car DC kW × f(soc)), with f = 0.75 below 50%, 0.6 from 50% to 80%, 0.3 above 80%. Integrate across the range in 1% steps. Time = Σ step energy / power.
- **AC:** power = min(charger kW, car AC kW) × 0.9 (losses), flat to 95%, then half. Energy paid for = E / 0.9.
- Cost = energy paid for × price (DC: E; AC: E / 0.9). Free chargers: $0.00 "Free".
- Round time to "About 4 min" (under 10 min: whole minutes), nearest minute up to 1 hr, "About 1 hr 20 min" (nearest 5 min) beyond. Example check: 77 kWh, 20→80%, 350 kW charger, car 175 kW → about 24 min, 46.2 kWh, $28.18 at 61c.
- A plug the car doesn't have: the card says "not for your car" and no time is shown.
- The words always say it's an estimate: "Slower past 80%, and in the cold or heat."

### 8.5 Fill-ups maths

L/100 km from two **Filled the tank** fill-ups: litres of the later fill ÷ km between them × 100. kWh/100 km the same for charges with "charged to full" (a hybrid's electric km come from the person's entry "Electric driving: 52 km", optional). Cost per km = all money in the period ÷ km driven. "This month" = calendar month in the person's time zone.

### 8.6 Freshness and labels

- **Live** states: show "x min ago" from the source's own timestamp. Older than 3 days: greyed "Old price · 4 days". Older than 14 days: hidden (unless the person taps "Show old prices").
- **Victoria:** every price labelled **Yesterday's price** / "Yesterday's prices" (card title); never "x min ago". Cheapest/Closest tags compare like with like (a VIC price is never tagged cheapest over a live one, and vice versa near the border).
- **WA:** today's and tomorrow's prices kept separately; tomorrow's appear after FuelWatch publishes them (about 2:30 pm WA time) as "Tomorrow: 189.9".
- **Out of stock:** where a source reports it (SA reports unavailability; use any flag other states give), show "Out of U91 · reported 2 hr ago" and "None".

### 8.7 Discounts

A discount is cents a litre, at every station or chosen brands, **every time** or **once** (a once discount is marked used when a fill-up records it). Never take a price below zero. Discounted prices always show the full price crossed out beside them.

### 8.8 Report a wrong price

Opens the state's own reporting page in the browser (Claude Code: find and verify each official URL; store them in one table with the source definitions). Chargers: "Report a problem" opens the source's own page (OSM note at the location, OCM's page for that site, or the network's site).

### 8.9 Where data comes from, and privacy

| Source | What | Key | How fetched |
|---|---|---|---|
| Queensland (Fuel Price Reporting, fuelpricesqld.com.au) | Sites and prices | Token (data consumer sign-up) | Whole-state site list (daily) and prices (each refresh) |
| NSW Fuel API (api.nsw.gov.au), covers NSW, ACT and TAS | Stations and prices | API key and secret (free tier, **2,500 calls a month**) | Whole-state reference data (weekly) and "new prices since" each refresh |
| WA FuelWatch | Today's and tomorrow's prices | None | Whole-state RSS per fuel |
| South Australia (data publisher scheme) | Sites, prices, unavailability | Subscriber token | Whole-state |
| Victoria (Servo Saver Public API) | Prices, 24 hours late | Service Victoria registration | Once a day |
| Northern Territory | Not offered to apps | — | Shown as "Not offered" |
| OpenStreetMap | Charging stations (`amenity=charging_station`, `socket:*`, `operator`, `network`) | None | Through the household server's copy; on the phone alone, by fixed 0.5° grid squares (never the person's exact position), cached a week, respecting the public Overpass fair-use rules |
| Open Charge Map | Charging sites, connections, kW, operator, usage cost | API key | By fixed grid squares or whole-country download, cached a week |
| Government charger lists (QLD, NSW incl. NRMA, VIC) | Funded chargers | None | Whole list, weekly |
| Charging networks | Their own charger lists | As agreed | Only after a network says yes (§15 Q3) |

- **Never send the person's location** to any of these. Ask by state or fixed grid square.
- Claude Code: confirm every endpoint, field and term against each source's official documentation before building it; where a source's terms need an attribution, show it on the station or charger screen and in About.
- **Chargers merged across sources:** same site if within 50 m and the operator or network matches; each field taken from the most official source (network > government list > Open Charge Map > OpenStreetMap); the credit line names the sources used.

### 8.10 Refresh and call budget

- On the phone alone: refresh while open (at most every 5 minutes), and in the background on `sources.refresh` (default 30 min) through WorkManager, Wi-Fi only if set.
- **NSW's 2,500 calls a month:** the engine counts calls per key per calendar month and spaces refreshes so the month stays under 2,400; when close, it slows down and says so on the Fuel prices by state page ("NSW: slowed to save this month's calls"). With Plenty Connect, the server holds the key and phones never call NSW.
- With Plenty Connect and **Use the server's prices first** on: the phone asks the server only; it calls a state directly only for a state the server doesn't have and the phone has a key for.

### 8.11 Price history

- Phone: keeps every price it has seen for `history.phone_months` (default 3 months), only changes stored (a new row only when a price changes).
- Server: keeps changes for the admin's months (default 12, "Until deleted" allowed). Trends uses the server's history when joined.
- Trends shows what happened. No advice, no forecasts, no "best day to buy".

### 8.12 Alerts

Checked on each background refresh (phone) or after each server sync. One notification per alert per price drop (not again until the price rises above the threshold and drops again). Quiet hours hold notifications until they end. "Anywhere I am" alerts are checked only while the app is open.

### 8.13 Widgets and shortcuts

Widgets refresh with the background refresh; "nearby" = within the Search within radius of Home (or the last place Refuel was opened). Shortcuts: Nearby (fuel), Charging (Nearby with charging chosen), Charge calculator.

---

## 9. Data

### 9.1 What today's app keeps

New app: nothing to take over.

### 9.2 Records (`plenty-store`, collection `refuel`, one `kind` per record)

| Kind | Fields | Syncs |
|---|---|---|
| `car` | id, name, runs_on (petrol, diesel, lpg, electric, phev), fuel, tank_l, fill_l, uses_l100, uses_kwh100, battery_kwh, plugs[], ac_kw, dc_kw, is_main, order | yes |
| `place` | id, type (station, charger, place), source ids[], name, lat, lon (saved places only: Home, Work, saved), label, order | yes |
| `discount` | id, name, cents_per_l, brands[] (empty = every station), once, used_at | yes |
| `alert` | id, kind (area_under, station_drop, charging_under), fuel or plug, threshold, place (home, work, saved place id, anywhere), radius_km, name, last_fired | yes |
| `fillup` | id, car, type (fuel, charge), place name and id, at (date and time with zone), amount (L or kWh, in thousandths), price (tenths of a cent), total (cents), odometer_km, filled, discount id, notes, electric_km | yes |

Keep fields you don't understand; `null` clears; a missing field is left alone (Standard §9.2). Ids start with the device prefix. Records are **private** by default; a car can be shared with the household (`ShareSheet`, so a shared family car's fill-ups are logged by everyone who drives it; a car's fill-ups follow the car).

### 9.3 Never synced, never in backups

State keys, the Open Charge Map key (Keystore), the NSW call counter, the price and charger caches, downloaded map areas, phone-only settings (§7 "yes" rows).

### 9.4 Price and charger caches (on the phone, not records)

Their own tables in the app's store: stations (source, id, brand, name, address, lat, lon, opening hours), prices (station, fuel, price, at, day = today/tomorrow/yesterday), chargers (merged sites with connections), history (station, fuel, price, from). Rebuilt from the sources at any time; not exported, not backed up.

### 9.5 Settings file

Every key in §7 has a default; security keys protected; phone-only keys never travel (Standard §8.14). Settings copy to Plenty Connect as `refuel-<personId>` when the server has `settings-copy`.

### 9.6 Import and export

- Choose what to export: Cars, Saved, Discounts, Alerts, Fill-ups, Settings (a `PLENTYREFUEL1:` tagged file, locked with a password if chosen).
- **Fill-ups as CSV** out (formula guard on) and in (columns: date, car, type, place, amount, unit, price, total, odometer, filled). Imports add only what isn't there and say what they did ("Added 24 fill-ups").
- Backups: Plenty Core's Backups, files `plenty-refuel-YYYY-MM-DD-HHmm.<ext>`.

---

## 10. Inventory (the definition of done)

**Screens:** Map · Map with Other open · Nearby (fuel) · Nearby (charging) · A station · A charger · Charge calculator · Saved · Trends · Fill-ups · Add a fill-up · Change a fill-up · Add an alert · Add a discount · Add a car / Change a car · First open · Step 1 · Step 2 · Use Plenty Connect? · every empty screen · Settings and every page in §7 · a state key page per keyed state · Charging networks page.
**Features:** starred fuel bar with Other menu · price pins and cheapest highlight · fill-up cost · discounts · worth the drive? · out of stock · WA tomorrow · Victoria yesterday's prices · report a wrong price · charger plugs and fit · charge time and cost on every charger · calculator · live availability via the network's app · directions hand-off · saved stations, chargers and places · price change since yesterday · trends (area average, cheapest, by brand, periods) · fill-ups log with L/100 km, kWh/100 km, cost per km · price alerts (three kinds) · quiet hours · widgets (2) · shortcuts (3) · Home Assistant sensors (through Plenty Connect) · standalone keys per state · server prices · NSW call budget · history on phone and server.
**Permissions:** `ACCESS_COARSE_LOCATION`, `ACCESS_FINE_LOCATION` (while in use only), `POST_NOTIFICATIONS`, `INTERNET`, plus what Plenty Core's background work and widgets need. **Never** background location, contacts, camera, storage.
**Notifications:** the five channels in §7.11.
**Widgets:** Cheapest nearby · Saved stations. **Shortcuts:** Nearby · Charging · Charge calculator.
**Formats:** `PLENTYREFUEL1:` export, fill-ups CSV both ways, Plenty Core backups.

---

## 11. Crates (and the shell)

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Everything shared | Plenty Core | GPL-3.0 | pinned |
| Dates, times, zones | `jiff` | MIT/Unlicense | family choice |
| JSON | `serde`, `serde_json` | MIT/Apache-2.0 | |
| HTTP | Plenty Core network piece (`ureq` + `rustls`) | — | |
| WA RSS (XML) | `quick-xml` | MIT | pure Rust |
| CSV | `csv` | MIT/Unlicense | formula guard from Plenty Core |
| Distances | own code (haversine) | — | no crate needed |
| Grid squares, merging | own code | — | |
| Map | the shared map piece (MapLibre Native through Plenty Core, as for Plenty Find) | BSD-2 | wraps C++; on the Standard's §4.3 list "once Declan says yes"; Declan chose "the same map as Plenty Find" on 14 December 2026 |
| Charts | `plenty-ui` charts | — | |

**Shell (Plenty Core's, nothing new):** location while open, notifications and channels, WorkManager, widgets and list widgets, shortcuts, the Keystore, the share sheet, opening another app or a website.

---

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core

1. **The shared map view** (built once for Plenty Find and Plenty Refuel): tiles from Plenty Connect's maps, OpenFreeMap when there's none; **labelled pins** (a pill with text, an accent "best" pill with an icon, a ringed chosen pin), clustering when zoomed out, the credit line, a "go to my location" control, tap on a pin → a callback. If Find's handover already defines the map piece, add labelled pins to it.
2. **`ChipsWithMore`** (`plenty-ui`): a chip row showing the starred items, then an **Other** chip (dashed outline, icon, ⏷) opening a `PlentyMenu` with sections, a star toggle per row (48dp), a footer line, and "look once" selection. Moves chips that don't fit at the current text size into the menu. Other apps can use it (Weather places, Music filters).
3. **`NumbersRow` value wrapping:** a value may carry its unit as a second, smaller line ("6.2" / "L/100 km") so cards never wrap mid-unit.
4. **Line chart with a min–max band and a second dashed line**, with its spoken summary, if `plenty-ui`'s charts lack it.
5. **Call budget helper** in the network piece: count calls per key per month, persisted, with a "slow down" signal. Useful for any rate-limited free API.

### 12.2 Plenty Connect (one update, released before Refuel needs it; Refuel works without it)

1. **Collection** `refuel` (kinds `car`, `place`, `discount`, `alert`, `fillup`). Not private-only (cars can be shared with the household).
2. **Feature `refuel-prices`:**
   - Web page section **Refuel** (admins): a row per state with its key field, the official sign-up link, status (Live, Error with plain words, Not set), refresh interval (default 15 min), history kept (default 12 months; 0 = until deleted), and the NSW call counter.
   - The server fetches each keyed state (and WA, Victoria once a day) on its schedule, stores stations, current prices and **changes only** as history, and keeps the NSW budget (2,400 a month).
   - Endpoints (behind `hello.features` `refuel-prices`): `GET /refuel/v1/sources` (states and status) · `GET /refuel/v1/stations?state=` (sites, ETag) · `GET /refuel/v1/prices?state=&since=` (changes since a time) · `GET /refuel/v1/history?station=&fuel=&days=` · `GET /refuel/v1/area?lat=&lon=&km=&fuel=&days=` (daily average, min, max, cheapest; the household's own server, so a position is fine here).
   - Keys stay on the server, never sent to phones.
3. **Feature `refuel-chargers`:** the server keeps an Australia-wide merged charger list (OpenStreetMap extract, Open Charge Map with the admin's key, government lists, networks as agreed), refreshed weekly; `GET /refuel/v1/chargers?state=` with ETag.
4. **Home Assistant:** when an admin ticks it, sensors `plenty_refuel_<place>_<fuel>_cheapest` (price and station) for Home and Work of each person who allows it.
5. **Maps:** Plenty Find's map tiles feature, reused as is.
6. **Storage:** price and charger data belong to the server, not to any person's 20 GB.
7. **Tests:** black-box tests for every endpoint and the web page section; old apps unaffected.

### 12.3 Listing and the Standard

- **Standard §1 brand table:** add "**Plenty Refuel** · Fuel prices and EV chargers in Australia · All of it, its own brand and F-Droid repo · refuel.plentysoftware.org/repo".
- **Website:** a Plenty Refuel page on plentysoftware.org and in its top bar and Download page; README per Standard §17.1 (help, privacy: every source listed).
- **Privacy policy:** add Refuel's sources and the "location never leaves the phone" line.
- Own F-Droid repo: set up like Price Tracker's.

---

## 13. Order of work

1. Copy this handover into `docs/handovers/` and the pictures into `docs/designs/`; commit.
2. Outline for Declan (Standard §5.3 of the starter): screens, Plenty Core pieces (§12.1), Plenty Connect update (§12.2), crates, the state sources with their verified endpoints, how long, how much effort. Wait for "go".
3. Plenty Core: the map piece's labelled pins (with or after Find), `ChipsWithMore`, the chart and `NumbersRow` additions, the call budget helper. Release a new Plenty Core.
4. Plenty Connect: `refuel` collection, `refuel-prices`, `refuel-chargers`, the web page section, Home Assistant sensors. Release.
5. The app from Plenty Core's template: records and store, the sources (WA first: no key; then QLD, NSW, SA, VIC), chargers and merging, the screens in §5 order, Settings, alerts, widgets, shortcuts.
6. Checks (§14), then release 0.1.0 (beta) to its own F-Droid repo, README, website page, inbox card, STATUS, `Inbox-log.md`.

---

## 14. Checks

- **Unit:** every sum in §8 (fill-up cost, worth the drive, charge time with the example in §8.4, AC losses, rounding, L/100 km, cost per km), money in cents, tenths-of-a-cent prices, discount rules, freshness labels, VIC and WA rules, merge rules, the NSW budget, alert firing and re-arming, quiet hours, CSV both ways with the formula guard, export file both ways, every source parser against saved sample responses (no live calls in CI).
- **Screens:** the six runs (phone, small phone, tablet, sideways, largest text, dim dark), every screen in §10; the starred chips moving into Other at the largest text.
- **Accessibility:** labels and roles, 48dp (the stars in the menu, the map controls), charts speaking, TalkBack on the Pixel 9a.
- **Update test:** 0.1.0 has no predecessor; set it up for the next release.
- **Household:** two phones on one server: cars, saved, fill-ups agree; a shared car's fill-ups from both phones; a phone with its own NSW key and server prices on.
- **Phone:** `.debug` build on the Pixel 9a, Townsville prices against the pump (Declan), settings put back, Stay awake left on.
- **Privacy:** a test that no request to any outside source carries a position finer than the fixed grid square.

---

## 15. Still open

1. **Home-screen name:** "Plenty Refuel" in full (own brand, like Little Joey and Restock) or just "Refuel". **Recommend Plenty Refuel**; it fits on a Pixel home screen at normal text size.
2. **State sign-ups (Declan):** try Queensland (fuelpricesqld.com.au) and South Australia (data publisher sign-up) as a person, and email NT Consumer Affairs about an API. Until then the app treats them as "Add a key". **Recommend** doing Queensland first, since it's the state to test at the pump.
3. **Charging networks (Declan):** ask Chargefox (owned by the motoring clubs, so it covers RACV, RACQ and NRMA chargers on its network), Evie, Tesla, AmpCharge, bp pulse and Jolt whether Plenty Software may use their charger lists. **Recommend** one short email each from support@plentysoftware.org; the app shows networks only once they agree.
4. **Map:** confirm the yes for MapLibre Native as the shared map piece (Standard §4.3 lists it "once Declan says yes"; choosing "the same map as Plenty Find" implies it). **Recommend yes.**
5. **Usual fill-up default:** 90% of the tank. **Recommend keeping**; people change it per car.
6. **F-Droid address:** `refuel.plentysoftware.org/repo`. **Recommend**, matching Price Tracker.
7. **Repo:** Declan creates `plentysoftware/plenty-refuel` (public, GPL-3.0, no starter files).

---

## 16. Pictures and where the files go

All in `/srv/plenty-inbox/2-New-Apps/Refuel/`:

| File | Folder | Shows |
|---|---|---|
| `20261215 Plenty Refuel design handover 1.0.0.md` | `Handovers/` | this document |
| `README.md` | the app folder | the app's card |
| `20261215 Plenty Refuel 01 Map.png` | `Designs/` | 5.2 |
| `20261215 Plenty Refuel 02 Map with Other open.png` | `Designs/` | 5.3 |
| `20261215 Plenty Refuel 03 Nearby fuel.png` | `Designs/` | 5.4 |
| `20261215 Plenty Refuel 04 Station.png` | `Designs/` | 5.5 |
| `20261215 Plenty Refuel 05 Nearby charging.png` | `Designs/` | 5.6 |
| `20261215 Plenty Refuel 06 Charger.png` | `Designs/` | 5.7 |
| `20261215 Plenty Refuel 07 Charge calculator.png` | `Designs/` | 5.8 |
| `20261215 Plenty Refuel 08 First open.png` | `Designs/` | 5.9 |
| `20261215 Plenty Refuel 09 First open step 1.png` | `Designs/` | 5.10 |
| `20261215 Plenty Refuel 10 Saved.png` | `Designs/` | 5.11 |
| `20261215 Plenty Refuel 11 Trends.png` | `Designs/` | 5.12 |
| `20261215 Plenty Refuel 12 Fill-ups.png` | `Designs/` | 5.13 |
| `20261215 Plenty Refuel 13 Add a fill-up.png` | `Designs/` | 5.14 |
| `20261215 Plenty Refuel 14 Add an alert.png` | `Designs/` | 5.15 |
| `20261215 Plenty Refuel 15 Widgets.png` | `Designs/` | 5.16 |
| `20261215 Plenty Refuel S00 Settings.png` … `S16 Plenty Connect.png` (17 files) | `Designs/` | §7 |
| `20261215 Plenty Refuel Icon logo and colours.png` | `Designs/` | the icon options, logo and colours |
| `Plenty Refuel.svg`, `Plenty Refuel.png` (512 × 512) | `Designs/` | launcher icon and logo |
| `Plenty Refuel themed.svg` | `Designs/` | one-colour themed icon |
| `Icons/refuel-*.svg` (12, 24 × 24) | `Designs/Icons/` | pump, bolt, plug, CCS2, Type 2, CHAdeMO, car, calculator, discount, fill-up, gauge, jerry can (add to Plenty Core's set when a second app needs one) |
