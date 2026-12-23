# Plenty Refuel: status

## Engine 0.22.2 (24 Dec 2026): Plenty Core by its `v0.34.2` tag, branch `engine-0342`
The engine's `plenty-sync` moves from Plenty Core f60bac8 to the `v0.34.2` tag (862de45), the same Plenty Core Plenty
Connect's server is built on, so the server has one copy of it again (f60bac8..862de45 changes no Rust crate). Nothing
else changes; the app stays 0.22.0. The engine crate's own version is 0.22.2, for the tag `engine-v0.22.2` (a tag only, as
0.22.1: no GitHub release, no APKs, no F-Droid change).

## Engine 0.22.1 (23 Dec 2026): an engine-only release for Plenty Connect's server, branch `engine-0342`
Plenty Connect's server builds Refuel's engine (`crates/refuel`) by git tag. Engine 0.22.1 is that engine with nothing
the app does or shows changed; the app stays 0.22.0 on its own Plenty Core 0.33.0 submodule until its next round
(Refuel is outside the current focus: Plenty Core, Plenty Connect and Plenty Talk first).
- **Plenty Core 0.34.2:** the engine takes Plenty Core's call budget (`plenty_sync::budget`, the same code since
  0.31.2) from the Plenty Core release itself by git, not from the app's submodule, so the server shares the one Plenty
  Core it is built on (p256 0.14, crypto-bigint 0.7: past RUSTSEC-2026-0387).
- **quick-xml 0.41** (past RUSTSEC-2026-0194 and -0195) for WA's FuelWatch feed. From 0.38 a reference such as `&amp;`
  is its own event, so the reader no longer trims each piece of text (that would lose the spaces around it); each field
  is trimmed once it's whole. Test `references_keep_their_spaces` (`&amp;`, `&#38;`, `&#x26;`, `&lt;`, an unknown one
  left as written).
- **Pinned by commit:** Plenty Core `core-0342` f60bac8, the commit Core's `v0.34.2` tag goes on (a tag on the same
  commit needs no new run; if 0.34.2 needs another fix, the pin moves).
