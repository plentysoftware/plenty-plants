# Plenty Plants: the Rust rewrite's inventory

Everything 0.20.4 does, and the rewrite release's extras (handover §10), ticked as the new app does it. Marks:
**E** the engine (`crates/plants`) has its rules and tests; **L** the app logic (`crates/logic`); **S** on screen
(`crates/app`); **P** seen working on the Pixel 9a (part 3, 15 Dec, made-up data and Wikimedia Commons photos). A tick goes in only when every mark is there.

## Data (handover §9)

- [x] `files/plants.json` taken over into Plenty Core's store, every field kept — E L P
- [x] Photos kept by name in `files/photos` — E L P
- [x] Both photo-hash files, so nothing is uploaded again — E L P
- [x] Server deletes waiting — E L P
- [ ] A broken `plants.json` left where it is — E L
- [x] Settings (`plenty_plants`, `plenty_plants_sources`) through the settings rules; `home` this phone's own — E L P
- [x] Keys and added sources sealed on this phone (`plenty_plants_keys`), never travelling — E L P
- [x] Sensor and weather caches carried across — E L P
- [x] The shared bin's `plant` and `plant_home`, with the day they went in — E L P
- [ ] Source ids, task keys, log kinds, statuses, light and climate keys exactly — E
- [ ] Pot labels `plentyplants:plant?id=…&r=…` still open their plant — E L S
- [ ] Send to a phone nearby `PLENTYPLANTS1:` both ways with 0.20.4, 30 MB of photos — E L S
- [x] `plenty_tab` extra (`today`, `plants`, `scan`, `tools`) — L S P
- [ ] Progress in a new plant field, `progress`; a 0.20.4 record leaves it alone; photos also on `photos` — E
- [ ] The app's own zip both ways, limits (50 MB JSON, 30 MB a photo), "That isn't a Plenty Plants file", "Added 3 plants and 1 home" — E L S
- [ ] Settings file rules (`sort`, `who_sees`, `my_name` 60, `order_<area>` 2,000 of `A-Za-z0-9,_-`, `ai_kind`, `ai_model` 120; online sources, AI and Who sees only ever more private) — E L

## Rules (handover §8)

- [x] Care schedule: each task's days, from the library or by hand — E L S P
- [ ] Follow the seasons by climate (cool season stretch, tropics at most 1.3, feeding stops) — E L S
- [x] Follow the weather: rain skip (yesterday or today), hot day a day early — E L S P
- [ ] Soil sensor below `dryBelow` (25%) makes water due; otherwise decides alone — E L S
- [x] Snooze (1, 2, 3, 7 days), Skip this time, Away mode pausing the reminder — E L S P
- [x] Light bands and foot-candles — E L S P
- [x] Climate guess from latitude — E L S P
- [x] Diagnose: the same causes, weights and words; Likely / Possible / Normal / Rule out; four summaries — E L S P
- [x] Identify: sources in order, combined (best + 0.15 a further source), best six, common names from the library, toxic and weed flags — E L S P
- [x] The identifier on the phone: Iris 9 on 320 px, averaged over up to five photos, best five at 3% — E L S (and Plenty Core's `plenty-ml`, checked against TensorFlow Lite) P
- [x] Progress maths: change in the time, on time, cm with one decimal, inches when imperial — E L S P
- [ ] Limits: the journal's newest 300 (progress outside it), 5 photos per identification and update, recent scans 40 — E L S

## Screens

- [x] Today (empty and first-time states) — S P
- [x] Plants (grid, chips, sort, +) — S P
- [x] Scan (two cards, Use a photo, Scan a pot label, Recent scans) — S P
- [x] Tools — S P
- [x] Switch to (homes) — Plenty Core's `ModePicker` with a second line and the row under it · S P
- [x] A plant (every section) — S P
- [x] Add a plant (Identify or Add by name, the care library search, "Add as typed") — S P
- [x] Identify (photos and parts, results, no match) — S P
- [x] Diagnose (questions, results, follow-up) — S P
- [x] Light meter — Plenty Core's light sensor · S P
- [x] Water calculator — E (0.20.4's maths, part 3) · S P
- [x] Repot checker — E (0.20.4's maths, part 3) · S P
- [x] Pet and kid safety — S P
- [x] Queensland weeds — E (data) · S P
- [x] Pest guide — E (data) · S P
- [x] Soil sensors — S P
- [x] Away mode (with the sitter note) — S P
- [x] Pot labels (15 to an A4) — Plenty Core's `plenty_pdf::sheet` · S P
- [ ] Label scan — S
- [x] Propagation — S P
- [x] Veggie calendar — E (data) · S P
- [x] Supplies — S P
- [x] Care guides and the care library — E (data) · S P
- [x] Homes and spots — S P
- [x] Wishlist — S P
- [x] Every form in §6.3 (plant, home, spot, supply), one pinned Save — S P
- [x] Progress update — S P
- [x] Compare photos — S P
- [x] Progress report (and its PDF) — S P
- [x] First open — S P
- [x] Settings and every page in §7 — S P
- [x] Recycle bin (plants, homes, progress updates) — E L S P
- [ ] The widget — S

## Features (the website listing)

- [x] Identify: up to five photos, the built-in identifier offline, Pl@ntNet with a free key, the server, added sources; toxic plants and Queensland weeds flagged — E L S P
- [ ] Diagnose: a whole-plant photo and up to three close-ups, questions filled in, ranked causes, natural fixes first, check again in a week — E L S
- [ ] Today: water, feed, mist, turn across homes; rain skips, hot-day watering, seasons; snooze, skip, tick off — E L S
- [x] More than one home, each with its town, weather and climate, and spots with their light — E L S P
- [x] Plant pages: care schedule, spot and light, pet safety, photo journal and timeline, care notes, family tree — E L S P
- [x] Tools: every one in §5.4 — E L S P
- [ ] Your sources: on-phone on, online off; switch, reorder and add your own per area — E L S
- [ ] AI if you want it: off; your key, your own model, or your Plenty Connect server — E L S
- [ ] Household sharing on Plenty Connect, with who did what — E (records) · L S
- [ ] Share with someone: Plenty Connect, a phone nearby by QR (journal and photos), or as words — E L S
- [ ] Sync with another device and through a folder — E (records) · L S
- [x] Wishlist; statuses Growing, Propagating, Wishlist, Gone; supplies — E · L S P
- [ ] Your data, Backups, Transfer between devices, the recycle bin — E L S
- [ ] Units, temperature and dates by Format and region — E · L S
- [x] **New:** Switch to (homes) · widget, shortcuts, tile · reminder buttons · forms as full screens · CSV export (E) · progress updates with photos and measurements (E) · progress chart (Plenty Core's `LineChart`) · photos over time and Compare · Progress update reminder (E) · Progress report PDF (E numbers, Plenty Core's `sheet`) — E L S P

## Permissions and notifications

- [ ] Internet; notifications; receive boot completed (and exact alarms for the reminder); the camera (label scan, Transfer's code); Wi-Fi for Sync with another device. Nothing else — S (manifest)
- [x] The daily care reminder (channel `plants_care`) with All done and Snooze till tomorrow — E L S P
