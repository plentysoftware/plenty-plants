# Plenty Plants: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. On `rust`: **0.21.0 (beta), rewritten in Rust** on Plenty Core (submodule on branch `plants-core` c9c12fb, from 0.18.0), VERSION_CODE 7 (APKs 71, 72, 73). Not released: parts 2 and 3 come first.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline (`docs/20261215 Plenty Plants Rust outline 1.0.0.md`), the workspace, Build for the engine (green), the identifier's model check (`model.yml`, green), the engine (`crates/plants`, 77 tests, 0.20.4's tests as vectors), Plenty Core's pieces on `plants-core` (`plenty-ml`, `chart::over_time`/`LineChart`, Switch to with homes, `plenty_pdf::sheet`, the light sensor; Check green), `crates/logic` begun (what's kept, the takeover, the Phone trait with a fake; 7 tests). Work went ahead on the family's earlier answers (Declan: keep flowing when they cover it).
- **Part 2:** Diagnose's rules into the engine; the rest of `crates/logic` (Plenty Connect's round with photos, sensors, weather, other-device and folder sync, Your data, Backups, the reminder and its buttons, the widget, shortcuts, tile, PDFs); `crates/app` (every screen of handover §5 and §7, then §6); `android/` (0.20.4's component names, channel `plants_care`, shortcut ids); Build with the model in the APK, Release; merge Plenty Core 0.19.0 (Recipes' pieces) into `plants-core`; the README's help for the new things.
- **Part 3:** the Pixel 9a, fixes, Plenty Core released with Plants' pieces, then 0.21.0.

## Identification

Iris 9 (0.20.4's very file) runs on Plenty Core's `plenty-ml` (`rten`). The build fetches it at Hugging Face revision 0d5bd21 (SHA-256 checked) and converts it with our own converter (`tools/iris-onnx.py`, the same bytes every time, pinned `03ad1bdd…4b17`, 8,956,985 bytes). The model check (run 49496954239) compares it with TensorFlow Lite: the same top five on all 11 inputs, scores the same to five millionths, framing byte for byte Pillow's. About 0.17 s a photo on the laptop, 0.46 s on GitHub's computer; the Pixel 9a is part 3's.

## Decisions made for Declan

- 15 Dec: **0.21.0 and VERSION_CODE 7** (family answer 73; one APK per processor, 71 to 73).
- 15 Dec: **the identifier runs on `rten`, from an ONNX copy our own converter makes** (`tools/iris-onnx.py`), pinned by SHA-256 and never committed. Reason: `rten` is already in every app that reads text; `tract-tflite` would be a second runtime; `tf2onnx` gave a different file each run, so it couldn't be pinned.
- 15 Dec: **photos are framed the way the model's author trained it** (Pillow's area average to 448, bilinear to 366, the middle 320), matched byte for byte. 0.20.4 skipped the area average. People may notice: on some photos the scores differ a little from 0.20.4's (usually the same plant at the top).
- 15 Dec: **deleting a plant, a home or a progress update goes straight to the bin, no question** (family answer 36). People may notice: the "Delete this home?" dialog the handover describes is gone; Undo and the bin bring it back (a home with its plants).
- 15 Dec: **files are read the way 0.20.4 reads them** (a number written as words still counts, unknown fields kept) and written as JSON 0.20.4 reads, not byte for byte as Android's `JSONObject` lays them out (0.20.4 only parses them). Exact where it matters: Send once's prefix, photo names, label links, record fields, local ids.
- 15 Dec: **photos stay in 0.20.4's `files/photos` under their names** (linked, not copied); the store holds the records. Both photo-hash files come across, so nothing is uploaded again.
- 15 Dec: **progress updates live in a new plant field, `progress`** (handover §9.3); a record without it (a 0.20.4 phone wrote it) leaves this phone's progress alone; every progress photo also goes on the plant's `photos`.
- 15 Dec: **an install 0.20.4 never gave its new source defaults keeps its online sources on** (as 0.20.4 would have on its next start); keys move out of the sources file if 0.20.4 never moved them.
- 15 Dec: the import message says "Added 3 plants and 1 home" (0.20.4 said "1 homes"); CSV keeps measurements and pots in cm, the unit in each column's name.
- 15 Dec: **PDFs use Plenty Core's `pdf-writer`** (`plenty_pdf::sheet` for labels and the report), not `printpdf` as the handover suggested: Core's one writer for the family. Letters outside Western European print as `?` (as Warranty's and Notes' PDFs).

## Held (waiting for Declan's go)

- **The progress update reminder's default:** off for every plant, turned on per plant (handover §15's suggestion; it's new, so no earlier answer covers it). Built as suggested.
- **A home's progress report** (more than one plant): not built (handover §15: later unless Declan wants it now).
- **Iris 10** (an idea): the model's author has published a second network fused with Iris 9 (86.5% of indoor photos right against Iris 9's 81.2%), 28 MB more in the app. Suggested: stay with Iris 9 for 0.21.0 (the same answers as today), try Iris 10 after release. Not built.

## For the Plenty Core chat

- `plants-core` (not merged, not released): `plenty-ml`, `chart::over_time` and `LineChart`, `PickerTile.detail` and `ModePicker`'s footer row, `plenty_pdf::sheet`, the shell's `sensor`. Calculator adds `detail: "".into()` to its `PickerTile`s when it moves up. Release after `recipes-core` (0.19.0).

## For the Plenty Connect chat

- Handover §12.2 stands: the title exception, the extras exception, the AI exception, `progress` on plant records (confirm the server keeps fields an app leaves out and that `too-big` leaves room), and the 0.21.0 listing words at release.
