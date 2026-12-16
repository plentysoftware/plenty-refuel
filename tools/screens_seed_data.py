"""The Screens check's made-up person for Plenty Refuel (made-up data only): one made-up car, a petrol hatch on
unleaded 91, with a few made-up fill-ups over the past two months, and a made-up Home. Printed as the seed that
crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the
emulator)."""
import json
from datetime import datetime, timedelta, timezone
bne = timezone(timedelta(hours=10))
today = datetime.now(bne).replace(hour=7, minute=40, second=0, microsecond=0)
def at(days):
    return (today - timedelta(days=days)).isoformat() + "[Australia/Brisbane]"
CAR = "seedcar1"
records = [
    {"collection": "refuel", "id": CAR, "data": dict(kind="car", name="Hatchback", runs_on="petrol", fuel="u91",
                                                    tank_l=50, fill_l=45, uses_l100=6.8, is_main=True, order=0)},
    {"collection": "refuel", "id": "seedplace1", "data": dict(kind="place", type="place", name="Home",
                                                             label="home", lat=-27.4698, lon=153.0251, order=0)},
]
odo = 45_800
for i, (days, litres, price) in enumerate([(56, 38_400, 1889), (42, 40_100, 1959), (27, 41_200, 1929),
                                           (13, 39_700, 1849), (2, 36_900, 1899)]):
    odo += 560
    records.append({"collection": "refuel", "id": f"seedfill{i + 1}", "data": dict(
        kind="fillup", car=CAR, type="fuel", place_name="Made-up Servo, Example St", at=at(days), amount=litres,
        price=price, total=round(litres * price / 10_000), odometer_km=odo, filled=True)})
state = {"welcomed": False, "car": CAR, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"refuel-app.json": state}, "records": records}))
