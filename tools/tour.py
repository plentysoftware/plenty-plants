#!/usr/bin/env python3
"""
A tour of the screens the shared screen check doesn't reach: every tool, Diagnose start to finish, a plant's family
tree, the wishlist, adding a plant, and each Sources page with Add a source. Takes a screenshot of each and notes any
crash. Debug build only (it opens screens straight from adb). Usage: tour.py <apk> <out dir>
"""
import os, re, subprocess, sys, time
import xml.etree.ElementTree as ET

APK, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
PKG = "org.plentysoftware.plants.debug"
A = "org.plentysoftware.plants"
report, problems = [], []
n = [0]


def sh(*a, timeout=60):
    try:
        return subprocess.run(a, capture_output=True, text=True, timeout=timeout).stdout
    except subprocess.TimeoutExpired:
        return ""


def adb(*a, timeout=60):
    return sh("adb", *a, timeout=timeout)


def shot(name):
    n[0] += 1
    f = f"{n[0]:03d}-" + re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")[:60] + ".png"
    time.sleep(1.2)
    with open(os.path.join(OUT, f), "wb") as out:
        subprocess.run(["adb", "exec-out", "screencap", "-p"], stdout=out, timeout=30)
    report.append(f"![{name}]({f})  \n{name}\n")


def dump():
    adb("shell", "uiautomator", "dump", "/sdcard/ui.xml")
    x = adb("shell", "cat", "/sdcard/ui.xml")
    try:
        return ET.fromstring(x[x.index("<"):])
    except Exception:
        return ET.fromstring("<hierarchy/>")


def label(e):
    return (e.get("text") or e.get("content-desc") or "").strip()


def find(text, exact=False):
    for e in dump().iter("node"):
        t = label(e)
        if (t == text) if exact else (text.lower() in t.lower()):
            return e
    return None


