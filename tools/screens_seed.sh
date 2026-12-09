#!/usr/bin/env bash
# Test data for the Screens check: a home in Townsville with three spots, a few plants (some due today, one toxic,
# a cutting, a wishlist plant), a supply and a scan, so every list and plant screen is drawn with something in it.
# Run by plenty-apps' screens.py after first open, with adb on hand and PLENTY_PKG set.
set -euo pipefail
PKG="${PLENTY_PKG:?}"
# a release build can't be written to from adb: nothing to add (the check runs with the app as a new person sees it)
# (adb shell's exit code isn't always run-as's, so the words are checked too)
probe="$(adb shell run-as "$PKG" echo ok 2>&1 || true)"
if [ "$(echo "$probe" | tr -d '\r')" != "ok" ]; then echo "not a debug build: no test data"; exit 0; fi
adb shell am force-stop "$PKG"
python3 - > /tmp/plants-seed.json <<'PY'
import json, time, uuid
now = int(time.time() * 1000); day = 86_400_000
H = "seed-home"; L = "seed-lounge"; B = "seed-bed"; O = "seed-out"
home = {"id": H, "name": "Home", "place": "Bohle Plains, Queensland", "lat": -19.31, "lon": 146.69, "climate": "tropical",
        "spots": [{"id": L, "name": "Lounge", "light": "bright", "outdoors": False, "lux": 3200, "luxAt": now - 3 * day},
                  {"id": B, "name": "Bedroom", "light": "medium", "outdoors": False, "lux": 0, "luxAt": 0},
                  {"id": O, "name": "Back patio", "light": "sun", "outdoors": True, "lux": 0, "luxAt": 0}],
        "created": now - 90 * day}
def log(kind, ago, by="", text=""):
    return {"id": str(uuid.uuid4()), "kind": kind, "at": now - ago * day, "by": by, "text": text, "photo": ""}
def plant(pid, name, sci, key, spot, every, last, toxic="", status="growing", parent="", extra=None):
    p = {"id": pid, "name": name, "scientific": sci, "family": "", "homeId": H, "spotId": spot, "status": status, "careKey": key,
         "every": every, "last": {k: now - v * day for k, v in last.items()}, "snoozed": {}, "toxicity": toxic, "toxicNote": "",
         "lightNeed": "", "potCm": 20, "notes": "", "photos": [], "log": [log("added", 60)] + [log(k, v, "Sarah" if k == "water" and v > 3 else "") for k, v in last.items()],
         "parentId": parent, "sensor": "", "dryBelow": 25, "checkAt": 0, "checkWhy": "", "created": now - 60 * day, "changed": now}
    if extra: p.update(extra)
    return p
plants = [
    plant("seed-monstera", "Monstera", "Monstera deliciosa", "monstera", L, {"water": 7, "fertilise": 28}, {"water": 8, "fertilise": 10}, toxic="toxic", extra={"lightNeed": "bright"}),
    plant("seed-pothos", "Golden pothos", "Epipremnum aureum", "pothos", B, {"water": 7, "mist": 0}, {"water": 2}, toxic="toxic"),
    plant("seed-fern", "Boston fern", "Nephrolepis exaltata", "boston-fern", B, {"water": 3, "mist": 2}, {"water": 4, "mist": 3}, toxic="safe"),
    plant("seed-basil", "Basil", "Ocimum basilicum", "basil", O, {"water": 2}, {"water": 2}, toxic="safe"),
    plant("seed-cutting", "Golden pothos cutting", "Epipremnum aureum", "pothos", L, {"water": 2}, {"water": 1}, toxic="toxic", status="propagating", parent="seed-pothos"),
    plant("seed-fiddle", "Fiddle-leaf fig", "Ficus lyrata", "", "", {}, {}, status="wishlist"),
]
plants[0]["log"].append(log("note", 5, "", "New leaf unfurling"))
plants[0]["checkAt"] = now + 2 * day; plants[0]["checkWhy"] = "Follow-up: Too much water (root rot)"
data = {"app": "Plenty Plants", "version": 1, "homes": [home], "plants": plants,
        "supplies": [{"id": "seed-supply", "name": "Liquid fertiliser", "amount": "Half a bottle", "low": True, "note": ""}],
        "scans": [{"id": "seed-scan", "kind": "identify", "at": now - day, "title": "Monstera", "detail": "91% · Monstera deliciosa", "plantId": "seed-monstera", "photo": "", "data": ""}]}
print(json.dumps(data))
PY
adb push /tmp/plants-seed.json /data/local/tmp/plants-seed.json >/dev/null
adb shell chmod 644 /data/local/tmp/plants-seed.json
adb shell run-as "$PKG" sh -c "'mkdir -p files && cp /data/local/tmp/plants-seed.json files/plants.json'"
adb shell rm -f /data/local/tmp/plants-seed.json
# show the seeded home on Today
adb shell run-as "$PKG" sh -c "'mkdir -p shared_prefs; [ -f shared_prefs/plenty_plants.xml ] || printf \"<?xml version=\\\"1.0\\\" encoding=\\\"utf-8\\\"?><map><string name=\\\"home\\\">seed-home</string></map>\" > shared_prefs/plenty_plants.xml'" || true
# weather and Wikipedia switched on (online sources start off), so the screens with them are checked too
adb shell run-as "$PKG" sh -c "'mkdir -p shared_prefs; [ -f shared_prefs/plenty_plants_sources.xml ] || printf \"<?xml version=\\\"1.0\\\" encoding=\\\"utf-8\\\"?><map><boolean name=\\\"on_weather-openmeteo\\\" value=\\\"true\\\" /><boolean name=\\\"on_info-wikipedia\\\" value=\\\"true\\\" /></map>\" > shared_prefs/plenty_plants_sources.xml'" || true
echo "seeded"
