20261214 · Plenty Plants design handover · 1.0.0

# Plenty Plants: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Plants again in Rust on Plenty Core. **From:** the Plenty Plants design chat, 14 December 2026, after reading the repo (`main` at 0.20.4, `4d44644`, and the screenshots and tour on `ci-results`), the shared code (`plenty-apps` 3c7eaa8), Plenty Core (`main`, 0.10.3, and its real screens in Plenty Calculator 0.21.x), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Calculator design handover 1.0.0, Plenty Core look changes 1.2.0, the app's card and its logo. **Replaces:** `20261212 Plenty Plants rewrite handover 1.2.0.md`; move that one to `9-Old/`.

Plants is turn 6 of 14. Calculator set the pattern; where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. New in the rewrite release
7. Settings
8. The rules the engine must keep
9. Data: what's kept, the takeover, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates, how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it or any other project's code. The care library, pest guide, weeds, veggie calendar and care guides (`app/src/main/assets/*.json`) are our own data, not code: carry them across as they are. The Iris model files are kept (§2).
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** in `4-Apps/Plants/Designs/` (list in §16), true black theme, drawn to the layout sheet. Where a screen has no picture, today's app is the design, as §5 describes, with every fix in §4 applied. Today's screenshots: `ci-results` › `screens/shots/` (212, true black from 166) and `tour/shots/` (63: tools, Diagnose, sources).

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **The main title is the home's name with ⏷**, which opens a full-screen "Switch to" picker of homes. The house icon goes | Today's title already shows the home's name; this matches Weather's place-name title and Calculator's switcher, and drops an extra icon. An exception to the tab-name rule, as Weather has |
| **The layout sheet wins over today's `plenty-ui`** in six places (§12.1): the bottom bar's pill, chosen chips on the top bar, section labels, the header card's icon, values in one quiet colour, and accent text at 4.5:1 | Declan: it must look like the Standard. Plenty Core changes first; Calculator (and any app already on Core) moves up to the new version |
| **Keep the Iris model** (Bruno Paiva, CC BY 4.0), run by a Rust crate | Model files, not code. Same 1,569 plants, same answers; still credited |
| **Extras in the rewrite release itself** (the exception Calculator, To Do, Weather and Warranty have): a "Today's care" widget with shortcuts and a Quick Settings tile; buttons on the daily reminder; forms as full screens with one pinned Save; CSV export; and **progress tracking** (§6.5): progress updates with photos and measurements, a progress chart, photos over time, a progress reminder and a **Progress report** PDF | Declan's call. Build and check everything 0.20.4 does first, then add these. The release note says both |
| **The outline go covers the crates** in §11 once they're tested on the Pixel 9a | Standard §17 "Our own code" |
| Standing from before | Modelled on PictureThis; more than one home, each with its own climate; Today / Plants / Scan / Tools, Scan offers Identify or Diagnose; every online source and AI off to start with, each switchable, people can add their own; icon: a sprout in a pot |

## 3. The app: what stays the same

