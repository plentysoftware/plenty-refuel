# Plenty Refuel: status

## Where it's at (16 Dec 2026, end of part A's first session)
- Branch `rust`, Build green. Outline 1.0.0. **Engine done** (`crates/refuel`, 74 tests). **Logic started** (`crates/logic`, 6 tests): Settings › Fuel data and each state's page (outline, how-to, key boxes, credit), Charger maps, Map and list, the refresh plan.
- **Core** `refuel-core` (on 0.28.0): `plenty-sync::budget` (Check green); the shared map (shell `map` + `android-map` with MapLibre 11.8.0, `PinMap`, `plenty_ui::pins`), `ChipsWithMore` + `ChipsMenu` (`plenty_ui::chips`), `NumbersUnitsRow`, `BandChart` (`plenty_ui::band`), icons `bolt`, `my-location`.
- **Plenty Connect** `refuel-connect` (Rust server), draft PR #4 (not for merging): the `refuel` collection with a black-box test.
- **Website** `plentysoftware.org` branch `refuel-howto`: `public/refuel/fuel-data/` how-to page (noindex, not linked, not deployed), made from the app's words.
- **Done since:** one switch for server-only state keys (`refuel::sources::SERVER_ONLY`; add "qld", "sa" if Declan says so); `android/` (manifest, two widgets, proguard, map library), Gradle wrapper, `gradle.properties` (0.1.0, code 10), `release.yml` prepared (tags only; F-Droid repo at release).
- **Next (exactly where to start):**
  1. `crates/logic`: `phone.rs` and `keep.rs` from Little Joey's (`refuel-settings.json`, `refuel-app.json`; caches as JSON in `cache/`), `act.rs` (save, bin with Undo, put back), `refresh.rs` (run `plan::steps`, parse with `refuel::sources`, history, NSW budget file, alerts), `views.rs` (each tab's rows from the engine).
  2. `crates/app` from Little Joey's: `build.rs`, `Cargo.toml` (lib `plenty_refuel`), `ui/refuel.slint` (`RefuelWindow`: screens tabs/settings/first open/steps/state key/forms; tabs Map·Nearby·Saved·Trends·Fill-ups with `ChipsWithMore`, `PinMap`, `BandChart`, `NumbersUnitsRow`), `lib.rs` (Ui, Nav/Shared settings exactly as Little Joey's `show_settings`/`settings_tapped`/`set_value`/`settings_action`/`wire`), `android.rs` (`android_main`, hooks: background refresh, widgets `CheapestWidget`/`SavedWidget`, shortcuts Nearby/Charging/Calculator, `plenty_shell::map`).
  3. Build: add Little Joey's app steps (Slint download, cargo-deny for crates/app, app tests, cargo ndk, `./gradlew -p android assembleDebug`).
  4. Plenty Connect (`refuel-connect`, Rust `server/`, PR #4): `refuel-prices`, `refuel-chargers`, Home Assistant sensors, the web page section and the Connect app's admin how-tos.

## Decisions made for Declan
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
