# Plenty Plants: the Rust rewrite's inventory

Everything 0.20.4 does, and the rewrite release's extras (handover §10), ticked as the new app does it. Marks:
**E** the engine (`crates/plants`) has its rules and tests; **L** the app logic (`crates/logic`); **S** on screen
(`crates/app`); **P** seen on the Pixel 9a. A tick goes in only when every mark is there.

## Data (handover §9)

- [ ] `files/plants.json` taken over into Plenty Core's store, every field kept — E L
- [ ] Photos kept by name in `files/photos` — E L
- [ ] Both photo-hash files, so nothing is uploaded again — E L
- [ ] Server deletes waiting — E L
- [ ] A broken `plants.json` left where it is — E L
- [ ] Settings (`plenty_plants`, `plenty_plants_sources`) through the settings rules; `home` this phone's own — E L
- [ ] Keys and added sources sealed on this phone (`plenty_plants_keys`), never travelling — E L
- [ ] Sensor and weather caches carried across — (part 2)
- [ ] The shared bin's `plant` and `plant_home`, with the day they went in — E L
- [ ] Source ids, task keys, log kinds, statuses, light and climate keys exactly — E
- [ ] Pot labels `plentyplants:plant?id=…&r=…` still open their plant — E
- [ ] Send to a phone nearby `PLENTYPLANTS1:` both ways with 0.20.4, 30 MB of photos — E
- [ ] `plenty_tab` extra (`today`, `plants`, `scan`, `tools`) — (part 2)
- [ ] Progress in a new plant field, `progress`; a 0.20.4 record leaves it alone; photos also on `photos` — E
- [ ] The app's own zip both ways, limits (50 MB JSON, 30 MB a photo), "That isn't a Plenty Plants file", "Added 3 plants and 1 home" — E
- [ ] Settings file rules (`sort`, `who_sees`, `my_name` 60, `order_<area>` 2,000 of `A-Za-z0-9,_-`, `ai_kind`, `ai_model` 120; online sources, AI and Who sees only ever more private) — E

## Rules (handover §8)

- [ ] Care schedule: each task's days, from the library or by hand — E
- [ ] Follow the seasons by climate (cool season stretch, tropics at most 1.3, feeding stops) — E
- [ ] Follow the weather: rain skip (yesterday or today), hot day a day early — E
- [ ] Soil sensor below `dryBelow` (25%) makes water due; otherwise decides alone — E
- [ ] Snooze (1, 2, 3, 7 days), Skip this time, Away mode pausing the reminder — E
- [ ] Light bands and foot-candles — E
- [ ] Climate guess from latitude — E
- [ ] Diagnose: the same causes, weights and words; Likely / Possible / Normal / Rule out; four summaries — (part 2)
- [ ] Identify: sources in order, combined (best + 0.15 a further source), best six, common names from the library, toxic and weed flags — E
- [ ] The identifier on the phone: Iris 9 on 320 px, averaged over up to five photos, best five at 3% — E (and Plenty Core's `plenty-ml`, checked against TensorFlow Lite)
- [ ] Progress maths: change in the time, on time, cm with one decimal, inches when imperial — E
- [ ] Limits: the journal's newest 300 (progress outside it), 5 photos per identification and update, recent scans 40 — E

## Screens

- [ ] Today (empty and first-time states)
- [ ] Plants (grid, chips, sort, +)
- [ ] Scan (two cards, Use a photo, Scan a pot label, Recent scans)
- [ ] Tools
- [ ] Switch to (homes) — Plenty Core's `ModePicker` with a second line and the row under it
- [ ] A plant (every section)
- [ ] Add a plant (Identify or Add by name, the care library search, "Add as typed")
- [ ] Identify (photos and parts, results, no match)
- [ ] Diagnose (questions, results, follow-up)
- [ ] Light meter — Plenty Core's light sensor
- [ ] Water calculator
- [ ] Repot checker
- [ ] Pet and kid safety
- [ ] Queensland weeds — E (data)
- [ ] Pest guide — E (data)
- [ ] Soil sensors
- [ ] Away mode (with the sitter note)
- [ ] Pot labels (15 to an A4) — Plenty Core's `plenty_pdf::sheet`
- [ ] Label scan
- [ ] Propagation
- [ ] Veggie calendar — E (data)
- [ ] Supplies
- [ ] Care guides and the care library — E (data)
- [ ] Homes and spots
- [ ] Wishlist
- [ ] Every form in §6.3 (plant, home, spot, supply), one pinned Save
- [ ] Progress update
- [ ] Compare photos
- [ ] Progress report (and its PDF)
- [ ] First open
- [ ] Settings and every page in §7
- [ ] Recycle bin (plants, homes, progress updates) — E L
- [ ] The widget

## Features (the website listing)

- [ ] Identify: up to five photos, the built-in identifier offline, Pl@ntNet with a free key, the server, added sources; toxic plants and Queensland weeds flagged
- [ ] Diagnose: a whole-plant photo and up to three close-ups, questions filled in, ranked causes, natural fixes first, check again in a week
- [ ] Today: water, feed, mist, turn across homes; rain skips, hot-day watering, seasons; snooze, skip, tick off
- [ ] More than one home, each with its town, weather and climate, and spots with their light
- [ ] Plant pages: care schedule, spot and light, pet safety, photo journal and timeline, care notes, family tree
- [ ] Tools: every one in §5.4
- [ ] Your sources: on-phone on, online off; switch, reorder and add your own per area
- [ ] AI if you want it: off; your key, your own model, or your Plenty Connect server
- [ ] Household sharing on Plenty Connect, with who did what — E (records)
- [ ] Share with someone: Plenty Connect, a phone nearby by QR (journal and photos), or as words
- [ ] Sync with another device and through a folder — E (records)
- [ ] Wishlist; statuses Growing, Propagating, Wishlist, Gone; supplies — E
- [ ] Your data, Backups, Transfer between devices, the recycle bin
- [ ] Units, temperature and dates by Format and region — E
- [ ] **New:** Switch to (homes) · widget, shortcuts, tile · reminder buttons · forms as full screens · CSV export (E) · progress updates with photos and measurements (E) · progress chart (Plenty Core's `LineChart`) · photos over time and Compare · Progress update reminder (E) · Progress report PDF (E numbers, Plenty Core's `sheet`)

## Permissions and notifications

- [ ] Internet; notifications; receive boot completed; the camera (label scan, Move's code). Nothing else.
- [ ] The daily care reminder (channel `plants_care`) with All done and Snooze till tomorrow — E (words)