- **Name:** Plenty Plants · home screen "Plants"
- **App ID:** `org.plentysoftware.plants` (debug `.debug`), the family release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #2D6A45 · accent #B04F2C. On the true black page the accent's text form must reach 4.5:1 (about #C97B5E; `plenty-ui` works it out, §12.1). **Icon:** `Designs/Plenty Plants.svg` unchanged; keep the themed one-colour icon (`ic_launcher_monochrome`).
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` goes up.
- **Bottom bar:** Today / Plants / Scan / Tools, with Plants' own icons (`res/drawable/pl_ic_today`, `pl_ic_plants`, `pl_ic_scan`, `pl_ic_tools`). Convert every `pl_ic_*` with Plenty Core's `tools/icons/convert.py --from app/src/main/res/drawable pl_ic_ <app icons folder>`: they're our own drawings.
- **Plenty Connect:** collections `planthomes` and `plants`, the same records (one new field, §9.3). Phone-to-phone and folder sync as today.
- **Internet:** only the sources a person turns on, each https (plain http only to their own network), through Plenty Core's network piece with today's `Net` rules (redirects checked, the `PlentyPlants (+https://github.com/plentysoftware/plenty-plants)` agent): Pl@ntNet (`my-api.plantnet.org` or their own server), Plant.id (`plant.id`, a key they add), Open-Meteo (`api.open-meteo.com`, `geocoding-api.open-meteo.com`, or their own server), Wikipedia (`en.wikipedia.org`), GBIF (`api.gbif.org`), their Plenty Connect server, their own AI (OpenAI-style, `api.anthropic.com`, or Ollama/LM Studio at home). Links only: iNaturalist, ASPCA, Biosecurity Queensland.

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Today and Plants title | The home's name, "Plenty Plants" before a home exists, and a house icon to switch | "Home ⏷" (the home on show, or "All homes ⏷"): tap for Switch to (§5.6). No house icon. With no home yet the title is the tab's name ("Today", "Plants") |
| 2 | Bottom bar | The tab you're on has an accent pill (accent on a bar) | A lighter pill of the bar colour, white icon (layout sheet page 2). `plenty-ui` change (§12.1) |
| 3 | Filter chips in the top bar | Chosen chip filled in the accent | Chosen chip filled white with the bar colour's text; others outlined white (layout sheet pages 2, 3). `plenty-ui` |
| 4 | Today's weather card | Filled in the app colour | A normal card with the weather icon in the accent. The app colour is for bars and the icon only (Standard §5.1) |
| 5 | Scan tab | Identify is a big card in the app colour, Diagnose a big card in the accent | Two equal cards, each with an accent icon tile and › (picture). Use a photo and Scan a pot label stay as outlined buttons |
| 6 | First open | Four pages (welcome with "Free · Open source · No ads · No account", a long privacy page with "I agree, carry on", Bring in a backup, Join your household server), then a welcome card on Today with two buttons | **One screen** (layout sheet page 7, Plenty Core's `first_open::one_screen`): icon, "Plenty Plants", the promise (§5.7), **Start fresh**, **Bring in a backup**, **Join Plenty Connect**, "Read the privacy policy". "Use Plenty Connect?" first when another Plenty app has joined. Then Today's empty screen: "Add your home", one button (picture) |
| 7 | Settings main page | Big "⚙ Settings" title on the page, no header card, search under it, the app's label "Plants" in the accent, icons in filled accent tiles, Homes and spots without › | `plenty-ui`'s main page: top bar "Settings" with its search bar, the header card, line icons in the accent, small grey labels, › on rows that open a page (layout sheet page 4; picture) |
| 8 | Settings sub-pages | Top bar with only a back arrow; header card, then the search bar; header icon in an accent tile; accent section labels; values in the accent | Top bar with the page's name and search bar; header card under it with the icon in an app-colour tile; grey labels; values in one quiet colour (layout sheet page 5; pictures) |
| 9 | Recycle bin | Its own style with a bin icon in the bar | `plenty-ui`'s `RecycleBin`: header card, **Bring it back** on each item, **Empty bin** in red at the bottom behind a dialog |
| 10 | Make it yours | Light or dark: Follow phone; Style; True black switch; Use the Plenty Apps colours; Accent colour; Theme colour; Corners; Spacing; Names under the tabs | Plenty Core's `settings::make_it_yours`: **Widgets** at the top (now there's a widget, §6.1), Theme (Light / Dark / True black), App colour, Accent, Same colours in every Plenty app, Widget style; Style, Corners, Spacing kept; Names under the tabs (there's a bottom bar). On takeover keep what the person chose |
| 11 | About | Privacy third; Fossify, TensorFlow Lite and ZXing credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: Iris plant identifier by Bruno Paiva (CC BY 4.0), Pl@ntNet, Open-Meteo (CC BY 4.0), Wikipedia (CC BY-SA 4.0), GBIF (CC BY 4.0), iNaturalist (link), ASPCA plant list (link), Biosecurity Queensland (link), and each crate (§11). No Fossify, TensorFlow Lite or ZXing |
| 12 | Words | "Sync with your other phone", "Move to a new phone", "Bring in"; Send nearby says "(Move to a new phone › Receive)" | `plenty-ui`'s words (`words/core.json`): "Sync with another device", "Transfer between devices", "Bring in a copy". Plants' own lines that name those pages follow them |
| 13 | Dialogs | "Add a spot" and "Add a home" end in **OK** | Each main button says what it does ("Add"). Most of these become full screens anyway (§6.3) |
| 14 | Diagnose result | The verdict at the top in an accent-tinted card; Check again in a tinted card | Plain cards. The verdict keeps its words and icon (Likely, Possible, Normal, Rule out; Looks healthy … Needs attention), with colours that differ in lightness as well as hue (Standard §5.2) |
| 15 | Supplies list | "Running low" is an accent-filled pill on each row | The word "Running low" with an icon on the row; the switch lives in the supply's form (§6.3) |
| 16 | Accent text | The accent at 3:1 for values, section titles and late items | 4.5:1 for text (Standard §13); 3:1 stays fine for icons and borders. `plenty-ui` (§12.1) |
| 17 | AI write-ups | Bring your own AI, off to start with | Kept exactly (nothing is lost in a rewrite). Standard §10 says "No AI services": the Plenty Connect chat notes Plants' exception (§12.2) |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar on the four main screens; no light/dark toggle anywhere. Everything from `plenty-ui`. Nothing typed into the app. Lists under the bottom bar never hide their last row.

### 5.1 Today (`Designs/20261214 Plenty Plants Today.png`)

- **Top bar:** "Home ⏷" (Switch to) · cog. Search bar "Search your plants". Chips: **All spots** · each spot of the home on show (only when one home is shown).
- **Cards, in today's order:** Away mode ("Away until 22 December", "Reminders are paused. Tap to change or share a note for your plant sitter"), when away. The weather card (§4 #4): "26° and drizzle · top of 32°" and one line (rain skip, hot day, rain due or humidity), or "Weather is off" with today's words, or "Set where this home is…" when there's no town. Diagnose follow-ups that are due ("Check on Monstera", "Follow-up: too much water (root rot)": tap gives It's looking better / Diagnose it again).
- **Today's care** (label, with "4 to do · 0 done"): one card per task: thumbnail, plant name, "Water · Bedroom · **1 day late**" (late in the text accent and bold, so it reads without colour). **Snooze** (outlined, clock icon: For a day, For 2 days, For 3 days, For 7 days, Skip this time) and **done** (accent tick). Hold a card: Water anyway, Snooze, Skip this time. Then "Skipped for rain", "Done today" (with "by Sarah" on the household's), and "Next: Basil, Thursday" when all is done ("All done for today").
- **Empty:** "No plants yet" · "Add your first plant: take a photo to find out what it is, or type its name." · Identify a plant (main) · Add by name.
- **First time, no home** (`…Today first time.png`): title "Today", "Add your home", one line, **Add a home**.

### 5.2 Plants (`…Plants.png`)

- **Top bar:** "Home ⏷" · sort · cog. Search "Search your plants". Chips: **All (5)** · Needs care · Pet-safe · Toxic · Propagating · Wishlist.
- A two-column grid of tiles: the newest photo (or a plant drawing on a dark green tint), name, spot, one status line ("Needs care" in the text accent, "Water in 5 days", "Propagating", "Wishlist", "No home"); a "Toxic" tag. Household plants show whose they are.
- **Sort** (remembered, `sort`): Needs care first · Name · Recently added.
- **Main action:** + (Add a plant): Identify a plant ("Take a photo to find out what it is") · Add by name ("Search the care library or type any name").
- **Empty Wishlist:** "Your wishlist is empty. Identify a plant you like and add it to the wishlist." · **No match:** "Nothing here".

