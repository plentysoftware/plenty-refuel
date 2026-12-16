# Plenty Refuel: status

## Where it's at (16 Dec 2026, part A)
- Branch `rust`. Outline 1.0.0 (`docs/outlines/`, inbox). **Engine done** (`crates/refuel`, 74 tests): every sum in §8 with §8.4's worked example, money in tenths of a cent and cents, freshness (VIC yesterday, WA tomorrow, out of stock), discounts, chargers merged, NSW call budget (on Core's `plenty-sync::budget`), history and Trends, alerts and quiet hours, CSV and `PLENTYREFUEL1:`, settings, every source's requests and parsers on saved samples, the privacy test.
- Core: `refuel-core` (worktree `~/plenty/plenty-core-refuel`), on 0.28.0: `plenty-sync::budget` done. Next: the map piece, `ChipsWithMore`, NumbersRow units, band chart.
- Next: Core pieces, `crates/logic`, `crates/app`, `android/`, Plenty Connect (`refuel-connect`), website pages.

## Decisions made for Declan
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
1. QLD and SA say their API is server-to-server; built: a person's own token on their phone, with Plenty Connect recommended.
2. Overpass discourages direct app use; built: server fetch, or per square once a month.
3. QLD and SA may ask for usage numbers; Refuel keeps none.
