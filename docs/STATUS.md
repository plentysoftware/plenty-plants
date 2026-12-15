# Plenty Plants: status

## Version

Released: **0.20.4 (beta)**, Kotlin, on `main`. On `rust`: **0.21.0 (beta), rewritten in Rust** on Plenty Core (submodule on `plants-core` 0402cba: 0.19.0 with Plants' pieces), VERSION_CODE 7 (APKs 71, 72, 73). Not released: part 3 (the Pixel 9a) comes first.

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the engine (`crates/plants`), Plenty Core's pieces on `plants-core` (`plenty-ml`, `chart::over_time`/`LineChart`, Switch to with homes, `plenty_pdf::sheet`, the light sensor), the identifier's model check, `crates/logic` begun.
- **Part 2 (15 Dec, done):** Diagnose's rules and the weather in the engine (88 tests); `crates/logic` finished (24 tests: changes, views, sources and keys, Identify and Diagnose, weather and sensors, the reminder with All done and Snooze till tomorrow, Plenty Connect's round with photos, other-device and folder sync, Your data, Backups, the settings file, pot labels and the Progress report, Settings pages, the widget, shortcuts and tile); `crates/app` (every screen of handover §5, §6 and §7); `android/` (0.20.4's app id, signing, `MainActivity`, `SettingsEntry`, `ReminderReceiver`, channel `plants_care`, `CareWidget`, `IdentifyTile`, shortcuts `identify`, `diagnose`, `today`); Build with Iris 9 in the APK's assets, Release.
- **Part 3:** the Pixel 9a (what to check first below), fixes, `screens.yml` and `household.yml` moved to the Rust app (they still build the Kotlin app: move them before `main` gets 0.21.0), the + menu above the button (0.19.0's `PlentyMenu` `at-action`, merged but not used yet), Plenty Core released with Plants' pieces, then 0.21.0.
- **Check first on the Pixel:** the takeover from 0.20.4 (plants, photos, keys, the bin); Identify on real plants and its speed; the reminder at its time and its two buttons; the widget's done buttons; the light meter; a form's Save your changes?; Back from every screen; a mixed household with a 0.20.4 phone.

## Decisions made for Declan

- Part 1's stand (0.21.0, `rten` and our own converter, Pillow's framing, deletes to the bin with no question, files read as 0.20.4 reads them, photos kept where they are, `progress` on plants, online sources kept on for old installs, "1 home", PDFs on Plenty Core's `pdf-writer`).
- 15 Dec: **a home with no town yet follows southern seasons** (0.20.4 read its 0° as the north, so it stretched watering in an Australian summer). People may notice: such a home waters on its plain numbers in December.
- 15 Dec: **the daily reminder is planned ahead** (Plenty Core's reminders) with what's due, and planned again after every change, sync and the 6-hourly weather fetch; the shell shows it even when Plants is closed. All done logs as you; Snooze till tomorrow puts each task off a day.
- 15 Dec: **web requests don't follow redirects** (Plenty Core's network piece never follows one): a moved address says so. 0.20.4 followed up to three checked ones.
- 15 Dec: **keys and added sources live in Plenty Core's secret store** (`plants_<name>`); the takeover seals 0.20.4's there.
- 15 Dec: **Add a plant is a menu from +** (Identify a plant, Add by name) for now; Edit uses Plenty Core 0.19.0's pencil (merged into `plants-core`).
- 15 Dec: **Add the Quick Settings tile says how** (pull down, pencil, drag): the shell can't ask Android to add one.
- 15 Dec: **your own homes and plants from an old phone come down from Plenty Connect as server records** (yours, editable), not made again as this phone's own (0.20.4's restore).
- 15 Dec: **Share with someone offers the household (edit or view) or only you**, plus Send to a phone nearby and as words; picking single people is for part 3 (Plenty Core's share sheet).

## Held (waiting for Declan's go)

- **The progress update reminder's default:** off for every plant, turned on per plant (handover §15). Built as suggested.
- **A home's progress report** (more than one plant): not built (later unless Declan wants it now).
- **Iris 10** (an idea): 86.5% of indoor photos right against Iris 9's 81.2%, 28 MB more. Suggested: Iris 9 for 0.21.0, try Iris 10 after. Not built.

## For the Plenty Core chat

- `plants-core` (0.19.0 merged in at 0402cba; the sample's Plants pieces moved to screens 25 and 26; not released): `plenty-ml`, `chart::over_time` and `LineChart`, `PickerTile.detail` and `ModePicker`'s footer row, `plenty_pdf::sheet`, the shell's `sensor`. Release after `recipes-core` (0.19.0). Asked for: a way to ask Android to add a Quick Settings tile; redirects followed (checked) in the network piece.

## For the Plenty Connect chat

- Handover §12.2 stands: the title exception, the extras exception, the AI exception, `progress` on plant records (confirm the server keeps fields an app leaves out and that `too-big` leaves room), and the 0.21.0 listing words at release.