- **Version:** the engine crate's own `0.22.1` (the workspace, and so the app, stays 0.22.0).
- **Release:** the tag `engine-v0.22.1` only: no GitHub release, no APKs and no F-Droid change (a `v*` tag would start
  the app's release). Decided for Declan: an engine-only tag rather than an app release, so Refuel's users see nothing.

## 0.22.0 ready (18 Dec 2026, the alignment round): on Plenty Core 0.32.0, not released
- **Paused (18 Dec, heat):** b4475ee: Build 50245239346 green; Screens 50245239509 was running (dark, large text, tablet green so far). Next: watch it to the end, fix what it finds.
Refuel is Australia-only with its own F-Droid repo and its own release workflow: **not released by this round's
helper**; the main session decides when.
- **Version** 0.22.0, VERSION_CODE 11 (APKs 111, 112, 113). Submodule at Core `origin/main` 43bf3ad (0.32.0's content).
  Release note `.github/release-note.md` written for Declan's users.
- **Core 0.32.0 moves:** `Tapped::Move` answered in `more::moved` (Save to a folder now saves through `save_file`, it
  shared before; Send to a device nearby with `lan::send` and its QR code, it opened Other ways to sync before; Scan
  another device's code with `lan::receive`; What's stored as a dialog with cars, fill-ups and places); the round uses
  `Engine::ready_to_push` (the main car and Nearby's car follow their records' ids after) and `sync_restoring` with
  `StoreRestore`; `rekey.rs` gone; Slint from `tools/slint.sh` (Build, Release, Screens); licence GPL-3.0-only
  (already); Screens job 150 min. The word `plenty_move_failed` (never defined, so the key showed) is now
  `rf_move_failed`.
- **Phone findings fixed** (click-through 1.2.0 §4): Map search finds Australia's cities and larger towns before any
  prices have come in (`refuel::find::TOWNS`, kept on the phone) and says when nothing matches; Home or Work from a
  search works the same way; Nearby and Trends offer **Save Home** beside Allow location; Trends says "Within 5 km"
  until there's a Home; a fill-up (and a car, alert or discount) can be **deleted from its own form** (to the bin, with
  Undo); first open asks what you drive once (step 2 keeps step 1's Runs on) and its line says where prices come from
  (WA none, other states a free key in Settings › Fuel data); form choices are one row each that opens the choices;
  fill-up rows say "190.0c/L" and a screen reader hears no stray commas; the car chip with one car opens the car.
- **Alignment findings** (part 3 §8): the held "Plenty Connect map tiles" is built: the household server's country
  map is used when it has one (Plenty Connect 0.34.0's maps), OpenFreeMap only when it hasn't and Map tiles is on.
- **Left, and why:**
  - Join Plenty Connect's QR scan and "use the Plenty Connect on this phone": Core 0.33.0's Join flow, per the brief.
  - A Household check (part 3 §0.2): written with Core 0.33.0's join flow (its walk joins through it).
  - Pop-ups as radio dialogs with Cancel / Use (finding 10) and forms moving with the keyboard (finding 8): Plenty
    Core's `Choice` dialog and the window's keyboard handling, the same in every app: Core items.
  - The "Other" chip's lightning icon (finding 6): Core's `ChipsWithMore` draws it; a Core item.
  - A street address search: needs a geocoder; none in Plenty Core or Plenty Connect yet (Plenty Connect item).
  - A password on the export file: waits for Plenty Core's lock on Your data for every app (Core item).

### Feature parity (0.22.0)
Refuel is new (no Kotlin app): parity is the outline (inbox `4-Apps/Refuel/`), the README and its F-Droid description,
and what was decided since.
- [x] Map and Nearby: cheapest and closest for the car's fuel, live prices where the state gives them, the pin's card
- [x] Your fuels: starred chips, dragged into order, look once
- [x] Charging: OpenStreetMap, Open Charge Map and the government lists; the charge calculator
- [x] Saved stations and places, hold to choose, Move earlier/later, price alerts (area, station, charging)
- [x] Trends (7/30 days, 3/12 months, by brand) and fill-ups (cars, discounts, L/100 km, per km); **delete a fill-up (0.22.0)**
- [x] Fuel data: every state, what it gives, how to get a key; keys on the phone or on Plenty Connect
- [x] Home and Work three ways (here, the map's middle, a search; **search finds cities, 0.22.0**), Show in Home Assistant
- [x] Widgets (Cheapest nearby, Saved), three shortcuts, WA's tomorrow prices and fill-up reminders as notifications
- [x] Your data: backups (with the bin), CSV in and out, Choose what to export/import; **Transfer between devices and What's stored (0.22.0)**
- [x] Sync: Plenty Connect (keys and fetching on the server) and Sync with another device
- [x] **The household server's map (0.22.0)**, OpenFreeMap otherwise
- [ ] Charging networks' own feeds: none are public (decided 16 Dec; the page says "None yet").
- [ ] A street address search: see Left (needs a geocoder on Plenty Connect).
- [ ] A password on the export file: see Left (Core item).

## Released: 0.1.0 (beta), 17 December 2026
- GitHub pre-release `v0.1.0` at 6e48952 (https://github.com/plentysoftware/plenty-refuel/releases/tag/v0.1.0): three APKs, VERSION_CODE 10 (101 armv7, 102 x86_64, 103 arm64), each checked with the family fingerprint `1a5e1a45…d83b`. App ID `org.plentysoftware.refuel`. On Plenty Core 0.31.2. `rust` and `main` at 6e48952: Build 50048469774 and Screens 50048470040 green on `rust`; Release 50055774701 green.
- **Its own F-Droid repo:** https://refuel.plentysoftware.org/ (add link `https://refuel.plentysoftware.org/repo?fingerprint=6a94abd579fd712b6882ae1217a32e36e3f95c8763b78605f4b41e7cf2a33e76`; repo key SHA-256 `6A:94:AB:D5:79:FD:71:2B:68:82:AE:12:17:A3:2E:36:E3:F9:5C:87:63:B7:86:05:F4:B4:1E:7C:F2:A3:3E:76`, `CN=Plenty Refuel F-Droid repo`, alias `refuelrepo`). Made by Declan on 17 Dec (repo secrets `FDROID_KEYSTORE`, `FDROID_KEYSTORE_PASS`); `fdroid-repo.yml` (copied from Little Joey's, with `tools/fdroid-repo/`) rebuilds it on GitHub Pages after each Release run, and stops with a notice, publishing nothing, if a secret is ever missing. First build: run 50058520940, the index lists 0.1.0. Obtainium reads the GitHub releases.
- **Released without the phone click-check, at Declan's word (17 Dec, 21:20); he checks after release** (list under Decisions).

## Where it's at (17 Dec 2026, part B follow-ups, laptop only)
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). The bin in backups is Plenty Core's `plenty_store::binfile` (`bin.json`, each with its deletion day; only the parts ticked come back); a backup made before still brings its bin back (tests). `rust` a36ca7f: Build 50003518118 green; Screens 50003518072 **red on all six**: the walk now goes past the car form's Save (38 pictures, was 29), but the walker's own switches save the car as a plug-in hybrid, so the row's name changes and it can't find Hatchback again (a limit of Core's screens.py, for Core; nothing wrong in the app).
- **Screens check (17 Dec):** `.github/workflows/screens.yml` runs Plenty Core's `tools/screens.py` on pushes to `rust` and `main` on six screens (phone, large text, small phone, tablet, sideways, dark), results on `ci-results` as `screens-rust*`. Before the first start, `tools/screens_seed.sh` puts a made-up person in `files/rust` (records from `tools/screens_seed_data.py`, written into the store by `crates/logic/examples/screens_seed.rs`; the state file with screenshots allowed and True black), reads every file back and fails on a mismatch. The tool is Core's `screens-tool` branch (fcc6cc2: taps under the bottom bar, first-open fixes, no Scan the QR code on the camera-less emulator) until it reaches this app's core. Seed: a made-up petrol hatchback on U91 with five made-up fill-ups and a made-up Home. `rust` 8e7d173, Screens 49939946278 green on all six (29 to 34 pictures), Build 49939946201 green. Fixed from the pictures: **Android's Back closed Refuel from anywhere** (the window had no Back depth; now dialogs, the menu, pages, forms, Settings, then the Map). **For the next pass:** first open's car ("My car") becomes the main car beside one already kept; Transfer between devices › Scan another device's code opens Other ways to sync; the check stops after saving a car in Settings › Your cars (Save goes back to Your cars, then Back lands on the Map), so the pages after Your cars aren't pictured yet; the map's tiles are blank on the emulator.
- **Screens fix (17 Dec, second pass):** first open's car is the main car only when no car is kept yet (a car brought in stays main; engine test added). `rust` a729531, Build 49944509755 and Screens 49944509687 green; Your cars shows Hatchback as Main car and My car beside it. **Left:** the check still stops after the car form's Save in Your cars (the walker taps Save, which rightly closes the form, then loses its place: a limit of Core's screens.py, not the app); Scan another device's code still opens Other ways to sync (left: the camera-less emulator's scanner makes the walk lose its place).
- Branch `rust` at `ae84262`, **Build green** (run 49859894420, debug APKs `plenty-refuel-debug`). Core `refuel-core` at `04b5064`, **Check green** (run 49859583021; 0.29.0 already in it). Not released; not yet seen on the Pixel.
- **Home and Work without location:** tapping Home or Work (Settings › Map and list) asks how: **Use my location**, **Use this map's centre** (the middle of the Map tab as last seen; if the map hasn't been opened it says to move the map there first), or **Search for a place** (Map's on-phone search: a saved place, a station's name, a suburb or postcode; nothing typed is sent). Show in Home Assistant unchanged.
- **The search keyboard no longer swallows taps** (Core, every app): while a `SearchBar` has the keyboard up, a tap anywhere outside it closes the keyboard and then goes on to what was tapped (a tab, a result, the map); the keyboard's Search key closes it too (`PlentyWindow` watches presses with a `SwipeGestureHandler` that is off the rest of the time).
- **Your data's words** (Core): `settings::App.export` (`Export { password, connect }`, both true by default, so other apps read as before) picks the Move page warning and Choose what to export's line. Refuel sets both false: no "add a password", no "Plenty Connect details".
- **Settings › Permissions** now opens its page (Location, only while open; Notifications; Android's page), and **Plenty Software** opens plentysoftware.org (from the Settings audit).
- **Backups carry the bin (17 Dec):** a backup now holds the bin's records too (it said so but read only `Store::list`, which leaves them out); bringing one back puts them back in the bin. The export file still leaves the bin out, as before. Test `the_bin_goes_in_the_backup_and_comes_back_to_the_bin`. `rust` d747fd6, Build 49871681741 green.
- To check on the Pixel: the three Home choices; a tap on a tab or result with the search keyboard up; the Move page text; Permissions.

## Before (17 Dec 2026, part B: the Pixel check)
- Branch `rust` at `8ee152d`, **Build green** (run 49853619392, debug APKs `plenty-refuel-debug`; Core `refuel-core` `8ef99b2`). Part B done except what is listed under "Not checked". Not released.
- **Checked on the Pixel 9a** (location never granted; "Don't allow" chosen at both asks; the app copes: Nearby asks "Allow location, or save Home"): first open and Steps 1 and 2 (petrol, and electric with plugs); Map tab and its chips; Nearby fuel (real WA prices, 1,004 stations parsed) and charging (OpenStreetMap square, parsed); a station; a charger; the calculator; Saved; Trends; Fill-ups and its form (date and time pickers, Save); price alerts (add); discounts form; cars; starred chips (Other menu star, hold-and-drag reorder kept); every Settings page (Plenty Connect incl. a bad link, Other ways to sync and Pair a device, Your data, Backups, Recycle bin, Fuel data with every state's how-to, Charger maps, Notifications, Map and list, Trends and history, Fill-ups); the five notification channels exist; both widgets and the three shortcuts (nearby, charging, calculator) are declared.
- **Fixed** (Core `8ef99b2`, rust `7e26da5`, `b944888`, `daf2233`, `b8c201f`, `8ee152d`):
  - The chips bar stretched the whole screen and its chips were 20px wide (Core `BarChip`/`ChipsWithMore` stretch and preferred width; Refuel's bar also fixed in height). Short lists, short forms and pages stretched their fields: `alignment: start`.
  - Other ways to sync › Sync with another device did nothing (`open_phone` not handled); What's stored did nothing (now "Files 101 KB · Cache 1.1 MB").
  - Typing a price lost focus after the first digit (the form redrew); the Total now updates in place.
  - Gear button label showed `plenty_settings`; the Recycle bin text showed `%1$d days`; an alert's row showed its raw `home`; the form said "When (year-month-day hour:minute)".
  - Station page showed "Fill up, about 0 L, $0.00" for a car with no tank size (now hidden).
  - Charge numbers showed "0% to 0%" (a state file written before they were set; now 20 to 80).
  - An empty Nearby charging list talked about fuel prices; it now says so and opens Charger maps.
  - With no location and no Home, a place found by Map's search is where Nearby looks.
  - Map tab's window is `see-through` (as Find).
  - Build: packaging failed twice with no reason (the runner's disk); the workflow now removes the computer-test build before Gradle and shows the stack trace.
- **Not checked, and why:**
  - The map under the see-through screen (taps, drags, pinch, pill drawing): adb screencap cannot capture the MapLibre layer (the area is black in every picture although tiles load, 200 OK, and the system bar colour follows the style), so alignment is unconfirmed; the pins' taps are not verified. Needs Declan's eyes.
  - Export, Share, Back up now, CSV export and Bring in: they open Android's share sheet or file picker (never opened, per the rules); rely on the logic tests.
  - Backups' Choose folder: the folder picker would show Declan's folders. Skipped. (A daily backup in the app's own folder was made: `plenty-refuel-….zip`.)
  - Home and Work and Show in Home Assistant: Home could only be set from the phone's location, which was not granted (since fixed: map centre and search).
  - Directions, Open the network's app, Report a wrong price: not tapped (they open other apps); the `geo:` link is built in `screens.rs::directions` (not seen in logcat).
  - Saved's hold-to-choose, the bin and Undo, a joined Plenty Connect (no server), Plenty Connect's server prices, state keys (no keys), Home screen widgets added (not added, per the rules), Notifications turned on (needs the notification permission).
- Open for Declan: Your data's Move page text still says "add a password" and "your Plenty Connect details", but the file has neither (Core's words). The fuel menu on an electric car's Other list lacks E10. A short tap on the first Nearby tab after opening was sometimes ignored while the keyboard of an earlier search stayed up.

## Before (17 Dec 2026, part A's third session: the rest of the laptop work)
- Branch `rust` at `5e836f0`, **Build green** (run 49823715944, debug APKs `plenty-refuel-debug`). Part A is done; part B (the Pixel) is next.
- Built this session:
  - **Your data** (`logic/src/data.rs`, `app/src/more.rs`): Choose what to export / bring in with ticks (Cars, Saved, Discounts, Alerts, Fill-ups, Settings) as the `PLENTYREFUEL1:` file; bringing in adds only what isn't there; Transfer between devices (Share or save a backup, Bring in from a file, Nearby and Scan open Other ways to sync); **Other apps and files:** Export fill-ups as CSV (formula guard on), Bring in fill-ups from a CSV (a car named that isn't here is added; "Added 24 fill-ups").
  - **Backups**: Plenty Core's zip (every record with its bin state, the settings that travel), a backup a day in the app's `backups` folder (newest 7), a copy in a folder the person picks (newest 7 there), Back up now.
  - **Plenty Connect**: join by pasting or scanning a link (first open's third button too), the sync round (`logic/src/sync.rs`) every 15 minutes and soon after each change, the status card, Disconnect this app / all apps, and Refuel's **Prices from your server** section (which states the server has; **Use the server's prices first**, on).
  - **The server's prices** (`logic/src/server.rs`, `refresh::run_with`): with `refuel-prices` and Use the server's prices first, a refresh asks `/api/v1/refuel/sources`, then each state the server has (stations once a day with all prices, else only prices since the server's last `now`); the phone calls a state itself only when the server doesn't have it and the phone has its key. With `refuel-chargers`, the charger lists come per state from `/api/v1/refuel/chargers` and the phone asks no grid square (`refresh::chargers_with`). A server that can't be reached leaves the phone on its own keys.
  - **Other ways to sync** (`logic/src/devices.rs`): pair with a code (show or scan), Sync now, unpair; skipped while joined to Plenty Connect.
  - **Smaller gaps:** the car pill on Nearby opens a car picker; starred chips are held and dragged along the bar into order (Core's `ChipsWithMore` `can-arrange`, with increment and decrement for screen readers); holding a Saved card chooses it (✕ · count · Move earlier, Move later, Delete to bin); WA's tomorrow prices (once a day, saved WA stations, the main car's fuel) and fill-up reminders (after the person's usual gap) as notifications; Map's search finds a saved place, a station or a suburb or postcode on the phone; the fill-up form's When uses Plenty Core's date and time pickers.
- Engine: 2 new tests (`find`, fill-up reminders). Logic: new tests for data, devices and the server client.
- **Core** `refuel-core` at `a72550a` (ChipsWithMore drag, Slint only), Check green (run 49820818054, after re-running the known random `two_phones_pair_sync_and_unpair`); `main` (0.28.0) is already in it.

## Before (16 Dec 2026, part A's second session: the app half)
- Branch `rust` at `67883c7`, **Build green** (run 49812994251, debug APKs `plenty-refuel-debug`). Outline 1.0.0. **Engine done** (`crates/refuel`, 74 tests).
- **Logic done** (`crates/logic`, tests green on GitHub): `phone.rs` (the `Phone` trait: secrets by plain name `sources_<state>_key`, fetch, Wi-Fi), `keep.rs` (store, `refuel-settings.json`, `refuel-app.json`, caches in `cache/`: stations, prices, chargers, history, NSW budget, `sources.json`), `act.rs` (cars, first car, stars and look-once, save/undo/bin/put back, saved stations and places, Home/Work with **Show in Home Assistant** (`ha: true`), fill-ups using once discounts), `refresh.rs` (the plan's sources asked and parsed, history, NSW budget and token, alerts once a drop with quiet hours, big changes, source problems said once, charger lists per square), `views.rs` (fuel bar, Nearby fuel and charging, pins, station, charger, calculator, Saved, Trends, Fill-ups, both widgets, bin lines), `pages.rs` (every §7 page of Refuel's own, Notifications, Home and Work), `plan::SERVER_PATH` = `/api/v1/refuel`.
- **App** (`crates/app`, its own workspace, lib `plenty_refuel`): `ui/refuel.slint` (`RefuelWindow`: tabs Map·Nearby·Saved·Trends·Fill-ups with `ChipsWithMore`/`ChipsMenu`, `PinMap` with the floating card, `NumbersUnitsRow`, `BandChart`; station, charger, calculator and state pages; forms; first open and Step 1/2; Settings; bin; dialogs; colour; App lock), `lib.rs` (Little Joey's Settings pattern), `screens.rs`, `android.rs` (hooks: background refresh and charger lists, widgets `CheapestWidget`/`SavedWidget`, shortcuts nearby/charging/calculator, `plenty_shell::map`, location only while open, Keystore secrets).
- **Build** has Little Joey's app steps (Slint download, cargo-deny for crates/app, app tests, Android clippy, cargo ndk, `assembleDebug`, artifact `plenty-refuel-debug`).
- **Core** `refuel-core` unchanged this session (6d9940c, contains 0.28.0); nothing needed fixing.
- **Plenty Connect**: done by its own helper (PR #4); its endpoints are `/api/v1/refuel/…`. **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**

## Next (exactly where to start): part B on the Pixel
1. `gh run download 49823715944 -n plenty-refuel-debug`; install the arm64 debug APK (uninstall an older debug build first). Read the screen as text first.
2. Check every screen (the card's list), and especially this session's new pieces:
   - Nearby's car pill opens "Which car?" (with two cars and Switch cars on Nearby on); the radius pill still works.
   - Hold a starred chip in the fuel bar and drag it along: the order stays after reopening (Fuels and chargers shows it too).
   - Saved: hold a card (✕ · "1 chosen" · Move earlier, Move later, Delete to bin); tap others to add; Undo after deleting one.
   - Add a fill-up: When's two buttons open the date and time pickers; Save keeps them.
   - Map's search: "Home", a station's name, a suburb or postcode from the cached stations; the map moves there.
   - Settings › Your data: Choose what to export (ticks, share sheet, a `.plentyrefuel` file), bring it back in (only what isn't there), Export fill-ups as CSV and bring it in; Transfer between devices.
   - Backups: Back up now (share sheet), Choose folder (a folder under Download/plenty-test), the first copy there.
   - Plenty Connect: needs a server with PR #4 (`refuel-connect`); if none, check the page unjoined and that pasting a bad link says so. Joined: status card, Prices from your server, Use the server's prices first, Sync now, Disconnect. **Released in Plenty Connect 0.34.0 (17 Dec, merged through Connect's PR #11).**
   - Other ways to sync: the pair page shows a code (a second phone isn't needed to see it; closing it stops it).
   - Notifications: WA's tomorrow and Fill-up reminders channels exist (turning Remind me to log a fill-up on turns its channel on).
3. Fix anything found in one or two pushes, Build green, then screenshots (made-up data), STATUS, REWRITE, the release note, the card and the log.

## Decisions made for Declan
- **17 Dec: released without the phone click-check at Declan's word; he checks after release.** 0.1.0 passed Build and Screens (121 pictures on six emulator sizes); the last Pixel pass was on 8ee152d. Click-test list left for Declan: (1) the map itself under the see-through screen: pins line up, taps, drags, pinch, the pills (screenshots can't see MapLibre's layer); (2) Home and Work by Use my location, Use this map's centre and Search for a place; (3) a tap on a tab or a result with the search keyboard up; (4) a tap in a text box opens the keyboard with the cursor where tapped (Core 0.31.1); (5) Settings › Your data's Move page words, and Permissions; (6) Export, Share, Back up now, CSV export and Bring in, and Backups' Choose folder (share sheet and file pickers); (7) Directions, Open the network's app, Report a wrong price; (8) Saved's hold-to-choose, the bin and Undo; (9) joining Plenty Connect 0.34.0 with Prices from your server; (10) a state key (Queensland first, once its sign-up is done; later, Declan 17 Dec); (11) the widgets added and notifications on (WA's tomorrow, fill-up reminders); (12) Other ways to sync with a second phone (waits for a second device).
- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: cars, places, discounts, alerts and fill-ups (hex ids) become `<device prefix><old id>`; references between records follow (anywhere in a record, whole values or keys), a fill-up's car among them, and so do the main car (Settings) and the car chosen on Nearby. It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
- 17 Dec (part A, third session): the export file has no password yet; it carries no keys or caches (those never leave the phone), and Backups' zip is Plenty Core's own. Suggested: Core's password lock when Your data gains it for every app.
- 17 Dec: Plenty Connect's "What this app sends" switches aren't shown; every Refuel record syncs (as Little Joey). The "Stays on this phone" note names the state keys, map areas and this phone's own settings.
- 17 Dec: the server's prices are asked only while **Use the server's prices first** is on (as §8.10); with it off, the phone asks every state itself. Stations come once a day per state (then all its prices), else only what changed since the server's last answer. Trends still uses the phone's own history; the server's `area` and `history` are for a later update.
- 17 Dec: with `refuel-chargers` and a list for the states around Home (or where Refuel was last opened), the phone asks no grid square of its own; without one, the phone's own sources as before.
- 17 Dec: Remind me to log a fill-up reminds once the person's usual gap between fill-ups has passed (the average of the last six, between 3 and 30 days; a week until there are two), and again a gap later; turning it on also turns on Notifications › Fill-up reminders.
- 17 Dec: WA's tomorrow prices: one notification a day (WA's date), after tomorrow's prices appear, for saved WA stations and the main car's fuel (U91 without a car), with the change from today.
- 17 Dec: Map's search runs on the phone only (saved places, then station names, then a suburb or postcode in the stations' addresses); nothing typed is sent, and Plenty Core has no geocoder yet. Held: a street address search, suggested through Plenty Connect's maps when Find's tiles feature brings one.
- 17 Dec: starred chips are put in order by holding one and dragging it along the bar (Core's `ChipsWithMore` `can-arrange`); a screen reader's increment and decrement move it one place.
- 17 Dec: holding a Saved card chooses it; Move earlier and Move later move every chosen one a place, keeping their order; Delete to bin offers Undo when one was chosen.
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
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin** (restoring brings back what was binned in the last 30 days). Checked on `rust`: this app's backup already does (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (each with the suggestion being built)
- Plenty Connect map tiles: Find's tiles feature isn't built yet; the map takes any style address, OpenFreeMap until then.
- Charging networks' own feeds: none public; the page says "None yet".
- Street address search on Map: no geocoder in Plenty Core; built: the phone-only search (saved places, stations, suburbs and postcodes). Suggested: Plenty Connect's maps when Find's tiles feature adds search.
- A password on the export file: suggested with Core's lock when Your data gains it for every app.

## Open questions (truly new; also in the outline §11)
1. ~~QLD and SA server-to-server~~: answered 16 Dec night, keep as built.
2. Overpass discourages direct app use; built: server fetch, or per square once a month.
3. QLD and SA may ask for usage numbers; Refuel keeps none.
