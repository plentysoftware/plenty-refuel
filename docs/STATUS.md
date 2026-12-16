# Plenty Refuel: status

## Where it's at (16 Dec 2026, part A's second session: the app half)
- Branch `rust` at `67883c7`, **Build green** (run 49812994251, debug APKs `plenty-refuel-debug`). Outline 1.0.0. **Engine done** (`crates/refuel`, 74 tests).
- **Logic done** (`crates/logic`, tests green on GitHub): `phone.rs` (the `Phone` trait: secrets by plain name `sources_<state>_key`, fetch, Wi-Fi), `keep.rs` (store, `refuel-settings.json`, `refuel-app.json`, caches in `cache/`: stations, prices, chargers, history, NSW budget, `sources.json`), `act.rs` (cars, first car, stars and look-once, save/undo/bin/put back, saved stations and places, Home/Work with **Show in Home Assistant** (`ha: true`), fill-ups using once discounts), `refresh.rs` (the plan's sources asked and parsed, history, NSW budget and token, alerts once a drop with quiet hours, big changes, source problems said once, charger lists per square), `views.rs` (fuel bar, Nearby fuel and charging, pins, station, charger, calculator, Saved, Trends, Fill-ups, both widgets, bin lines), `pages.rs` (every §7 page of Refuel's own, Notifications, Home and Work), `plan::SERVER_PATH` = `/api/v1/refuel`.
- **App** (`crates/app`, its own workspace, lib `plenty_refuel`): `ui/refuel.slint` (`RefuelWindow`: tabs Map·Nearby·Saved·Trends·Fill-ups with `ChipsWithMore`/`ChipsMenu`, `PinMap` with the floating card, `NumbersUnitsRow`, `BandChart`; station, charger, calculator and state pages; forms; first open and Step 1/2; Settings; bin; dialogs; colour; App lock), `lib.rs` (Little Joey's Settings pattern), `screens.rs`, `android.rs` (hooks: background refresh and charger lists, widgets `CheapestWidget`/`SavedWidget`, shortcuts nearby/charging/calculator, `plenty_shell::map`, location only while open, Keystore secrets).
- **Build** has Little Joey's app steps (Slint download, cargo-deny for crates/app, app tests, Android clippy, cargo ndk, `assembleDebug`, artifact `plenty-refuel-debug`).
- **Core** `refuel-core` unchanged this session (6d9940c, contains 0.28.0); nothing needed fixing.
- **Plenty Connect**: done by its own helper (PR #4); its endpoints are `/api/v1/refuel/…`.

## Next (exactly where to start)
1. Part B on the Pixel (see the card): install the Build's arm64 debug APK and check every screen.
2. Not built yet in the app (Core pages show, their actions log "not here yet"): Your data's export/import (fill-ups CSV and `PLENTYREFUEL1:` are in the engine), Backups, joining Plenty Connect and its sync round, Other ways to sync. Copy Little Joey's `more.rs` (`data_action`, `connect_page`, `backups_page`, pairing) and `logic/src/{data,sync,devices}.rs`.
3. Smaller: the car pill opens a picker (now it cycles cars), drag to reorder stars, Saved's Move earlier/later (logic has `move_place`), WA's tomorrow and fill-up reminder notifications, search a place on Map, the server client for `refuel-prices` (`plan::Step::Server`, `/api/v1/refuel`).

## Decisions made for Declan
- 16 Dec (part A, app): secrets are kept under plain names (`sources_qld_key`, `sources_nsw_secret`, `sources_ocm_key`), as the shell's Keystore asks.
- 16 Dec: Home and Work are set from where the phone is (Settings › Map and list › Home and Work); each has Show in Home Assistant, off by default (asked for by the Plenty Connect helper).
- 16 Dec: the fill-up form's When is typed (`2026-12-09 07:40`) until Core's date and time pickers are wired in part B.
- 16 Dec: Directions opens a `geo:` link (Plenty Maps if installed, else Android's chooser); the Directions open in setting is kept but not read yet.
- 16 Dec night (Declan's word): QLD and SA stay as built. Keys go on the household's Plenty Connect server (recommended), or on the phone when there's no server; `SERVER_ONLY` stays empty.
- 16 Dec: an alert's own kind is kept as `alert` (`area_under`, `station_drop`, `charging_under`), since every record's `kind` is its record kind (`alert`); the handover named both `kind`.
- 16 Dec: Open Charge Map is CC BY 4.0 (checked), not BY-SA as the handover said; About says so.
- 16 Dec: OpenStreetMap on a phone alone is asked per 0.5° square at most once a month (Overpass discourages app use); with Plenty Connect the server fetches it.
- 16 Dec: the NSW budget counts the token call too (one every 12 hours) and never refreshes quicker than every 5 minutes.
- 16 Dec: Cheapest and Closest are tagged within each group (live prices; Victoria's yesterday's) so neither is tagged over the other.
- 16 Dec: shown distances are straight line; "worth the drive?" uses straight line × 1.3 (§8.3). Charge cost follows §8's rules: the worked example is $28.18 (pictures say $28.20).
- 16 Dec: the call budget helper is in Plenty Core (`plenty-sync::budget`); only NSW's month (Sydney time), limits and words are Refuel's.
- 16 Dec: the export file is `PLENTYREFUEL1:` followed by JSON of the chosen parts; locking it is Core's.

## Held (each with the suggestion being built)
- Plenty Connect map tiles: Find's tiles feature isn't built yet; the map takes any style address, OpenFreeMap until then.
- Charging networks' own feeds: none public; the page says "None yet".

## Open questions (truly new; also in the outline §11)
1. ~~QLD and SA server-to-server~~: answered 16 Dec night, keep as built.
2. Overpass discourages direct app use; built: server fetch, or per square once a month.
3. QLD and SA may ask for usage numbers; Refuel keeps none.