def tap(text, exact=False, scrolls=4):
    for _ in range(scrolls + 1):
        e = find(text, exact)
        if e is not None:
            b = list(map(int, re.findall(r"\d+", e.get("bounds"))))
            adb("shell", "input", "tap", str((b[0] + b[2]) // 2), str((b[1] + b[3]) // 2))
            time.sleep(1.5)
            return True
        adb("shell", "input", "swipe", "540", "1700", "540", "900", "300")
        time.sleep(0.8)
    report.append(f"- couldn't find **{text}**\n")
    return False


def crash(where):
    log = adb("logcat", "-b", "crash", "-d")
    if PKG in log or "FATAL EXCEPTION" in log:
        problems.append(f"CRASH at **{where}**\n```\n{log[-3000:]}\n```")
        adb("logcat", "-b", "crash", "-c")
        return True
    return False


def start(activity, *extras, name=None):
    adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.{activity}", *extras)
    time.sleep(2.5)
    crash(name or activity)
    shot(name or activity)


def back():
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)


adb("install", "-r", "-g", APK, timeout=240)
adb("logcat", "-b", "crash", "-c")
# first open: the shared welcome, then the test data
adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(4)
for t in ("Let's start", "I agree, carry on", "Start fresh", "Not now", "Got it", "Done", "OK"):
    if find(t, exact=True) is not None:
        tap(t, exact=True)
env = dict(os.environ, PLENTY_PKG=PKG)
subprocess.run(["bash", "tools/screens_seed.sh"], env=env, timeout=120)
adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.MainActivity")
time.sleep(3)
shot("Today, seeded")
for chip in ("Toxic", "Wishlist", "Propagating"):
    tap("Plants", exact=True)
    if tap(chip, exact=True):
        shot(f"Plants: {chip}")
crash("Plants filters")

# every tool
for kind in ["water", "repot", "safety", "weeds", "pests", "sensors", "away", "labels", "propagation", "veggie", "supplies", "guides"]:
    start("ToolActivity", "--es", "kind", kind, name=f"Tool: {kind}")
    if kind == "repot":
        tap("Change"); tap("Monstera", exact=True); tap("Roots out of the holes"); tap("Roots circling the pot"); shot("Repot: Monstera, two signs")
    if kind == "weeds":
        tap("Lantana"); shot("Weeds: Lantana open")
    if kind == "pests":
        tap("Mealybugs"); shot("Pests: Mealybugs open")
    if kind == "safety":
        tap("Dogs", exact=True); shot("Safety: dogs")
    if kind == "away":
        tap("3 days"); shot("Away: 3 days"); tap("I'm home"); shot("Away: home again")
    if kind == "labels":
        tap("Select all"); shot("Labels: all"); tap("Make 5 labels"); time.sleep(3); shot("Labels: share sheet"); back()
    if kind == "veggie":
        tap("Change"); tap("Temperate"); shot("Veggie: temperate")
    if kind == "guides":
        tap("Watering well"); shot("Guides: watering open"); tap("Search the care library"); adb("shell", "input", "text", "fern"); time.sleep(1); shot("Guides: search fern")
    if kind == "supplies":
        tap("Liquid fertiliser"); shot("Supplies: edit"); back()
    if kind == "water":
        tap("30 cm"); tap("Succulent or cactus"); shot("Water: 30 cm succulent")
    crash(f"Tool {kind}")
    back()

start("LightMeterActivity", "--es", "home", "seed-home", "--es", "spot", "seed-lounge", name="Light meter for the lounge")
tap("Measure for 20 seconds"); time.sleep(22); shot("Light meter: measured"); back()

# Diagnose, start to finish
start("DiagnoseActivity", "--es", "plant", "seed-monstera", name="Diagnose: Monstera")
tap("Yellow leaves"); tap("Drooping"); tap("Mushy stem or base"); shot("Diagnose: symptoms picked")
tap("Check my plant"); time.sleep(6); crash("Diagnose run"); shot("Diagnose: result")
adb("shell", "input", "swipe", "540", "1800", "540", "600", "300"); shot("Diagnose: result, lower")
tap("Check again in a week"); shot("Diagnose: follow-up set")
back()
start("DiagnoseActivity", name="Diagnose: no plant")
tap("Change"); shot("Diagnose: which plant"); back()

# plant screens
start("PlantActivity", "--es", "plant_id", "seed-cutting", name="Plant: cutting")
adb("shell", "input", "swipe", "540", "1800", "540", "500", "300"); shot("Plant: cutting, family tree")
start("PlantActivity", "--es", "plant_id", "seed-fiddle", name="Plant: wishlist")
start("PlantActivity", "--es", "plant_id", "seed-monstera", name="Plant: Monstera")
tap("Edit"); shot("Plant: edit menu"); back()
adb("shell", "input", "swipe", "540", "1800", "540", "400", "300"); time.sleep(2); shot("Plant: Monstera, lower")
adb("shell", "input", "swipe", "540", "1800", "540", "400", "300"); time.sleep(2); shot("Plant: Monstera, bottom")
crash("Plant screens")
start("AddPlantActivity", name="Add a plant")
adb("shell", "input", "text", "mon"); time.sleep(1.5); shot("Add a plant: mon")
start("IdentifyActivity", name="Identify")
start("HomesActivity", name="Homes")

# settings: each Sources page, Add a source, AI
adb("shell", "am", "start", "-W", "-n", f"{PKG}/{A}.PlantsSettingsActivity")
time.sleep(2)
tap("Sources and AI"); shot("Settings: Sources and AI")
for area in ("Identify", "Diagnose", "Plant info and care", "Safety", "Weather"):
    if tap(area, exact=True):
        shot(f"Sources: {area}")
        tap("Add a source"); shot(f"Sources: {area}, add a source"); back()
        back()
tap("AI write-ups", exact=True); shot("AI write-ups"); tap("Which AI"); shot("AI: which"); back(); back()
back()
tap("Plants and care"); adb("shell", "input", "swipe", "540", "1800", "540", "600", "300"); shot("Plants and care, lower"); back()
tap("Notifications", exact=True); shot("Notifications (care reminders)"); back()
crash("Settings")

with open(os.path.join(OUT, "report.md"), "w") as f:
    f.write("# Plenty Plants tour\n\n## Problems\n\n" + ("\n".join(problems) if problems else "None found.") + "\n\n## Screens\n\n" + "\n".join(report))
print("problems:", len(problems))