### 5.3 Scan (`…Scan.png`)

- **Top bar:** "Scan" · cog. Two cards: **Identify a plant** · "Take a photo and find out what it is"; **Diagnose a plant** · "Work out what's wrong and how to fix it". Buttons: **Use a photo** · **Scan a pot label**. **Recent scans:** a card per scan (kind icon, title, "Yesterday · 91% · Monstera deliciosa"); tap reopens; hold: Delete ("Delete this scan?"). Empty: "Your identifications and diagnoses show up here."
- **Identify** (as today, tour 047): one to five photos, each tagged Leaf, Flower, Fruit, Bark, Whole plant or Not sure ("It helps Pl@ntNet"); tips; "Sources: …"; the free Pl@ntNet key card while only the phone's identifier is on. **Best matches** with %, toxic and weed flags, Add to my plants · Add to wishlist · Ask the iNaturalist community. No match: today's words.
- **Diagnose** (tour 031–037): Which plant (or "A plant that isn't in my list"); Photos (whole plant, up to three close-ups); About it (Where it lives, Light, How often it's watered, Does the pot drain?), most filled in from the spot, journal and weather; What have you noticed? (the 24 symptoms as chips); Anything changed lately?; a note. Results: the summary (Looks healthy · Worth keeping an eye on · A bit stressed · Needs attention), **What it could be** ranked Likely / Possible / Normal / Rule out, each with why and **Natural fixes first** then stronger ones; AI summary when on; **What now?** Check in a week · Save to journal · Open plant · Start again; "Checked with Plant checker".

### 5.4 Tools (`…Tools.png`)

- **Top bar:** "Tools" · cog. Tiles, three to a row, under grey labels, as today:
  - **Measure:** Light meter · Water calculator · Repot checker
  - **Safety:** Pet and kid safety · Queensland weeds · Pest guide
  - **Around the home:** Soil sensors · Away mode · Pot labels · Propagation · Veggie calendar · Supplies
  - **Learn and plan:** Care guides · Homes and spots · Wishlist
- Each tool keeps today's screen, words and maths (tour 004–030): the light meter (20-second measure, the last-minute graph, Save to a spot, which of your plants suit it, the guide; no-sensor words), water calculator (pot size, kind of plant, light → amount and days, Use for a plant), repot checker (which plant, eight signs, verdict, next pot size, season advice, I've repotted it), pet and kid safety (who lives here, toxic plants, unsure ones, pet-safe plants to try, If something's been eaten with 13 11 26 and 000), Queensland weeds (restricted and other, yours first, how to remove, 13 25 23), pest guide (11 pests, natural first), soil sensors (from Home Assistant through Plenty Connect, pick each sensor's plant, dry below %), away mode (until a date, I'm home, plant sitter note through the share sheet), pot labels (pick plants, 15 to an A4 PDF, Scan a pot label), propagation (Add a cutting, on the go, Rooted), veggie calendar (climate, month chips, what to sow, the year grid), supplies, care guides (eight guides plus the care library search).

### 5.5 A plant (`…Plant.png`, with `…Progress.png` for the new section)

- **Top bar:** back · the plant's name · Edit (pencil) · Share with someone · ⋮ (Move, Change status, Add a cutting, Pot label, **Progress report** (new), Delete in red).
- **In order:** the photo header (newest photo; "Add a photo" when none; swipe through photos); name, scientific name and family, the "Home › Lounge" chip (tap: Move); status chips for Wishlist, Propagating, Gone, view only; the safety card (Toxic to pets / Not known to be toxic / Not sure, with Check the ASPCA list); **Watered** (main) · **Diagnose**; the follow-up card; **Progress** (new, §6.5); **Care schedule** (Water, Feed, Mist, Turn, Repot, Check, and new Progress update: each "every N days", "1 day late · last 27 November" or "Off"; tap: done now, How often, Turn off; the cool-season note); **Its spot** (needs, measured light, "The light here suits it" or darker/brighter, Measure light · Move, the soil sensor line); **Journal** (newest first, Add a note · Add a photo); **About this plant** (care library and Wikipedia, Read on Wikipedia); **Family tree** (grown from, cuttings of this plant).
- Wishlist plants show "I've got it now" in place of Watered.

### 5.6 Switch to: homes (new) (`…Switch home.png`)

Plenty Core's mode picker (`ModePicker`), as Calculator's and Weather's:
- **Top bar:** back · "Switch to" · search "Search homes".
- **Homes** (label): tiles two to a row: **All homes** ("8 plants"), then each home (home icon, name, "Bohle Plains · 5 plants"). The one on show is outlined in the accent with a tick. Homes shared by the household show whose they are.
- A row under them: **Homes and spots** · "Add, rename or change homes" ›.
- Tap a tile: Today and Plants show that home (`home`, this phone's own), and the picker closes. Back: no change.

### 5.7 First open (`…First open.png`)

- The icon, "Plenty Plants", and: "Your plants, homes and photos stay on this phone. Online sources and the weather stay off until you switch them on, and nothing goes to a server unless you join Plenty Connect. No ads, no tracking."
- **Start fresh** (main) · **Bring in a backup** · **Join Plenty Connect** · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` and stays here).
- Then Today's first-time screen (§5.1). Adding a home asks its name, then the town; the first town search asks "Weather for your homes?" with today's words (Turn on weather / Not now). Notifications are asked for when the daily reminder first matters (after the first plant), the camera only when scanning a label.

## 6. New in the rewrite release

Build after the rest checks out (§13).

### 6.1 Widget, shortcuts and tile (`…Widget and shortcuts.png`)

- **"Today's care" widget** (resizable; at 4 × 2 it shows three tasks): the title "Today's care", the home ("Home · 3 to do"), then rows of plant name, task and lateness, each with a done button (a key back to Rust: logs it, moves the schedule on, syncs soon). Tap a row: that plant. Tap the title: Today. Empty: "All done for today" and "Next: Basil, Thursday". It follows the home on Today, the app's colours and Widget style. Rows for snoozed or rain-skipped plants don't show.
- **Shortcuts** (long-press the icon): Identify · Diagnose · Today's care. Ids `identify`, `diagnose`, `today`.
- **Quick Settings tile:** "Identify a plant", opens Identify.
- **Make it yours › Widgets:** Add the Today's care widget · Add the Quick Settings tile · a line about the shortcuts.
- All three through `plenty_shell::widget` (Plenty Core look changes, 14 December).

### 6.2 Buttons on the daily reminder

- Today's single daily notification (channel `plants_care`, "Plant care", "What needs watering and care today"; title "3 plants need care today", lines naming them) gains two buttons: **All done** (marks every task in that notification done, logged as you, then the notification goes) and **Snooze till tomorrow** (snoozes those tasks a day). Tap still opens Today. Through `plenty_shell::notify` actions.

### 6.3 Forms as full screens (`…Edit a plant.png`)

Each form a full screen with labelled boxes and pickers and **one Save pinned full-width at the bottom** (Warranty's and To Do's pattern). Leaving with changes asks once. Destructive rows stay red, at the bottom, behind a dialog.
- **Edit a plant:** Name · Scientific name · Care from (care library picker) · Pet safety (Toxic / Safe / Not known) · Light it needs · Pot size (across the top; cm, or inches per Format) · Soil sensor · Notes.
- **Add or edit a home:** Name ("e.g. Home, Mum's place, The office") · Town (search, through Open-Meteo once weather is on; "Skip for now") · Climate (five, each with its line) · Show this home on Today. Edit adds **Delete this home** (red; today's dialog words).
- **Add or edit a spot:** Name · Light · Outdoors (switch with its line) · Measure light. Edit adds **Delete this spot** (red).
- **A supply:** Name · Amount · Running low (switch) · Note. Edit adds **Delete** (red).

### 6.4 CSV export

Your data › the app's own formats gains **Plants as CSV** (one row each: name, scientific name, home, spot, status, toxicity, light it needs, pot size, water every, last watered, feed every, last fed, latest height, spread and leaves) and **Care journal as CSV** (one row per entry: date and time, plant, what, by, note, measurements). UTF-8 with a header row, the region's date format in a readable column plus an ISO column. Export only; the .zip stays the way back in.

### 6.5 Progress: updates, measurements, photos over time and a report

**On the plant's screen** (`…Progress.png`), a **Progress** section after the follow-up card:
- **How it's doing:** the latest health (Thriving · Doing OK · Struggling, each with its own icon and word) and "Last update 2 December · 6 updates".
- **Measurements:** Height · Spread · Leaves, each with the change since the first update in the chosen time ("+24 cm"). Only measurements that have been recorded show.
- **Chart:** chips Height · Spread · Leaves (only ones with two or more readings); a line through each update, months along the bottom. Spoken as the readings ("Height: 58 cm on 1 June … 82 cm on 2 December").
- **Photos over time:** a strip, newest first, each photo dated; the first tile adds one. **Compare** (top right) opens two photos side by side (first and latest; tap either to pick another date).
- **Add a progress update** (main in this section, full width) · **Progress report** (outlined).
- **Empty:** "Track how it grows: add a photo and measurements every so often." with **Add a progress update**.

**Add a progress update** (`…Progress update.png`), a full screen with a pinned Save:
- Date (today; a date picker for older ones) · Photos (up to 5: Take a photo, Your photos; "Try the same spot and angle each time, so they line up.") · How it's doing (Thriving / Doing OK / Struggling; optional) · Measurements: Height, Spread (cm, or inches per Format), Leaves, Flowers or fruit (counts), "leave any blank" · Note.
- Save needs at least one photo, measurement, health or note ("Add a photo, a measurement or a note first"). Saved: "Saved to its progress". It also goes in the journal ("Progress update: 82 cm, 14 leaves, Thriving").
- Edit or delete an update from its journal entry (hold: Edit, Delete; deleted goes to the bin).

**Progress update reminder:** a new care task, **Progress update** (key `progress`), in the care schedule like the others: off to start with; "every 30 days" when turned on (How often as for the rest); it shows on Today ("Progress update · Lounge") and the widget, and done means saving an update.

**Progress report** (`…Progress report.png` and `…Progress report PDF.png`), from the Progress section or ⋮:
- A full screen: header card (the plant's name, "A PDF of how it has grown and been looked after, to keep, print or send"); **Over:** A month · 3 months · **6 months** · A year · Everything · Pick dates (from and to); the line "1 June to 14 December 2026 · 6 updates, 31 photos"; **What's in it:** Photos, first and latest · Measurements and the chart · Care: watering, feeding, on time · Health checks and Diagnose · Notes (all ticked but Notes); pinned **Make the report**.
- The PDF (A4, printed on white, made on the phone, nothing sent): page 1 the plant's name, scientific name and spot, "Progress report" and the dates; first and latest photos with dates; **Growth** (start, end, change for each measurement) beside the chart; **Care** (watered N times, N on time (%), fed, turned, misted, skipped for rain, snoozed); **How it's been doing** (health counts, each Diagnose with its top cause and date, follow-ups and how they ended); **Every update** (the photos in a row with dates). Later pages: every update in full (date, photos, measurements, health, note) and, when ticked, notes and journal entries in the time. Footer "Made with Plenty Plants on 14 December 2026" and page numbers.
- Named `Monstera progress report 14 December 2026.pdf`; then the share sheet (print, save, send). On time means done on or before its due day, counting snoozes as moved days and rain skips as done.
- Units follow Format; dates the region.

## 7. Settings

### 7.1 The main page (`…Settings main page.png`)

`plenty-ui`'s main page in the fixed order. Top bar: back, "Settings", "Search settings". Header card: the app-colour tile with the plant icon, **Plenty Plants**, "Your plants, their care, and where the answers come from".

1. **Plenty Connect** · **Other ways to sync**
2. **Your data** · **Backups** · **Recycle bin**
3. **Plants** (label): **Homes and spots** (opens the Homes and spots screen) · **Plants and care** · **Sources and AI**
4. **Notifications**
5. **Permissions** (Notifications, Camera, then Android's app permissions)
6. **Look and feel** (label): **Make it yours** · **Accessibility** · **Language and region** · **Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help** · **Send feedback** · **About**

Row icons: `plenty-ui`'s for the shared rows (the one-colour Plenty Connect logo, sync, data, backup, bin, bell, shield, paintbrush, accessibility, language, ruler, lock, help, outline feedback, about); Plants' own `home`, `water` and `sources` for its three.

### 7.2 Plants and care (`…Settings Plants and care.png`)

Header: "Plants and care" · "How the care schedule follows the seasons and the weather, and who lives with your plants".

| Section | Row | Values · default | Key | ⓘ / line |
|---|---|---|---|---|
| The schedule | Follow the seasons | switch · **on** | `seasons` | ⓘ today's words (cool or dry season, feeding stops, each home's climate decides) |
| | Follow the weather | switch · **on** | `weather_care` | ⓘ today's words |
| | Rain that counts as a watering | 3, **6**, 10, 15, 25 mm (inches per Format); shown only while Follow the weather is on | `rain_skip_mm` | ⓘ "Rain fallen yesterday or due today." |
| | A hot day | 30, 32, **33**, 35, 38° (°F per Format); shown only while Follow the weather is on | `hot_day` | ⓘ "From this temperature, outdoor plants are watered a day early." |
| Who lives here | Dogs · Cats · Young kids | switches · **off** | `household` (`dog`, `cat`, `kids`) | line on the last: "Used for pet and kid safety warnings" |
| Household | Who sees new plants | The household / Just me · **The household** | `who_sees` | ⓘ today's words |
| | Your name in the journal | text · **Not set** | `my_name` (60 letters) | ⓘ today's words |
| Screens | Sort plants by | Needs care first / Name / Recently added · **Needs care first** | `sort` | |

These are today's values (`PlantsSettingsActivity.kt`); keep them exactly.

### 7.3 Sources and AI (`…Settings Sources and AI.png`)

Header: "Sources and AI" · today's line. **Areas:** Identify · Diagnose · Plant info and care · Safety · Weather, each with its icon, "N on" (or "Off") and ›. **AI:** AI write-ups (Off/On) ›. The privacy line under them.
- **Each area's page** as today (tour 050–059): header with the area's line; **In order**: each source with ⓘ and a switch (on-phone ones on, online ones off to start with); **Add a source** (Pl@ntNet or a server like it, Plant.id, a web page with `{name}`/`{scientific}`, an Open-Meteo server; each with its name, address and key); **Change the order** (Move up, Move down, Move to the top, Move to the bottom); **Pl@ntNet key** (Identify and Diagnose, "Not set", Get a free key, the key-stays line); **Sources you added** (Change it, Remove it).
- **AI write-ups** (tour 060–061): AI write-ups switch (off) · **Set up:** Which AI (OpenAI-style API · Anthropic (Claude) · A model on your computer or server · My Plenty Connect server) · Address · API key · Model · Test it · Forget this set-up (red) · the privacy line.

### 7.4 The shared pages, as they apply here

- **Plenty Connect:** Plants' choices: **Homes and spots** · **Plants and their care**; "Your Plenty Connect server needs an update before it can keep plants" until `hello.features` has them; the named "wasn't kept" messages (today's words).
- **Other ways to sync:** Sync with another device · Sync through a folder (homes, spots, plants, journals and photos).
- **Your data:** Choose what to export (tick boxes: **Homes and spots · Plants, journals and progress · Photos · Supplies · Settings · Plenty Connect details**) · Choose what to import · Transfer between devices · the app's own formats: **Everything as a .zip** (§9.4), **Plants as CSV**, **Care journal as CSV** · On this phone: What's stored · Reset all settings (red; leaves plants and homes alone).
- **Backups:** Plenty Core's scheduled backups (daily or weekly to a folder, locked with the backup password, newest 8, optional locked copy on Plenty Connect up to 8 MB: photos make most Plants backups bigger, so say so in its line when it's over).
- **Recycle bin:** plants (`plant`) and homes (`plant_home`), put back whole (a home brings its plants back into it), progress updates (`plant_progress`, new). 30 days.
- **Notifications:** **Care reminders:** Daily reminder (on) · Time (6, 7, 8 or 9 am, 12 pm, 5, 6 or 7 pm; default 7 am; shown while the reminder is on) · Away mode · Show today's reminder now (today's four answers) · then Android's notification settings.
- **Make it yours:** §4 #10, with Widgets (§6.1).
- **Privacy and security:** App lock · Hide from screenshots · **Going online:** a row per area showing how many online sources are on, opening its page · Our promise (today's words).
- **Language and region / Format:** shared. Units, temperature, dates and the 12 or 24-hour clock from Format; Plants stores metric (§8).
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #11.

## 8. The rules the engine must keep

Today's code and its tests (`app/src/test/kotlin/org/plentysoftware/plants/`: `ModelTest`, `Plants020Test`, `Plants0201Test`) are the guide. Make every case in them a test vector.

- **Care schedule** (`Care.kt`): each task's days come from the plant (`every`), set from the care library (`water` range, `feed`, `mist`) or by hand. Follow the seasons stretches watering in the cool or dry season by each home's climate (tropical: the dry season is the cool one) and stops feeding outside the growing season. Follow the weather: an outdoor plant skips a watering when rain yesterday or due today reaches `rain_skip_mm`, and is watered a day early from `hot_day`. A soil sensor below its `dryBelow` (25%) makes water due now. Snooze moves one task; Skip this time moves it on without doing it; Away mode pauses reminders (not the schedule) until `away_until`.
- **Light:** low 50–800 lux, medium 800–2,500, bright 2,500–10,000, full sun 10,000+. Foot-candles = lux ÷ 10.764 when Format says so.
- **Climate guess** from latitude: under 20° tropical, under 30° subtropical, under 42° temperate, else cool (people change it; arid by hand).
- **Diagnose** (`Diagnose.kt`): the same causes, weights and wording, Likely / Possible / Normal / Rule out, the four summaries, natural fixes first, Pl@ntNet diseases and Plant.id health when on.
- **Identify:** sources tried in their order and answers combined as today (`Identify.kt`); the Iris model on 320 px input as today; toxic and weed flags from the care library and weeds list.
- **Progress maths:** change = latest − first reading inside the time; "on time" as §6.5; measurements kept in cm (one decimal) and counts; shown in inches (one decimal) when Format is imperial.
- **Limits:** a plant's journal keeps the newest 300 entries (progress updates are kept whole, outside that count); up to 5 photos per identification and per progress update; photos over 8 MB streamed.

## 9. Data: what's kept, the takeover, import and export

### 9.1 What today's app keeps

| File | Holds | Kept? |
|---|---|---|
| `files/plants.json` | `{"app":"Plenty Plants","version":1,"homes":[…],"plants":[…],"supplies":[…],"scans":[…]}` (shapes in `Model.kt`) | Yes, into Plenty Core's store, checked |
| `files/photos/` | photo files named in plants' `photos` and log entries' `photo` | Yes, by name |
| `files/plants_photo_sha.json`, `plants_photo_hashes.json` | photo hashes (local, and what the server has) | Yes, so photos aren't sent again |
| `files/plants_remote_deletes.txt` | server deletes waiting | Yes |
| `files/plants-broken-*.json` | a broken file set aside | Left where it is |
| prefs `plenty_plants` | §7.2 keys, `home` (this phone's own) | Settings: yes. `home`: `phoneOnly` |
| prefs `plenty_plants_sources` | `on_<source id>`, `order_<area>`, `ai_on`, `ai_kind`, `ai_model` | Settings: yes. Online sources and `ai_on` **protected** (an import can turn them off, never on) |
| prefs `plenty_plants_keys` | `custom` (sources you added), `plantnet_key`, `ai_url`, `ai_key` | This phone only: never in a settings file, Transfer, export or the server. Keep sealed (Plenty Core's secret piece) |
| prefs `plenty_plants_sensors`, `plenty_plants_weather` | sensor list cache, weather cache | Carry across (both can be fetched again) |
| Shared bin entries | kinds `plant`, `plant_home` | Plenty Core's bin takeover; keep these kinds |

Source ids stay exactly (`id-phone`, `id-server`, `id-plantnet`, `id-inat`, `dx-checker`, `dx-plantnet`, `info-library`, `info-wikipedia`, `info-gbif`, `safety-list`, `safety-aspca`, `safety-weeds`, `weather-openmeteo`), as do task keys (`water`, `fertilise`, `mist`, `rotate`, `repot`, `check`; new `progress`), log kinds, statuses (`growing`, `wishlist`, `propagating`, `gone`), light keys and climate keys.

### 9.2 Ids that must keep working

- **Pot labels:** `plentyplants:plant?id=<plant id>&r=<server id>`: old printed labels must still open their plant.
- **Send to a phone nearby:** `PLENTYPLANTS1:` then the .zip in base64, photos up to 30 MB: read both ways with 0.20.4.
- **Main screen tabs** opened from outside: the `plenty_tab` extra (`today`, `plants`, `scan`, `tools`).

### 9.3 Progress on Plenty Connect, safely with old phones

Standard §19 says every pairing keeps working, and a 0.20.4 phone rewrites a plant's `log` with only the fields it knows. So:
- Progress updates go in a **new plant field, `progress`**: `[{"id","at","by","photos":[names],"height","spread","leaves","flowers","health","note","changed"}]` (cm; counts; health `thriving`/`ok`/`struggling`; any may be missing or `null`). The server keeps fields an app leaves out, so an old phone can't wipe it; Rust treats a missing `progress` as "left alone" (rule 4).
- Every progress photo also goes on the plant's `photos` list, so old phones download and show it.
- The journal shows progress entries from `progress`; nothing new is written to `log`.
- The reminder uses `every["progress"]` and `last["progress"]`: old phones keep unknown keys in `every` and only schedule the tasks they know. One edge: 0.20.4 resets `last` when a wishlist plant becomes "I've got it now", which only makes the progress reminder due.
- Test this in the household check with a 0.20.4 phone (§14).

### 9.4 Import and export

- **The app's own format stays readable both ways:** `plenty-plants-YYYY-MM-DD-HHmm.zip` holding `plants.json` (`{"app":"plenty-plants","version":1,"homes","plants","supplies"}`, now with `progress` on plants) and `photos/<name>`. Import adds what isn't there and never writes over a plant you have; refuses a `plants.json` over 50 MB and photos over 30 MB; "That isn't a Plenty Plants file"; "Added 3 plants and 1 home". Old files import into the new app, and new files into 0.20.4 (which ignores `progress`).
- **CSV** (§6.4) export only. **The PDF report** (§6.5) and **pot labels** (A4, 3 × 5) are made on the phone.
- **Settings file:** the shared readable JSON with today's rules (`sort`, `who_sees`, `my_name` 60 letters, `order_<area>` up to 2,000 of `A-Za-z0-9,_-`, `ai_kind` one of the four, `ai_model` 120 letters).

## 10. Inventory: the definition of done

Copy into `docs/REWRITE.md` and tick each one against the new app.

**Screens:** Today (with its empty and first-time states) · Plants · Scan · Tools · Switch to (homes) · A plant (every section) · Add a plant (Identify or Add by name, the care library search, "Add as typed") · Identify (photos, results, no match) · Diagnose (questions, results, follow-up) · Light meter · Water calculator · Repot checker · Pet and kid safety · Queensland weeds · Pest guide · Soil sensors · Away mode (with the sitter note) · Pot labels · Label scan · Propagation · Veggie calendar · Supplies · Care guides and the care library · Homes and spots · Wishlist · every form in §6.3 · Progress update · Compare photos · Progress report · First open · Settings and every page in §7 · Recycle bin · the widget.

**Features (from the website listing, checked against the code):**
- [ ] Identify: up to five photos, the built-in identifier (about 1,500 plants, offline), Pl@ntNet with a free key, the server, added sources; toxic plants and Queensland weeds flagged
- [ ] Diagnose: a whole-plant photo and up to three close-ups, questions filled in from the spot, journal and weather, ranked causes, natural fixes first, check again in a week
- [ ] Today: water, feed, mist, turn across homes; rain skips, hot-day watering, seasons; snooze, skip, tick off
- [ ] More than one home, each with its town, weather and climate, and spots with their light
- [ ] Plant pages: care schedule, spot and light, pet safety, photo journal and timeline, care notes from the library and Wikipedia, family tree for cuttings
- [ ] Tools: light meter (graph, saved to a spot), water calculator, repot checker, pet and kid safety, Queensland weeds, pest guide, Home Assistant soil sensors, away mode with a sitter note, QR pot labels, propagation, veggie calendar, supplies, care guides
- [ ] Your sources: on-phone on, online off; switch, reorder and add your own per area
- [ ] AI if you want it: off; your key, your own model, or your Plenty Connect server
- [ ] Household sharing on Plenty Connect, with who did what
- [ ] Share with someone: on Plenty Connect (household or people, can edit or view only), to a phone nearby by QR code with journal and photos, or as words
- [ ] Sync with another device and through a folder
- [ ] Wishlist; statuses Growing, Propagating, Wishlist, Gone; supplies
- [ ] Your data, Backups, Transfer between devices, the recycle bin
- [ ] Units, temperature and dates by Format and region
- [ ] **New:** Switch to (homes) · widget, shortcuts, tile · reminder buttons · forms as full screens · CSV export · progress updates with photos and measurements · progress chart · photos over time and Compare · Progress update reminder · Progress report PDF

**Permissions:** internet; notifications; receive boot completed; the camera (label scan, and Move's code). Photos go through the phone's camera app. Nothing else.

**Notifications:** the daily care reminder (with its two buttons); Plenty Core's own (backups, sync problems).

## 11. Crates

Candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, name them in the outline.

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Running the Iris model | `tract` (with `tract-tflite`) or `rten` | MIT or Apache-2.0 | Pure Rust. Iris is TFLite: try `tract-tflite` first; if it can't run it, convert the model once to ONNX (tf2onnx, done in the model workflow, checked by SHA) for `tract-onnx` or `rten`. Pick the one whose top five match today's on the test photos, fast enough on the phone (aim under a second) |
| Photos in, resized and turned | `image` (jpeg, png, webp) and `kamadak-exif` for turning | MIT or Apache-2.0; BSD-2 | Pure Rust |
| PDFs (labels, the progress report) | `printpdf` | MIT | Plenty Core piece first if others need it (§12.1) |
| CSV | `csv` | MIT or Unlicense | |
| Dates and seasons | `jiff` | MIT or Unlicense | Probably already in Core |
| HTTP, JSON, QR codes | Plenty Core's (`ureq` + `rustls`, `serde_json`, `qrcode`) | — | Don't add your own |
| Care, diagnose, schedule, progress, the charts' maths | our own code | — | No crate needed |

## 12. For Plenty Core and the Plenty Connect chat

### 12.1 Plenty Core first (Standard §17 rule 9)

1. **The look, to match the layout sheet** (Declan, 14 December): the bottom bar's pill a lighter shade of the bar colour with a white icon (not the accent); chosen chips on the top bar filled white with bar-colour text, others outlined white; section titles small and grey (`quiet`), not accent; the Settings header card's icon in an app-colour tile; row values in one quiet colour; `text_accent` at 4.5:1 for text (3:1 stays for icons and borders). Then bring Calculator up to it.
2. **Shell: the light sensor** (`sensor::light`, readings while the screen is open), for the light meter.
3. **Shell: photos** (if not there already): take a photo with the phone's camera app into the app's folder, and pick up to five photos at once. Notes, Recipes and Warranty need the same.
4. **A PDF writer** in Plenty Core (pages, text, pictures, simple lines and charts), shared by Plants (labels, reports), and Notes and Recipes (print).
5. **A simple line chart** in `plenty-ui` (readings over time, spoken as values), if Weather's hourly chart hasn't added one by then.
6. **The mode picker** for homes: tiles with a second line ("Bohle Plains · 5 plants") and a row under the grid.
7. **Icons:** a pencil for Edit (none in `plenty-ui` yet; the mock-ups use a plain one of our own).

### 12.2 For the Plenty Connect chat (it owns the Standard, the layout sheet and the listings)

1. Standard §5.1 and §18: Plants' main title is the home's name with ⏷ (Switch to), as Weather's place name.
2. Standard §19.6: Plants' exception (the extras in the rewrite release).
3. Standard §10: note Plants' AI write-ups (bring your own, off to start with) as an agreed exception to "No AI services".
4. Server: plant records gain a `progress` field (§9.3). Nothing should be needed (records keep fields); confirm the server doesn't check plant fields, and that `too-big` leaves room for years of updates (names only, no photos in the record).
5. `apps.py` and the website listing: add progress tracking and reports, the widget, shortcuts and tile, and CSV export when 0.21.0 is released.

## 13. Order of work

1. **Outline** to Declan (crates, order, time); wait for go.
2. **Plenty Core gaps** in §12.1, each with tests, in a new Plenty Core release.
3. **The engine:** model and store, care schedule, seasons and weather, diagnose, identify (with the model crate), with test vectors from today's tests and every example here.
4. **Main screens:** Today, Plants, Scan, Tools, Switch to, a plant.
5. **Identify and Diagnose**, then **every tool**.
6. **Homes and spots**, sources and AI.
7. **Settings**, every page in §7.
8. **Data:** the takeover (§9), export and import both ways, Backups, Transfer, the recycle bin.
9. **Plenty Connect:** both collections, sharing, Home Assistant sensors, server identify and AI; phone-to-phone and folder sync.
10. **Check against the inventory (§10)** with every check green, before anything new.
11. **The new things** (§6): forms, widget and shortcuts and tile, reminder buttons, CSV, progress and the report.
12. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was. New: track each plant's progress with photos and measurements, and make a progress report to keep or print; a Today's care widget, shortcuts and a Quick Settings tile; All done and Snooze on the daily reminder; and plants as CSV." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests:** the care schedule (seasons by climate, rain skips, hot days, sensors, snooze, away), diagnose ranking, identify combining, progress maths and on-time counts, CSV, the report's numbers, the takeover, import and export (old files in, new files read by 0.20.4's rules), the label and send-nearby formats.
- **Identify vectors:** a folder of test photos with today's top five; the new app gives the same.
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark); read every screenshot.
- **Household check** (debug and release), including a **mixed household**: a 0.20.4 phone and the new app on one account; the new app adds progress; the old phone waters and edits the plant; the progress, its photos and the reminder are still there on both.
- **Takeover test:** install 0.20.4 with two homes, spots, plants with journals, photos, a cutting, a wishlist plant, a sensor, supplies, recent scans, a Pl@ntNet key, an added source, AI set up, away mode on and things in the bin; update; everything is there, keys still work and nothing went to the server that shouldn't.
- **Accessibility:** every icon and tile spoken (the chart by its values); 48dp targets; contrast (accent text 4.5:1 in all three themes); largest text with nothing cut off.

## 15. Still open

- **Progress update reminder default:** off for every plant, turned on per plant (my suggestion). Declan may want it on for new plants.
- **Report on more than one plant** (a home's report): left for later unless Declan wants it now.
- **"Device" in the pairing and send words** ("Send to a phone nearby", "Pair a phone"): Plenty Core's open question; Plants follows whatever Core decides.
- **Make it yours extras** (Style, Corners, Spacing): kept, as Calculator.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Plants/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/Plants/Designs/`
- `20261212 Plenty Plants rewrite handover 1.2.0.md` → `/srv/plenty-inbox/9-Old/`

**The pictures** (390 px wide at 2×, true black theme; the report on white A4):

| Picture | Shows |
|---|---|
| `20261214 Plenty Plants Today.png` | Today: home title ⏷, chips, weather card, follow-up, today's care (§5.1) |
| `20261214 Plenty Plants Plants.png` | The plants grid, chips, sort, + (§5.2) |
| `20261214 Plenty Plants Scan.png` | Scan's two equal cards (§5.3) |
| `20261214 Plenty Plants Tools.png` | Every tool in its group (§5.4) |
| `20261214 Plenty Plants Plant.png` | A plant's screen (§5.5) |
| `20261214 Plenty Plants Switch home.png` | Switch to: homes (§5.6) |
| `20261214 Plenty Plants First open.png` | First open, one screen (§5.7) |
| `20261214 Plenty Plants Today first time.png` | Today before a home exists (§5.1) |
| `20261214 Plenty Plants Settings main page.png` | The main page in its fixed order (§7.1) |
| `20261214 Plenty Plants Settings Plants and care.png` | A sub-page: header card, switches, values, ⓘ (§7.2) |
| `20261214 Plenty Plants Settings Sources and AI.png` | Sources and AI (§7.3) |
| `20261214 Plenty Plants Edit a plant.png` | A form as a full screen with pinned Save (§6.3) |
| `20261214 Plenty Plants Widget and shortcuts.png` | The widget, shortcuts and tile (§6.1) |
| `20261214 Plenty Plants Progress.png` | The plant's Progress section (§6.5) |
| `20261214 Plenty Plants Progress update.png` | Adding a progress update (§6.5) |
| `20261214 Plenty Plants Progress report.png` | Choosing what goes in the report (§6.5) |
| `20261214 Plenty Plants Progress report PDF.png` | Page 1 of the report (§6.5) |

The live design canvas these came from is Declan's, in Claude ("Plenty Plants design").
