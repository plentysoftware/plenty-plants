<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Plants icon">
</p>

<h1 align="center">Plenty Plants</h1>

<p align="center">
  <strong>Know your plants. Keep them happy.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-plants/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-plants?include_prereleases&label=beta&color=ffcd00"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0B6E4F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-plants/releases/latest"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://apps.plentysoftware.org/plants/#install"><img alt="Get it on F-Droid from the Plenty Apps repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-plants"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="SECURITY.md">Security</a> ·
  <a href="https://apps.plentysoftware.org/plants/">Website</a> ·
  <a href="#part-of-plenty-apps">All Plenty apps</a>
</p>


<p align="center">
  <img src="https://apps.plentysoftware.org/plants/shots/1.webp" width="200" alt="Plenty Plants: Today, what needs care">
  <img src="https://apps.plentysoftware.org/plants/shots/2.webp" width="200" alt="Plenty Plants: Plants, tab 2 of 4">
  <img src="https://apps.plentysoftware.org/plants/shots/3.webp" width="200" alt="Plenty Plants: Scan, tab 3 of 4">
  <img src="https://apps.plentysoftware.org/plants/shots/4.webp" width="200" alt="Plenty Plants: Tools, tab 4 of 4">
</p>

Plenty Plants identifies plants from a photo, works out what's wrong with a sick one, and reminds you what needs
water and care, home by home, following each home's own weather and seasons. It's a free, private alternative to
PictureThis: no subscription, no account, and it works offline. It can share your plants and their care journal
with the household through your own Plenty Connect server, so whoever waters a plant ticks it off for everyone.

> **Beta.** Plenty Plants is in beta (versions 0.x; the badge above shows the newest). It works, but expect rough edges, and back up anything important. Releases marked "(beta)" may not have been tried on a phone yet.

## What it does

- **Identify**: Take up to five photos (a leaf, a flower, the whole plant). The built-in identifier knows about 1,500 common plants and works offline; add a free Pl@ntNet key for over 50,000. Toxic plants and Queensland weeds are flagged.
- **Diagnose**: A photo of the whole plant and up to three close-ups, a few questions (most filled in from the plant's spot, its journal and the weather), and what you've noticed. It ranks causes as **Likely**, **Possible**, **Normal** or **Rule out**, with natural fixes first, and can remind you to check again in a week.
- **Today**: What needs water, feeding, misting or turning across your homes. Outdoor plants skip a watering when it rains and get it early on hot days; watering slows in the cool or dry season. Snooze, skip, or tick it off.
- **More than one home**: Your place, a family member's, a holiday house or your desk, each with its own town, weather and climate, and spots inside (Lounge, Back patio) with their light.
- **Plant pages**: Care schedule, its spot and whether the light suits it, pet safety, a photo journal and timeline, care notes from the built-in library and Wikipedia, and a family tree for cuttings.
- **Progress** (new in 0.21.0): add a progress update with photos and measurements (height, spread, leaves, flowers or fruit) and how it's doing. Each plant shows the change, a chart of each measurement, its photos over time and **Compare** (two dates side by side), and can remind you to add an update every so often. Make a **Progress report** PDF to keep, print or send.
- **Widget, shortcuts and tile** (new): a Today's care widget with a done button on each task, Identify, Diagnose and Today's care on the icon's shortcuts, and an Identify a plant Quick Settings tile.
- **Reminder buttons** (new): **All done** and **Snooze till tomorrow** right on the daily reminder.
- **Tools**: A light meter (with a graph, saved to a spot), water calculator, repot checker, pet and kid safety, Queensland weeds, a pest guide, Home Assistant soil sensors, away mode with a plant-sitter note, QR pot labels, propagation, a veggie calendar for your climate, supplies and care guides.
- **Your sources**: The ones on your phone are on to start with; every online source (Pl@ntNet, Open-Meteo weather, Wikipedia, GBIF and the rest) stays off until you switch it on. Switch them on, off or reorder them area by area (Identify, Diagnose, Plant info and care, Safety, Weather). Add your own to any area: a Pl@ntNet or Plant.id key, your own server, or a web page to look plants up on.
- **AI, if you want it**: Off to start with. Bring your own: an API key (OpenAI-style or Anthropic), a model on your own computer (Ollama, LM Studio), or your Plenty Connect server. Plenty Plants works fully without it.
- **Household sharing**: Homes and plants on your household server: everyone sees what needs doing and who did it.
- **Share with someone**: a plant, or a home with its plants: on Plenty Connect with the household or some people (each able to change it or only see it), to a phone nearby with a QR code (with its journal and photos, straight from phone to phone), or as words through any app.
- **Sync with another device**: no server needed. Pair two phones once with a QR code and your homes, spots, plants, care journals, progress and photos stay in step over your Wi-Fi, encrypted, or through a folder you pick (Settings › Other ways to sync).
- **Plenty Connect**: sync and back up with your household's own server, over an encrypted link. Scan its QR code once and every Plenty app on the phone can join; an app installed later says Welcome back and joins with a tap. Syncs every 15 minutes (or as often as you pick) and a few seconds after you change something.
- **Your data**: back up to a folder you pick every day or week, transfer everything to another device by QR code over Wi-Fi, export your plants or the care journal as CSV for a spreadsheet (new), and a recycle bin for plants, homes and progress updates.
- **Make it yours**, **Accessibility** and **Format**: its own colours or the Plenty Apps family colours, any colour from a wheel, corners, spacing, light, dark or true black, text size, contrast and more; dates, 12- or 24-hour time, °C or °F, millimetres or inches of rain, lux or foot-candles.
- **Privacy and security**: App lock (fingerprint, PIN or pattern) and Hide from screenshots.
- **For tinkerers**: save your settings as a readable JSON file (Settings › Your data), bring them into another phone, and see exactly what the app stores.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://apps.plentysoftware.org/plants/](https://apps.plentysoftware.org/plants/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Plants. |
| **Obtainium** | [Add Plenty Plants to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/plenty-plants), or add `https://github.com/plentysoftware/plenty-plants`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/plenty-plants/releases/latest). |

