20261215 · Plenty Plants Rust outline · 1.0.0

# Plenty Plants in Rust: the outline

**For:** Declan. **From:** the build session, 15 December 2026. **Built from:** `Handovers/20261214 Plenty Plants design handover 1.0.0.md` and its 17 pictures, the Standard 3.2.0, the layout sheet 2.2.0, the family review answers 1.0.0, today's app (0.20.4, `main` f193247), and the released Rust apps (Plenty Budget 0.21.0 is the closest shape; Plenty Notes and Plenty Recipes are the newest). Declan said to keep flowing when the earlier answers cover it, so work started straight after this was written, on the family's earlier answers. What truly works differently and couldn't be decided is under "Held" in the repo's `docs/STATUS.md`, with the answer that was built.

## What gets built

Plenty Plants **0.21.0 (beta)**: everything 0.20.4 does, on Plenty Core, with every fix in handover §4 (the home's name with ⏷ as the title and a Switch to picker, Plenty Core's tab pill and chips, plain weather and Scan cards, one-screen first open, Plenty Core's Settings, bin, Make it yours and About, the family's words, buttons that say what they do, plain Diagnose cards, accent text at 4.5:1), then the extras Declan asked for in the rewrite release itself (§6): the Today's care widget, shortcuts and Quick Settings tile; All done and Snooze till tomorrow on the daily reminder; forms as full screens with one pinned Save; Plants and Care journal as CSV; and progress tracking (updates with photos and measurements, the chart, photos over time and Compare, the progress reminder, the Progress report PDF).

The same app ID (`org.plentysoftware.plants`), key, icon, colours (#2D6A45, accent #B04F2C), data, and Plenty Connect collections (`planthomes`, `plants`; one new plant field, `progress`, that 0.20.4 phones leave alone). Version 0.21.0 (family answer 73); `VERSION_CODE` 7 (0.20.4 is 6), one APK per processor (71, 72, 73).

## The crates

| Crate | Where | What |
|---|---|---|
| `plants` (the engine) | `crates/plants` | Homes, spots, plants, supplies and recent scans in 0.20.4's shapes (unknown fields kept); light bands and the climate guess; units by Format; the care schedule (seasons by climate, rain skips, hot days, soil sensors, snooze, skip, away; the progress reminder); the journal's newest 300; progress updates, their maths and the report's numbers; identification answers combined from every source in order, with toxic and weed flags; the care library and the tools' data (our own JSON, carried across as it is); Plenty Connect's and other-device sync's records; the recycle bin's kinds; the app's own zip, Send once (`PLENTYPLANTS1:`) and CSV; pot labels; settings and their rules; the takeover of 0.20.4's files. 0.20.4's tests (`ModelTest`, `Plants020Test`, `Plants0201Test`) are Rust tests with the same inputs and answers. No screens, no phone calls. **Done in part 1: 77 tests.** |
| `plants-logic` | `crates/logic` | What's kept (Plenty Core's store), the takeover into it, the changes people make (with the bin), the `Phone` trait with a fake; then Plenty Connect's round with photos, Home Assistant sensors, weather, other-device and folder sync, Your data, Backups, the reminder, Diagnose, the widget and shortcuts, the PDFs. |
| `app` | `crates/app` | Slint screens on `plenty-ui` (part 2). |
| `android/` | | The shell's manifest with 0.20.4's component names, channel (`plants_care`) and shortcut ids (`identify`, `diagnose`, `today`), the identifier's model fetched into the assets, one APK per processor (part 2). |

**Plenty Core pieces first** (branch `plants-core` from 0.18.0, in `~/plenty/plenty-core-plants`; not merged, not released), only what 0.18.0 lacks and `recipes-core` (0.19.0) doesn't add:

