<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Refuel icon">
</p>

<h1 align="center">Plenty Refuel</h1>

<p align="center">
  <strong>Fuel prices and chargers near you, across Australia.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-refuel/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-refuel?include_prereleases&label=beta&color=164E7A"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-164E7A">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-refuel/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://refuel.plentysoftware.org/"><img alt="Get it on F-Droid from the Plenty Refuel repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-refuel"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a>
</p>

Plenty Refuel shows fuel prices and electric car chargers across Australia, straight from each state's official price scheme and open charger maps. It works on its own, and your location never leaves your phone. Australia only.

> **Beta.** Plenty Refuel is in beta (versions 0.x; the badge above shows the newest). It works, but expect the odd rough edge. Releases are marked "(beta)". Version 0.22.0 is on Plenty Core 0.33.0, as every Plenty app. Please report anything wrong (Settings › Send feedback, or [Issues](https://github.com/plentysoftware/plenty-refuel/issues)).

## What it does

- **Map and Nearby:** the cheapest and closest stations for your car's fuel. Live prices where the state gives them; Victoria's are yesterday's and say so; WA's tomorrow prices come as a notification.
- **Your fuels:** U91, U95, U98, E10, E85, Diesel, Premium diesel and LPG; star the ones you use and the rest sit under Other.
- **Charging:** chargers from OpenStreetMap, Open Charge Map and the government lists, and a charge calculator for time and cost.
- **Saved and alerts:** saved stations and places, and an alert when a price drops under yours.
- **Trends and fill-ups:** price trends near you, and a fill-up log for each car with discounts, L/100 km (or kWh/100 km) and cost per km.
- **Fuel data:** Settings › Fuel data lists every state, what it gives, and a step-by-step how-to for its key.
- **Home and Work:** from your location, the map's centre or a search on the phone (cities and towns found before any prices come in).
- **Maps:** your household server's own map of the country when it has one, kept on the phone too for no signal; OpenFreeMap otherwise, if you allow it. On a tablet or sideways, a station shows beside the list.
- **Quick to reach:** two widgets (Cheapest nearby, Saved stations) and three shortcuts.
- **Your data:** a backup a day (the newest 7, in a folder you pick if you like), fill-ups as CSV both ways, and moving everything to a new phone.
- **Sync:** through your own [Plenty Connect](https://plentysoftware.org/apps/connect/) server (0.34.0 or newer), which can also hold the state keys and fetch prices and chargers once for the whole household, or straight to another phone.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add Plenty Refuel's own repo: on your phone, open [https://refuel.plentysoftware.org/](https://refuel.plentysoftware.org/) and tap **Add to F-Droid**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Refuel. |
| **Obtainium** | [Add Plenty Refuel to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-refuel), or add `https://github.com/plentysoftware/plenty-refuel`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-refuel/releases): `arm64` for most phones, `armv7` for older ones, `x86_64` for emulators. |

```
https://refuel.plentysoftware.org/repo?fingerprint=6A94ABD579FD712B6882AE1217A32E36E3F95C8763B78605F4B41E7CF2A33E76
```

Plenty Refuel is signed with the same key as every Plenty app, so all three give you exactly the same app. To check you have the real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `6A:94:AB:D5:79:FD:71:2B:68:82:AE:12:17:A3:2E:36:E3:F9:5C:87:63:B7:86:05:F4:B4:1E:7C:F2:A3:3E:76`

## Help

<details>
<summary><b>Do I need a key for my state?</b></summary>

Western Australia needs none. Queensland, New South Wales (with the ACT and Tasmania), South Australia and Victoria each give a key from their own price scheme (free, or a nominal dollar or so in Queensland and South Australia): Settings › Fuel data › your state shows the steps. Put it on your phone, or have whoever runs your Plenty Connect server add it once for the household.
</details>

<details>
<summary><b>Why are Victoria's prices a day old?</b></summary>

Victoria's public price data is at least 24 hours old, so Refuel labels every Victorian price "Yesterday's price".
</details>

<details>
<summary><b>Do I need a server?</b></summary>

No. Refuel works on its own. A [Plenty Connect](https://plentysoftware.org/apps/connect/) server you run at home keeps your cars, places and fill-ups in step across your phones, and can fetch prices and chargers once for the whole household.
</details>

## Build

Plenty Refuel is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev), the map on [MapLibre Native](https://maplibre.org)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-refuel
cd plenty-refuel
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

## Credits

- Fuel prices: the State of Queensland, the NSW Government (FuelCheck), FuelWatch (Western Australia), the State of South Australia, and the State of Victoria through the Service Victoria Platform (CC BY 4.0). Each state's own credit line is on its stations and in About.
- Chargers: [OpenStreetMap](https://www.openstreetmap.org/copyright) contributors (ODbL), [Open Charge Map](https://openchargemap.org) (CC BY 4.0) and the state governments' lists.
- The map: [MapLibre Native](https://maplibre.org) and [OpenFreeMap](https://openfreemap.org) tiles.
- [Plenty Core](https://github.com/plentysoftware/plenty-core) (GPL-3.0), the Rust base every Plenty app shares, and [Slint](https://slint.dev) for its screens.

## Privacy

No ads, no account, no analytics, no tracking. Your location stays on your phone: price and charger requests ask only for a whole state or a wide square of the map, never where you are. Your keys stay on your phone (or on your own server). Nothing goes anywhere else.

How each promise is kept, and how to report a security problem privately: [SECURITY.md](SECURITY.md).

## Part of Plenty Software

Plenty Refuel is made by [Plenty Software](https://plentysoftware.org/), on Plenty Core, the Rust base every Plenty app shares.

## Licence

GPL-3.0. See [LICENSE](LICENSE).