```
https://apps.plentysoftware.org/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Help

### Plenty Plants

<details>
<summary><b>How good is the identifier?</b></summary>

The built-in one (Iris) knows about 1,500 common plants and works with no internet: good for house plants and common garden plants. For anything unusual, add a free [Pl@ntNet](https://my.plantnet.org/) key in **Settings › Sources and AI › Identify** (adding the key switches Pl@ntNet on): it knows over 50,000 plants and gives you 500 identifications a day. If your household has a Plenty Connect server with Pl@ntNet set up, switch on **Your Plenty Connect server** there instead: no key of your own needed. Answers from every source you have on are combined. Clear daylight photos of a single leaf and a flower work best.

</details>

<details>
<summary><b>How does Diagnose work?</b></summary>

The plant checker works through what you've noticed, how often you water, its light, whether the pot drains, recent changes and the home's weather, and weighs up each likely cause. It works offline. With a Pl@ntNet key it also looks at your close-ups for diseases. Fixes are natural first; products are only suggested if those don't work. It's a guide, not a certainty.

</details>

<details>
<summary><b>How much water does my plant need?</b></summary>

**Tools › Water calculator**: pick the pot size, the kind of plant and its light, and it says about how much each time and how often, for this season. **Use for a plant** sets that plant's watering. Always check the mix with your finger first.

</details>

<details>
<summary><b>Is it time to repot?</b></summary>

**Tools › Repot checker**: pick the plant and tick what you see (roots out of the holes, circling roots, water running straight through and so on). It says Not yet, Soon or Time to repot, the next pot size and whether now's a good season. **I've repotted it** logs it and keeps the new pot size.

</details>

<details>
<summary><b>Why did it skip watering my outdoor plants?</b></summary>

When rain has fallen (yesterday) or is due today, outdoor plants skip a watering. You can set how much rain counts, or turn it off, in **Settings › Plants and care**. Tap **Water anyway** if they still need it.

</details>

<details>
<summary><b>Why is there no weather, Wikipedia or Pl@ntNet?</b></summary>

Every online source starts switched off, so nothing leaves your phone until you say so. Setting a home's town asks to turn on the weather (Open-Meteo). Switch on the rest, area by area, in **Settings › Sources and AI**. Phones that had Plenty Plants before 0.20.0 keep the sources they had on.

</details>

<details>
<summary><b>How do I keep my plants in step on two phones?</b></summary>

With Plenty Connect, join on both phones: they keep in step through your server. Without one: **Settings › Other ways to sync › Sync with another device** on both phones, scan the code once, and your homes, spots, plants, journals and photos sync over your Wi-Fi, encrypted. A phone that keeps plants on a Plenty Connect server uses the server for them instead.

</details>

<details>
<summary><b>Do I need to use AI?</b></summary>

No. AI is off to start with and everything works without it. If you turn it on, Diagnose adds a short write-up in plain words, using your own key or a model on your own computer or server.

</details>

<details>
<summary><b>Can my partner and I both water the same plants?</b></summary>

Yes: join Plenty Connect (0.20.0 or newer). Homes and plants are shared with the household, and when either of you waters a plant it's ticked off on both phones, with who did it in the journal.

</details>

<details>
<summary><b>Does it work with Home Assistant soil sensors?</b></summary>

Yes, through your Plenty Connect server (it already talks to Home Assistant for Plenty To Do). Pick a sensor for a plant and it's watered when the soil gets dry instead of on a schedule. An admin has to give you Home Assistant on the server.

</details>

<details>
<summary><b>How do I track how a plant is growing?</b></summary>

On the plant's page, under **Progress**, tap **Add a progress update**: take a photo or two (try the same spot and angle each time, so they line up), add any measurements you like (height, spread, leaves, flowers or fruit; leave any blank) and how it's doing. Each update goes in the journal too. With two updates or more, the chart shows each measurement over time, **Compare** puts two photos side by side, and **Progress report** makes a PDF for the time you pick (a month, 6 months, everything, or your own dates). To be reminded, open its **Care schedule › Progress update** and set how often (off to start with). Hold an update in the journal to change or delete it.

</details>

<details>
<summary><b>How do I add the widget, the tile or the shortcuts?</b></summary>

**Settings › Make it yours › Widgets** has Add the Today's care widget and Add the Quick Settings tile. Or touch and hold the home screen, then **Widgets › Plants**. The widget follows the home you have on Today; tap a task's tick to do it, or the plant to open it. Touch and hold the Plants icon for Identify, Diagnose and Today's care.

</details>

<details>
<summary><b>What do All done and Snooze till tomorrow do?</b></summary>

They're on the daily reminder. **All done** logs every task in it as done by you and moves each schedule on. **Snooze till tomorrow** puts those tasks off a day. Tap the reminder itself to open Today. Set its time, or turn it off, in **Settings › Notifications**.

</details>

<details>
<summary><b>Can I get my plants into a spreadsheet?</b></summary>

Yes: **Settings › Your data › Plants as CSV** (one row a plant) or **Care journal as CSV** (one row an entry, with measurements). The .zip (**Everything as a .zip**) is the one to bring back in.

</details>

### Every Plenty app

The same in every app, so you only learn it once. Also on [the help page](https://apps.plentysoftware.org/help/).

**Getting started**

<details>
<summary><b>Is it really free? What's the catch?</b></summary>

There isn't one. Every Plenty app is free and open source (GPL-3.0): no ads, no account, no analytics, no tracking and nothing to pay for. The code is all on GitHub for anyone to read and check.

</details>

<details>
<summary><b>Do I need a server or an account?</b></summary>

No. Every app works fully on its own phone, offline. **Plenty Connect** is an optional server you can run at home so your phones and your household stay in step and backed up. Nobody needs an account anywhere.

</details>

<details>
<summary><b>Which Android do I need?</b></summary>

Android 8 or newer, on any phone or tablet. No Google Play services needed, so they run on GrapheneOS, CalyxOS, /e/OS and LineageOS too.

</details>

<details>
<summary><b>How do I get updates?</b></summary>

If you installed from the [Plenty F-Droid repo](https://apps.plentysoftware.org/), F-Droid (or Droid-ify, Neo Store) updates them for you. With Obtainium, use the **Add to Obtainium** button on each app's page. From GitHub, download the newest APK from the app's releases and open it: it installs over the old one and keeps everything.

</details>

<details>
<summary><b>Why is it called "beta"?</b></summary>

Versions starting with 0 (like 0.20.0) are beta releases: they work, and people use them every day, but expect the odd rough edge and keep a backup of anything important. Version 1.0 means the app is finished and checked on real phones.

</details>

<details>
<summary><b>Android says the app is from an unknown source, or blocks a setting</b></summary>

That's normal for apps not from the Play Store. Allow your app store (or browser) to install apps when Android asks. On Android 13 and newer, some settings (like being the default phone app, or reading notifications) are blocked for side-loaded apps until you allow them: open **Settings › Apps ›** the app, tap the three dots at the top right, then **Allow restricted settings**, and confirm with your screen lock.

</details>

<details>
<summary><b>I had the apps before December 2026, and now there are two of each</b></summary>

The apps moved to Plenty Software, so each one has a new app ID (`org.plentysoftware.…`; it was `family.plenty.…`) and Android treats it as a new app. Install the new one, bring your things across (join Plenty Connect again, or **Move your data** in the old app and bring it in on the new one), check everything is there, then uninstall the old one. If you used the F-Droid repo, remove the old repo and add the new one: the fingerprint is the same.

</details>

**Your data**

<details>
<summary><b>Where is my data kept? Is any of it sent anywhere?</b></summary>

On your phone. It only leaves when you send it: to your own Plenty Connect server, an account you added (like Nextcloud or Jellyfin), or a person you share with. There is no analytics, crash reporting or advertising ID in any Plenty app.

</details>

<details>
<summary><b>How do I back up?</b></summary>

Open **Settings › Your data**. **Choose what to export** saves one file with all your data, settings and look (or just the parts you tick), locked with a password if you like: keep it somewhere safe, like a USB stick or a cloud folder. Some apps (Notes, To Do and others) also make automatic backups to a folder you pick. With Plenty Connect, your things are on your server too, and the server backs itself up every night.

</details>

<details>
<summary><b>How do I move to a new phone?</b></summary>

**With Plenty Connect:** install the apps on the new phone and join (scan the QR code in the Plenty Connect app and tap **Join all my apps**, or answer **Use Plenty Connect?** when an app starts for the first time). Everything of yours comes straight down.

**Without a server:** on the old phone, open **Settings › Your data › Transfer between devices › Send to a phone nearby**. On the new phone, open the same app, then **Transfer between devices › Scan another phone's code**. Both phones need the same Wi-Fi (or one phone's hotspot). It's encrypted and goes straight from phone to phone. Or save a file on the old phone and bring it in on the new one.

</details>

<details>
<summary><b>Does bringing something in replace what I have?</b></summary>

No. Bringing things in always adds: anything with the same name is kept twice rather than written over, and nothing you have is removed. With **Export everything**, you tick exactly what comes back.

</details>

<details>
<summary><b>I deleted something by mistake</b></summary>

Look in the app's **Recycle bin** (in Settings, or the app's menu): deleted things wait there for 30 days. With Plenty Connect, an admin can also put back anything deleted in the last 30 days from **Recently deleted** on the server's web page or in the Plenty Connect app, and it comes back on every phone it was on.

</details>

<details>
<summary><b>What does the backup password do? I forgot it.</b></summary>

It locks every automatic backup, so a copied backup is no use to anyone else. It's kept sealed by your phone's secure hardware. If you forget it, backups made with it can't be opened: nobody (us included) can get it back. Set a new one and make a fresh backup straight away.

</details>

**Plenty Connect (optional)**

<details>
<summary><b>How do I join my household's server?</b></summary>

Easiest: install the **Plenty Connect** app, scan the QR code from the server's web page (**Add a device**), then tap **Join all my apps**. Every Plenty app on the phone joins as you. Apps installed later ask **Use Plenty Connect?** when they start, or say **Welcome back**: one tap and they're in. You can also join one app on its own from its **Settings › Plenty Connect › Scan the QR code**.

</details>

<details>
<summary><b>How do I share something with my family?</b></summary>

Join Plenty Connect first. Then open the list, calendar, note, card or recipe and tap **Share** (**Who sees it**), and choose **Shared with family**: **Everyone in the household** or the people you pick, each able to edit or view only. (**On your account** keeps it to yourself on all your phones; **This phone only** keeps it off the server altogether.) You stay the owner: only you can change who it's shared with, or delete it. Taking a share away takes it off their phones. Without a server, you can still send one thing to a phone nearby with a QR code.

</details>

<details>
<summary><b>Something shared with me says "View only"</b></summary>

Whoever shared it chose view only. Ask them to change you to **Can edit**.

</details>

<details>
<summary><b>How do I stop syncing, or leave the server?</b></summary>

In the app's **Settings › Plenty Connect**: **Disconnect this app** stops only that app (your data stays on the server). **Leave the server** takes you off on every phone: choose to keep your data on the server, or have it deleted in 30 days. What's on your phones stays on your phones either way.

</details>

<details>
<summary><b>Is it safe? Who can see my things on the server?</b></summary>

Only you, and the people you share with. The link between phone and server is encrypted (even at home), the data is encrypted on the server's disk, and each app signs every request with its own key. Admins run the server, but each person has their own space.

</details>

<details>
<summary><b>Where do I find the full guide?</b></summary>

The [Plenty Connect guide](https://github.com/plentysoftware/plenty-connect/blob/main/docs/guide.md) covers setting the server up, people and admins, passphrases, phones, sharing, backups, updates, Home Assistant and getting to it away from home.

</details>

**Settings and privacy**

<details>
<summary><b>How do I lock the app?</b></summary>

Open **Settings › Privacy and security › App lock** and choose fingerprint or face, a PIN or a pattern, and how long it stays unlocked after you leave it. The PIN and pattern are kept on the phone as a salted hash. Turn on **Hide from screenshots** there too: it also blanks the app's preview in your recent apps.

</details>

<details>
<summary><b>Every app's settings are in the same order</b></summary>

On purpose: **Plenty Connect** (and **Other ways to sync**), **Your data**, **Backups** and **Recycle bin**, then the app's own settings, **Notifications**, **Permissions**, **Make it yours**, **Accessibility**, **Language and region**, **Format**, **Privacy and security**, and **Help**, **Send feedback** and **About**. Search settings is at the top of every page.

</details>

<details>
<summary><b>Can I copy my look and settings to another app or phone?</b></summary>

Yes: **Settings › Your data › Choose what to export**, tick only **Settings**, then bring the file in on the other phone with **Choose what to import**. It holds settings only (colours, layout, accessibility), never your data or anything secret. **Reset all settings** (Your data › On this phone) puts every setting back without touching your data or app lock.

</details>

<details>
<summary><b>Reminders or notifications come late, or not at all</b></summary>

Some phones close apps in the background to save battery. In the app's settings, allow **Alarms and reminders** if it asks, turn notifications on, and set the app's battery use to **Unrestricted** (**Settings › Apps ›** the app **› Battery**). [dontkillmyapp.com](https://dontkillmyapp.com/) has steps for each phone brand.

</details>

**Problems and ideas**

<details>
<summary><b>The app closed unexpectedly</b></summary>

Sorry about that. The next time you open it, it says so and offers **Copy details**. Those details stay on your phone: nothing is sent anywhere. Paste them into a GitHub issue (or **Settings › Send feedback**) and we'll fix it.

</details>

<details>
<summary><b>How do I report a problem or suggest something?</b></summary>

Open an issue on the app's GitHub page (**Issues › New issue**): say what you did, what you expected and what happened, with your app and Android versions. Or email [support@plentysoftware.org](mailto:support@plentysoftware.org). Security problems: please follow the app's **SECURITY.md** instead of a public issue.

</details>

<details>
<summary><b>Can I help?</b></summary>

Yes: report bugs, suggest ideas, or send a pull request. Every app builds with Android Studio from its GitHub repo (see **Build** on its page).

</details>

Still stuck? [Open an issue](https://github.com/plentysoftware/plenty-plants/issues/new) or email [support@plentysoftware.org](mailto:support@plentysoftware.org).

## Build

From 0.21.0 Plenty Plants is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core), with Slint for its screens (branch `rust` until it's released). The Build workflow (`.github/workflows/build.yml`) is the recipe:

```
git clone --recurse-submodules https://github.com/plentysoftware/plenty-plants
cd plenty-plants
cargo test --workspace
sh tools/iris-model.sh /tmp/iris && mkdir -p android/app/src/main/assets
cp /tmp/iris/iris9.onnx /tmp/iris/labels.txt /tmp/iris/model.json android/app/src/main/assets/
cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release && cd ../..
./gradlew -p android assembleDebug
```

The plant identifier (Iris 9) is fetched by `iris-model.sh` from its pinned revision on Hugging Face, turned into ONNX by our own converter (`tools/iris-onnx.py`), and checked against its pinned SHA-256; it's never kept in the repo.

## Credits

Built in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (GPL-3.0), modelled on PictureThis, with the [Iris plant identifier](https://huggingface.co/brunopaiva15/iris) by Bruno Paiva (CC BY 4.0), which identifies plants on the phone. Thank you to everyone who made them.

| Also uses | Licence |
|---|---|
| [Iris plant identifier](https://huggingface.co/brunopaiva15/iris) (Bruno Paiva) | CC BY 4.0 |
| [rten](https://github.com/robertknight/rten) by Robert Knight, which runs it | MIT or Apache-2.0 |
| [Open-Meteo](https://open-meteo.com) weather | CC BY 4.0 |
| [Pl@ntNet](https://my.plantnet.org) (with your own key) | Their terms |
| [Wikipedia](https://www.wikipedia.org) summaries | CC BY-SA 4.0 |
| [GBIF](https://www.gbif.org) species names | CC BY 4.0 |

With thanks to [Slint](https://slint.dev/) (GPL-3.0), [jiff](https://github.com/BurntSushi/jiff) (MIT or Unlicense), serde_json, zip, flate2, sha2, base64, image, pdf-writer, qrcode, ureq and rustls (each MIT or Apache-2.0).

The care library, pest guide, weed list and veggie calendar were written for this app. Pet safety follows the [ASPCA plant list](https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants); weeds follow [Biosecurity Queensland](https://www.business.qld.gov.au/industries/farms-fishing-forestry/agriculture/land-management/health-pests-weeds-diseases/weeds-diseases/invasive-plants/restricted); the community link is [iNaturalist](https://www.inaturalist.org).

And the libraries in every Plenty app: [every one, with its licence](https://apps.plentysoftware.org/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one. Photos only leave the phone for the online sources you switch on (all off to start with): see [SECURITY.md](SECURITY.md).

## Plenty Connect server

Syncing plants, the server's Pl@ntNet and AI, and soil sensors need Plenty Connect 0.20.0 or newer: [what Plants uses](docs/server.md).

## Part of Plenty Apps

<p align="center"><a href="https://apps.plentysoftware.org/"><img src="https://apps.plentysoftware.org/brand/plenty-apps-logo.svg" width="300" alt="Plenty Apps"></a></p>

<p align="center">A family of free, open-source, local-first Android apps. Private by design, open for anyone to
check, and built to keep working for years without anyone's cloud.</p>

<p align="center"><a href="https://apps.plentysoftware.org/talk/"><img src="https://apps.plentysoftware.org/brand/icons/talk.svg" width="52" alt="Plenty Talk" title="Plenty Talk"></a> <a href="https://apps.plentysoftware.org/phone/"><img src="https://apps.plentysoftware.org/brand/icons/phone.svg" width="52" alt="Plenty Phone" title="Plenty Phone"></a> <a href="https://apps.plentysoftware.org/messages/"><img src="https://apps.plentysoftware.org/brand/icons/messages.svg" width="52" alt="Plenty Messages" title="Plenty Messages"></a> <a href="https://apps.plentysoftware.org/contacts/"><img src="https://apps.plentysoftware.org/brand/icons/contacts.svg" width="52" alt="Plenty Contacts" title="Plenty Contacts"></a> <a href="https://apps.plentysoftware.org/calendar/"><img src="https://apps.plentysoftware.org/brand/icons/calendar.svg" width="52" alt="Plenty Calendar" title="Plenty Calendar"></a> <a href="https://apps.plentysoftware.org/notes/"><img src="https://apps.plentysoftware.org/brand/icons/notes.svg" width="52" alt="Plenty Notes" title="Plenty Notes"></a> <a href="https://apps.plentysoftware.org/to-do/"><img src="https://apps.plentysoftware.org/brand/icons/to-do.svg" width="52" alt="Plenty To Do" title="Plenty To Do"></a> <a href="https://apps.plentysoftware.org/clock/"><img src="https://apps.plentysoftware.org/brand/icons/clock.svg" width="52" alt="Plenty Clock" title="Plenty Clock"></a> <a href="https://apps.plentysoftware.org/calculator/"><img src="https://apps.plentysoftware.org/brand/icons/calculator.svg" width="52" alt="Plenty Calculator" title="Plenty Calculator"></a> <a href="https://apps.plentysoftware.org/voice-recorder/"><img src="https://apps.plentysoftware.org/brand/icons/voice-recorder.svg" width="52" alt="Plenty Voice Recorder" title="Plenty Voice Recorder"></a> <a href="https://apps.plentysoftware.org/wallet/"><img src="https://apps.plentysoftware.org/brand/icons/wallet.svg" width="52" alt="Plenty Wallet" title="Plenty Wallet"></a> <a href="https://apps.plentysoftware.org/music/"><img src="https://apps.plentysoftware.org/brand/icons/music.svg" width="52" alt="Plenty Music" title="Plenty Music"></a> <a href="https://apps.plentysoftware.org/recipes/"><img src="https://apps.plentysoftware.org/brand/icons/recipes.svg" width="52" alt="Plenty Recipes" title="Plenty Recipes"></a> <a href="https://apps.plentysoftware.org/files/"><img src="https://apps.plentysoftware.org/brand/icons/files.svg" width="52" alt="Plenty Files" title="Plenty Files"></a> <a href="https://apps.plentysoftware.org/weather/"><img src="https://apps.plentysoftware.org/brand/icons/weather.svg" width="52" alt="Plenty Weather" title="Plenty Weather"></a> <a href="https://apps.plentysoftware.org/warranty/"><img src="https://apps.plentysoftware.org/brand/icons/warranty.svg" width="52" alt="Plenty Warranty" title="Plenty Warranty"></a> <a href="https://apps.plentysoftware.org/gallery/"><img src="https://apps.plentysoftware.org/brand/icons/gallery.svg" width="52" alt="Plenty Gallery" title="Plenty Gallery"></a> <a href="https://apps.plentysoftware.org/mail/"><img src="https://apps.plentysoftware.org/brand/icons/mail.svg" width="52" alt="Plenty Mail" title="Plenty Mail"></a> <a href="https://apps.plentysoftware.org/maps/"><img src="https://apps.plentysoftware.org/brand/icons/maps.svg" width="52" alt="Plenty Maps" title="Plenty Maps"></a> <a href="https://apps.plentysoftware.org/connect/"><img src="https://apps.plentysoftware.org/brand/icons/connect.svg" width="52" alt="Plenty Connect" title="Plenty Connect"></a></p>

<p align="center"><a href="https://apps.plentysoftware.org/">See all the apps</a> · <a href="https://github.com/plentysoftware/plenty-apps">The shared code</a></p>

## Licence

GPL-3.0. See [LICENSE](LICENSE).