1. **`plenty-ml`** (new crate): small picture models on the phone with `rten` (already in every app that reads text), the model pinned by SHA-256, each model's own framing with Pillow's filters matched byte for byte, several photos averaged. Shared with Plenty Camera later (the family review's "ML in Core").
2. **Readings over time** (`chart::over_time`, `LineChart`): the progress chart, fitted to the width, spoken as every reading.
3. **Switch to with homes**: a second line on each tile ("Bohle Plains · 5 plants") and a row under the tiles (Homes and spots ›).
4. **Pages laid out by hand** (`plenty_pdf::sheet`): pot labels (15 to an A4 with QR codes) and the Progress report (photos side by side, a chart beside a table).
5. **The light sensor** (the shell's `sensor`, `PlentySensor`) for the light meter.

Already in Plenty Core and used as they are: the pinned Save with "Save your changes?" (`FormScreen` `ask-saves`), the chooser screen, top-bar chips, selecting, reminders with buttons, widgets with a done button on each row (To Do's), the tile and shortcuts, the phone's camera app and several photos at once (`Pick::Photo`, `Pick::OpenMany`), pictures upright and smaller (`picture`), files by hash, the phone and folder sync runner, Backups, the bin, first open (`whole-icon`), Make it yours with Widgets, the safe page fetch, CSV's formula guard, PDFs and printing. From `recipes-core` (0.19.0), not built again: the pencil for Edit, the + menu above the button (`PlentyMenu` `at-action`, for Add a plant's two choices). Part 2 merges `origin/main` once 0.19.0 is out.

**Other people's crates** (each `cargo deny`-checked in Build, credited in About and the README):

| Job | Crate | Licence | Note |
|---|---|---|---|
| Running the identifier | `rten` 0.28 (Plenty Core's `plenty-ml`) | MIT or Apache-2.0 | Pure Rust; the same runtime as the text reader. `tract-tflite` isn't used: a second runtime for one model |
| The identifier itself | Iris 9 by Bruno Paiva | CC BY 4.0 | Model files, not code; 0.20.4's very file, converted once (below) |
| Dates, seasons, days | `jiff` | MIT or Unlicense | The family's |
| JSON | `serde_json` | MIT or Apache-2.0 | |
| Zip (export, Send once) | `zip`, `flate2` (pure-Rust deflate) | MIT; MIT or Apache-2.0 | As Plenty Core |
| Photo hashes, Send once | `sha2`, `base64` | MIT or Apache-2.0 | As Plenty Core |
| Photos (upright, smaller, JPEG) | `image` (Plenty Core's `picture`) | MIT or Apache-2.0 | |
| PDFs (labels, the report) | `pdf-writer` (Plenty Core's `plenty-pdf`) | MIT or Apache-2.0 | Core's choice for the family (the handover named `printpdf`) |
| QR codes on labels | `qrcode` (Plenty Core's) | MIT or Apache-2.0 | |
| CSV | Plenty Core's `csv` helper | | The family's formula guard; no `csv` crate needed |
| HTTP | Plenty Core's (`ureq` + `rustls`) | | Pl@ntNet, Plant.id, Open-Meteo, Wikipedia, GBIF, AI, the server |
| Care, Diagnose, schedule, progress, the chart's maths | our own code | | |

Nothing wraps C or C++.

## The hard parts, honestly

**Identification.** 0.20.4 runs Iris 9 (Bruno Paiva, CC BY 4.0, `huggingface.co/brunopaiva15/iris`): a MobileNetV3-Large classifier for 1,569 species, a 9 MB TensorFlow Lite file with float16 weights (`plants.tflite`, SHA-256 `a919ae6a…6caa3`, committed into today's app by its model workflow), run by TensorFlow Lite with 4 threads on a 320 × 320 photo, averaged over up to five photos, its best five at 3% or more. The rewrite keeps the very same file. `rten` loads ONNX, so the build converts it: `tools/iris-model.sh` fetches the three files at Hugging Face revision `0d5bd21` (each checked by SHA-256) and turns the TensorFlow Lite file into ONNX with our own small converter (`tools/iris-onnx.py`, for the nine kinds of step the model uses). `tf2onnx` was tried first: its file came out different on every run (its graph changed shape), so it couldn't be pinned; ours gives the same bytes every time, on GitHub's computer and on the laptop, keeps the float16 weights exactly (about 9 MB, as today) and stops on anything it doesn't know rather than guessing. The result is pinned by its SHA-256 (`03ad1bdd…4b17`, 8,956,985 bytes) in the script and the engine, and `plenty-ml` checks it again before using it; nothing is committed, the APK carries it. The model check (`model.yml`, run 49496954239) ran `plenty-ml` beside TensorFlow Lite on eight plant photos from Wikimedia Commons and three made-up inputs: **the same top five on all 11, scores the same to five millionths, the framing byte for byte the same as Pillow's on all 8, and the same top one from the JPEG as the phone will read it on all 8.** It took about 0.17 s a photo on the laptop and 0.46 s on GitHub's computer; the Pixel 9a is measured in part 3 (aim: under a second a photo).

**Will it be as good as today's?** Yes, and probably a little better. The model and its answers are the same. One honest difference: the model's author publishes the exact framing it was trained and measured with (the centred square, area-averaged down to 448, then a bilinear resize to 366, the middle 320, with Pillow's filters, and warns that other filters "show in the top-1"). 0.20.4 skipped the area-averaging step (it scaled a photo of up to 1,600 px straight down with Android's bilinear filter), so on some photos the rewrite's scores will differ a little from 0.20.4's: usually the same plant at the top, a few points apart. People may notice. The other sources (Pl@ntNet, Plant.id, the server) are asked and combined exactly as today. Not built, held as an idea: the model's author has since published **Iris 10** (a second network fused with Iris 9: 86.5% of indoor photos right against Iris 9's 81.2%; 28 MB more in the app).

**Watering and care reminders.** The schedule is 0.20.4's arithmetic exactly (its tests are vectors): a plant's own days are its warm-season numbers; Follow the seasons stretches watering in the cool season by its library entry (or half again; the tropics' dry season at most 1.3 times) and stops feeding outside the growing season (not in the tropics); Follow the weather skips an outdoor plant's watering when rain fallen yesterday or due today reaches the setting (6 mm), and brings it forward a day from the hot-day setting (33°); a soil sensor below its "dry below" makes water due now and otherwise decides alone; Snooze moves one task; Skip this time moves it on; Away mode pauses the reminder, not the schedule. The daily reminder is one notification at 7 am (or the person's time) on Plenty Core's reminders, set again after a restart; just before it shows, the app fetches each home's weather (only when Open-Meteo is on) and the sensors (through Plenty Connect), as 0.20.4 did. New: All done (logs every task in it as you, moves each schedule on, syncs soon) and Snooze till tomorrow. The widget's done buttons do the same as Today's tick. **Honest limit:** if the phone is offline at reminder time, rain can't skip a watering that morning (as today).

**The care journal with photos.** 0.20.4 keeps photos as files with random names (`files/photos/<uuid>.jpg`, at most 1,600 px) named in a plant's `photos` and its journal entries. The rewrite keeps every name and every file where it is (linked, not copied), takes over both photo-hash files so nothing is uploaded again, and keeps the newest 300 journal entries. Progress updates are kept whole outside that 300, in the new `progress` field; each progress photo also goes on the plant's `photos` list so a 0.20.4 phone downloads and shows it, and the journal shows progress entries from `progress` (nothing new is written to `log`, which a 0.20.4 phone rewrites). Photos over 8 MB are streamed; a photo from the server or a file is refused over 30 MB, as today.

**Sharing plants with the household.** Plenty Connect's records are 0.20.4's exactly: a record never holds what only one phone knows (its server copy, who it's shared with, view only) or its own id; photos go as file hashes; a plant names its home and parent by record id; a plant from the server gets the same steady local id as on 0.20.4 (`s` and 22 letters of a SHA-256), so pot labels printed on any phone still open it. Who did what stays ("by Sarah"); someone else's plants are view only unless shared to edit; Share with someone (household or people, can edit or view only), Send to a phone nearby by QR (with journal and photos, 30 MB of photos, read both ways with 0.20.4) and as words stay. A **mixed household** works: a record from a 0.20.4 phone has no `progress`, and the rewrite then leaves its own progress alone (tested); the server keeps fields an app leaves out. Part 2's household check runs a 0.20.4 phone and the new app on one account (handover §14).

**The takeover.** `files/plants.json`, the photos, both hash files, the waiting server deletes, the three settings files (keys stay sealed on this phone and never go into a settings file, Transfer, an export or the server), the sensor and weather caches, and the shared bin's `plant` and `plant_home` entries. Each is read once and checked; the old files are only read, never changed. Online sources and AI keep what the person chose; an install that 0.20.4 never gave its new defaults keeps its online sources on, as 0.20.4 would have.

## Order

1. This outline; branch `rust`; Build for the engine; the identifier's model check. **Part 1, done.**
2. The engine with 0.20.4's tests as vectors and the handover's examples. **Part 1, done (77 tests).**
3. Plenty Core pieces on `plants-core`, with tests, the sample's Plants pieces screen and docs (not merged, not released). **Part 1, done.**
4. `crates/logic`: what's kept, the takeover, the `Phone` trait with a fake. **Part 1, begun.**
5. Part 2: Diagnose's rules into the engine (0.20.4's causes, weights and words); the rest of `crates/logic`; `crates/app` (every screen of handover §5 and §7, then §6's extras); `android/`; Build and Release as Budget's, with the model fetched into the APK; merge Plenty Core 0.19.0 (Recipes' pieces) into `plants-core` once it's on `main`.
6. Part 3: the Pixel 9a (identification speed and answers on real plants, the light meter, the reminder and its buttons, the widget, the takeover from 0.20.4, a mixed household), fixes, Plenty Core released with Plants' pieces, then 0.21.0 (beta).

## How long

Part 1 (outline, engine, Core pieces, the model check, the start of the logic): a day. Part 2: about three days; Plants has more screens than any app so far (four tabs, a plant's eight sections, Identify, Diagnose, fifteen tools, the progress screens and the report, every Settings page). Part 3: about half a day, plus Declan's click-test.

## Decisions taken from the family's earlier answers (recorded in STATUS)

- 0.21.0 (answer 73); deleting a plant, home or progress update goes straight to the bin with Undo, no question (answer 36; the handover's "Delete this home?" dialog goes); Hide from screenshots on with the one-time question (answer 23); backups once a day keeping 7 (answer 20); "device" in pairing and Transfer words; Going online's switch per source (answer 27: Plants' own sources pages already are that); first open draws the whole icon; forms ask "Save your changes?"; shared words are Plenty Core's (`plenty_perm_camera`, `plenty_perm_notifications`, `plenty_bin`, `plenty_core_allow_notifications`, `plenty_core_back`).
- Records from Plenty Connect, other devices and imports keep fields this version doesn't know (Standard §9.2). Files are read the way 0.20.4 reads them (a number written as words still counts); they're written as JSON 0.20.4 reads, not byte for byte as Android's `JSONObject` lays them out, except where the bytes matter (Send once's prefix, photo names, label links, record field names, local ids).
- The import message says "Added 3 plants and 1 home" (0.20.4 said "1 homes").
- CSV keeps measurements and pots in cm (with the unit in each column's name), as Plants keeps them.
- The progress update reminder starts off for every plant, turned on per plant (the handover's suggestion; held for Declan's word, built as suggested).
