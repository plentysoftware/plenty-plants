# Screen check: org.plentysoftware.plants.debug

## Problems

- Nothing happened after tapping **Settings > Notifications > Show today's reminder now**
- CRASH after tapping **Settings > Privacy and security > App lock, Off**
```
.view.ViewRootImpl$TraversalRunnable.run(ViewRootImpl.java:9305)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.view.Choreographer$CallbackRecord.run(Choreographer.java:1339)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.view.Choreographer$CallbackRecord.run(Choreographer.java:1348)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.view.Choreographer.doCallbacks(Choreographer.java:952)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.view.Choreographer.doFrame(Choreographer.java:882)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.view.Choreographer$FrameDisplayEventReceiver.run(Choreographer.java:1322)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.os.Handler.handleCallback(Handler.java:958)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.os.Handler.dispatchMessage(Handler.java:99)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.os.Looper.loopOnce(Looper.java:205)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.os.Looper.loop(Looper.java:294)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at android.app.ActivityThread.main(ActivityThread.java:8177)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at java.lang.reflect.Method.invoke(Native Method)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at com.android.internal.os.RuntimeInit$MethodAndArgsCaller.run(RuntimeInit.java:552)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at com.android.internal.os.ZygoteInit.main(ZygoteInit.java:971)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: Caused by: java.lang.NoClassDefFoundError: Failed resolution of: Landroid/support/v4/content/ContextCompat;
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at com.andrognito.patternlockview.utils.ResourceUtils.getColor(ResourceUtils.java:41)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at com.andrognito.patternlockview.PatternLockView.<init>(PatternLockView.java:180)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	... 69 more
12-06 06:10:46.044  6415  6415 E AndroidRuntime: Caused by: java.lang.ClassNotFoundException: Didn't find class "android.support.v4.content.ContextCompat" on path: DexPathList[[zip file "/data/app/~~yIp8Xg-WWUFAQWTHUaFVLQ==/org.plentysoftware.plants.debug-OapeHPKKI0XlbBLud3cTug==/base.apk"],nativeLibraryDirectories=[/data/app/~~yIp8Xg-WWUFAQWTHUaFVLQ==/org.plentysoftware.plants.debug-OapeHPKKI0XlbBLud3cTug==/lib/x86_64, /data/app/~~yIp8Xg-WWUFAQWTHUaFVLQ==/org.plentysoftware.plants.debug-OapeHPKKI0XlbBLud3cTug==/base.apk!/lib/x86_64, /system/lib64, /system_ext/lib64]]
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at dalvik.system.BaseDexClassLoader.findClass(BaseDexClassLoader.java:259)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at java.lang.ClassLoader.loadClass(ClassLoader.java:379)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	at java.lang.ClassLoader.loadClass(ClassLoader.java:312)
12-06 06:10:46.044  6415  6415 E AndroidRuntime: 	... 71 more

```
- Nothing happened after tapping **Settings > Search your plants**
- Nothing happened after tapping **Settings > All spots**
Screen: small-phone, 720x1280


## light


![light: first open 1](shots/001-light-first-open-1.png)  
light: first open 1

![light: first open 2](shots/002-light-first-open-2.png)  
light: first open 2

![light: first open 3](shots/003-light-first-open-3.png)  
light: first open 3

![light: first open 4](shots/004-light-first-open-4.png)  
light: first open 4

![light: first open 5](shots/005-light-first-open-5.png)  
light: first open 5

- test data from tools/screens_seed.sh: added

![light: main screen](shots/006-light-main-screen.png)  
light: main screen

![light: main screen: Boston fern. Water · Bedroom · 1 day late](shots/007-light-main-screen-boston-fern-water-bedroom-1-day-late.png)  
light: main screen: Boston fern. Water · Bedroom · 1 day late

- light: main screen: opened Boston fern. Water · Bedroom · 1 day late

![light: main screen: Boston fern. Water · Bedroom · 1 day late > Edit (changed)](shots/008-light-main-screen-boston-fern-water-bedroom-1-day-late-edit-.png)  
light: main screen: Boston fern. Water · Bedroom · 1 day late > Edit (changed)

![light: main screen: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)](shots/009-light-main-screen-boston-fern-water-bedroom-1-day-late-share.png)  
light: main screen: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)

![light: main screen: Boston fern. Water · Bedroom · 1 day late > More (changed)](shots/010-light-main-screen-boston-fern-water-bedroom-1-day-late-more-.png)  
light: main screen: Boston fern. Water · Bedroom · 1 day late > More (changed)

![light: main screen: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)](shots/011-light-main-screen-boston-fern-water-bedroom-1-day-late-add-a.png)  
light: main screen: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)

![light: main screen: Monstera. Water · Lounge · 1 day late](shots/012-light-main-screen-monstera-water-lounge-1-day-late.png)  
light: main screen: Monstera. Water · Lounge · 1 day late

- light: main screen: opened Monstera. Water · Lounge · 1 day late

![light: main screen: Monstera. Water · Lounge · 1 day late > Edit (changed)](shots/013-light-main-screen-monstera-water-lounge-1-day-late-edit-chan.png)  
light: main screen: Monstera. Water · Lounge · 1 day late > Edit (changed)

![light: main screen: Monstera. Water · Lounge · 1 day late > Share with someone (changed)](shots/014-light-main-screen-monstera-water-lounge-1-day-late-share-wit.png)  
light: main screen: Monstera. Water · Lounge · 1 day late > Share with someone (changed)

![light: main screen: Monstera. Water · Lounge · 1 day late > More (changed)](shots/015-light-main-screen-monstera-water-lounge-1-day-late-more-chan.png)  
light: main screen: Monstera. Water · Lounge · 1 day late > More (changed)

![light: main screen: Monstera. Water · Lounge · 1 day late > Add a photo (changed)](shots/016-light-main-screen-monstera-water-lounge-1-day-late-add-a-pho.png)  
light: main screen: Monstera. Water · Lounge · 1 day late > Add a photo (changed)

![light: tab Today, tab 1 of 4](shots/017-light-tab-today-tab-1-of-4.png)  
light: tab Today, tab 1 of 4

![light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late](shots/018-light-tab-today-tab-1-of-4-boston-fern-water-bedroom-1-day-l.png)  
light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late

- light: tab Today, tab 1 of 4: opened Boston fern. Water · Bedroom · 1 day late

![light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Edit (changed)](shots/019-light-tab-today-tab-1-of-4-boston-fern-water-bedroom-1-day-l.png)  
light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Edit (changed)

![light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)](shots/020-light-tab-today-tab-1-of-4-boston-fern-water-bedroom-1-day-l.png)  
light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)

![light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > More (changed)](shots/021-light-tab-today-tab-1-of-4-boston-fern-water-bedroom-1-day-l.png)  
light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > More (changed)

![light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)](shots/022-light-tab-today-tab-1-of-4-boston-fern-water-bedroom-1-day-l.png)  
light: tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)

![light: tab Plants, tab 2 of 4](shots/023-light-tab-plants-tab-2-of-4.png)  
light: tab Plants, tab 2 of 4

![light: tab Plants, tab 2 of 4: Basil. Home. Needs care](shots/024-light-tab-plants-tab-2-of-4-basil-home-needs-care.png)  
light: tab Plants, tab 2 of 4: Basil. Home. Needs care

- light: tab Plants, tab 2 of 4: opened Basil. Home. Needs care

![light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Edit (changed)](shots/025-light-tab-plants-tab-2-of-4-basil-home-needs-care-edit-chang.png)  
light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Edit (changed)

![light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Share with someone (changed)](shots/026-light-tab-plants-tab-2-of-4-basil-home-needs-care-share-with.png)  
light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Share with someone (changed)

![light: tab Plants, tab 2 of 4: Basil. Home. Needs care > More (changed)](shots/027-light-tab-plants-tab-2-of-4-basil-home-needs-care-more-chang.png)  
light: tab Plants, tab 2 of 4: Basil. Home. Needs care > More (changed)

![light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Add a photo (changed)](shots/028-light-tab-plants-tab-2-of-4-basil-home-needs-care-add-a-phot.png)  
light: tab Plants, tab 2 of 4: Basil. Home. Needs care > Add a photo (changed)

![light: tab Scan, tab 3 of 4](shots/029-light-tab-scan-tab-3-of-4.png)  
light: tab Scan, tab 3 of 4

![light: tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it](shots/030-light-tab-scan-tab-3-of-4-diagnose-a-plant-work-out-what-s-w.png)  
light: tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it

- light: tab Scan, tab 3 of 4: opened Diagnose a plant. Work out what's wrong and how to fix it

![light: tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it > A plant that isn't in my list (changed)](shots/031-light-tab-scan-tab-3-of-4-diagnose-a-plant-work-out-what-s-w.png)  
light: tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it > A plant that isn't in my list (changed)

![light: tab Tools, tab 4 of 4](shots/032-light-tab-tools-tab-4-of-4.png)  
light: tab Tools, tab 4 of 4

![light: tab Tools, tab 4 of 4: Light meter](shots/033-light-tab-tools-tab-4-of-4-light-meter.png)  
light: tab Tools, tab 4 of 4: Light meter

- light: tab Tools, tab 4 of 4: opened Light meter

![light: top bar Light meter](shots/034-light-top-bar-light-meter.png)  
light: top bar Light meter

![light: top bar Water calculator](shots/035-light-top-bar-water-calculator.png)  
light: top bar Water calculator

![light: top bar Repot checker](shots/036-light-top-bar-repot-checker.png)  
light: top bar Repot checker

![light: settings](shots/037-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/038-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

![Settings > Plenty Connect > Scan the QR code](shots/039-settings-plenty-connect-scan-the-qr-code.png)  
Settings > Plenty Connect > Scan the QR code

- Settings > Plenty Connect > Scan the QR code: opened a new screen or dialog

![Settings > Plenty Connect > About Scan the QR code](shots/040-settings-plenty-connect-about-scan-the-qr-code.png)  
Settings > Plenty Connect > About Scan the QR code

- Settings > Plenty Connect > About Scan the QR code: opened a new screen or dialog

![Settings > Plenty Connect > Paste a join link](shots/041-settings-plenty-connect-paste-a-join-link.png)  
Settings > Plenty Connect > Paste a join link

- Settings > Plenty Connect > Paste a join link: opened a new screen or dialog

![Settings > Other ways to sync](shots/042-settings-other-ways-to-sync.png)  
Settings > Other ways to sync

- Settings > Other ways to sync: opened a new screen or dialog

![Settings > Other ways to sync > Sync with your other phone, Off](shots/043-settings-other-ways-to-sync-sync-with-your-other-phone-off.png)  
Settings > Other ways to sync > Sync with your other phone, Off

- Settings > Other ways to sync > Sync with your other phone, Off: opened a new screen or dialog

![Settings > Other ways to sync > About Sync with your other phone](shots/044-settings-other-ways-to-sync-about-sync-with-your-other-phone.png)  
Settings > Other ways to sync > About Sync with your other phone

- Settings > Other ways to sync > About Sync with your other phone: opened a new screen or dialog

![Settings > Other ways to sync > Sync through a folder, Off](shots/045-settings-other-ways-to-sync-sync-through-a-folder-off.png)  
Settings > Other ways to sync > Sync through a folder, Off

- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen or dialog

![Settings > Other ways to sync > About Sync through a folder](shots/046-settings-other-ways-to-sync-about-sync-through-a-folder.png)  
Settings > Other ways to sync > About Sync through a folder

- Settings > Other ways to sync > About Sync through a folder: opened a new screen or dialog

![Settings > Your data](shots/047-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen or dialog

![Settings > Your data > Choose what to export](shots/048-settings-your-data-choose-what-to-export.png)  
Settings > Your data > Choose what to export

- Settings > Your data > Choose what to export: opened a new screen or dialog

![Settings > Your data > About Choose what to export](shots/049-settings-your-data-about-choose-what-to-export.png)  
Settings > Your data > About Choose what to export

- Settings > Your data > About Choose what to export: opened a new screen or dialog

- Settings > Your data > Choose what to import: opened another app (com.google.android.documentsui)

![Settings > Your data > About Choose what to import](shots/050-settings-your-data-about-choose-what-to-import.png)  
Settings > Your data > About Choose what to import

- Settings > Your data > About Choose what to import: opened a new screen or dialog

![Settings > Your data > Move to a new phone](shots/051-settings-your-data-move-to-a-new-phone.png)  
Settings > Your data > Move to a new phone

- Settings > Your data > Move to a new phone: opened a new screen or dialog

![Settings > Your data > About Move to a new phone](shots/052-settings-your-data-about-move-to-a-new-phone.png)  
Settings > Your data > About Move to a new phone

- Settings > Your data > About Move to a new phone: opened a new screen or dialog

![Settings > Your data > What's stored](shots/053-settings-your-data-what-s-stored.png)  
Settings > Your data > What's stored

- Settings > Your data > What's stored: opened a new screen or dialog

![Settings > Your data > About What's stored](shots/054-settings-your-data-about-what-s-stored.png)  
Settings > Your data > About What's stored

- Settings > Your data > About What's stored: opened a new screen or dialog

![Settings > Recycle bin](shots/055-settings-recycle-bin.png)  
Settings > Recycle bin

- Settings > Recycle bin: opened a new screen or dialog

![Settings > Homes and spots](shots/056-settings-homes-and-spots.png)  
Settings > Homes and spots

- Settings > Homes and spots: opened a new screen or dialog

![Settings > Homes and spots > Edit Home](shots/057-settings-homes-and-spots-edit-home.png)  
Settings > Homes and spots > Edit Home

- Settings > Homes and spots > Edit Home: opened a new screen or dialog

![Settings > Homes and spots > Lounge · 3200 lux](shots/058-settings-homes-and-spots-lounge-3200-lux.png)  
Settings > Homes and spots > Lounge · 3200 lux

- Settings > Homes and spots > Lounge · 3200 lux: opened a new screen or dialog

![Settings > Homes and spots > Bedroom · Medium light](shots/059-settings-homes-and-spots-bedroom-medium-light.png)  
Settings > Homes and spots > Bedroom · Medium light

- Settings > Homes and spots > Bedroom · Medium light: opened a new screen or dialog

![Settings > Homes and spots > Back patio · Full sun · Outdoors](shots/060-settings-homes-and-spots-back-patio-full-sun-outdoors.png)  
Settings > Homes and spots > Back patio · Full sun · Outdoors

- Settings > Homes and spots > Back patio · Full sun · Outdoors: opened a new screen or dialog

![Settings > Homes and spots > + Add a spot](shots/061-settings-homes-and-spots-add-a-spot.png)  
Settings > Homes and spots > + Add a spot

- Settings > Homes and spots > + Add a spot: opened a new screen or dialog

![Settings > Homes and spots > Add a home](shots/062-settings-homes-and-spots-add-a-home.png)  
Settings > Homes and spots > Add a home

- Settings > Homes and spots > Add a home: opened a new screen or dialog

![Settings > Plants and care](shots/063-settings-plants-and-care.png)  
Settings > Plants and care

- Settings > Plants and care: opened a new screen or dialog

- Settings > Plants and care > Follow the seasons: changed something on the page

![Settings > Plants and care > Follow the seasons (changed)](shots/064-settings-plants-and-care-follow-the-seasons-changed.png)  
Settings > Plants and care > Follow the seasons (changed)

![Settings > Plants and care > About Follow the seasons](shots/065-settings-plants-and-care-about-follow-the-seasons.png)  
Settings > Plants and care > About Follow the seasons

- Settings > Plants and care > About Follow the seasons: opened a new screen or dialog

- Settings > Plants and care > Follow the weather: changed something on the page

![Settings > Plants and care > Follow the weather (changed)](shots/066-settings-plants-and-care-follow-the-weather-changed.png)  
Settings > Plants and care > Follow the weather (changed)

![Settings > Plants and care > About Follow the weather](shots/067-settings-plants-and-care-about-follow-the-weather.png)  
Settings > Plants and care > About Follow the weather

- Settings > Plants and care > About Follow the weather: opened a new screen or dialog

![Settings > Plants and care > Rain that counts as a watering, 0.2 in](shots/068-settings-plants-and-care-rain-that-counts-as-a-watering-0-2-.png)  
Settings > Plants and care > Rain that counts as a watering, 0.2 in

- Settings > Plants and care > Rain that counts as a watering, 0.2 in: opened a new screen or dialog

![Settings > Plants and care > About Rain that counts as a watering](shots/069-settings-plants-and-care-about-rain-that-counts-as-a-waterin.png)  
Settings > Plants and care > About Rain that counts as a watering

- Settings > Plants and care > About Rain that counts as a watering: opened a new screen or dialog

![Settings > Plants and care > A hot day, 91°](shots/070-settings-plants-and-care-a-hot-day-91.png)  
Settings > Plants and care > A hot day, 91°

- Settings > Plants and care > A hot day, 91°: opened a new screen or dialog

![Settings > Plants and care > About A hot day](shots/071-settings-plants-and-care-about-a-hot-day.png)  
Settings > Plants and care > About A hot day

- Settings > Plants and care > About A hot day: opened a new screen or dialog

- Settings > Plants and care > Dogs: changed something on the page

![Settings > Plants and care > Dogs (changed)](shots/072-settings-plants-and-care-dogs-changed.png)  
Settings > Plants and care > Dogs (changed)

- Settings > Plants and care > Cats: changed something on the page

![Settings > Plants and care > Cats (changed)](shots/073-settings-plants-and-care-cats-changed.png)  
Settings > Plants and care > Cats (changed)

- Settings > Plants and care > Young kids: changed something on the page

![Settings > Plants and care > Young kids (changed)](shots/074-settings-plants-and-care-young-kids-changed.png)  
Settings > Plants and care > Young kids (changed)

![Settings > Plants and care > Who sees new plants, The household](shots/075-settings-plants-and-care-who-sees-new-plants-the-household.png)  
Settings > Plants and care > Who sees new plants, The household

- Settings > Plants and care > Who sees new plants, The household: opened a new screen or dialog

![Settings > Plants and care > About Who sees new plants](shots/076-settings-plants-and-care-about-who-sees-new-plants.png)  
Settings > Plants and care > About Who sees new plants

- Settings > Plants and care > About Who sees new plants: opened a new screen or dialog

![Settings > Plants and care > Your name in the journal, Not set](shots/077-settings-plants-and-care-your-name-in-the-journal-not-set.png)  
Settings > Plants and care > Your name in the journal, Not set

- Settings > Plants and care > Your name in the journal, Not set: opened a new screen or dialog

![Settings > Plants and care > About Your name in the journal](shots/078-settings-plants-and-care-about-your-name-in-the-journal.png)  
Settings > Plants and care > About Your name in the journal

- Settings > Plants and care > About Your name in the journal: opened a new screen or dialog

![Settings > Plants and care > Sort plants by, Needs care first](shots/079-settings-plants-and-care-sort-plants-by-needs-care-first.png)  
Settings > Plants and care > Sort plants by, Needs care first

- Settings > Plants and care > Sort plants by, Needs care first: opened a new screen or dialog

![Settings > Sources and AI](shots/080-settings-sources-and-ai.png)  
Settings > Sources and AI

- Settings > Sources and AI: opened a new screen or dialog

![Settings > Sources and AI > Identify, 1 on](shots/081-settings-sources-and-ai-identify-1-on.png)  
Settings > Sources and AI > Identify, 1 on

- Settings > Sources and AI > Identify, 1 on: opened a new screen or dialog

![Settings > Sources and AI > Diagnose, 1 on](shots/082-settings-sources-and-ai-diagnose-1-on.png)  
Settings > Sources and AI > Diagnose, 1 on

- Settings > Sources and AI > Diagnose, 1 on: opened a new screen or dialog

![Settings > Sources and AI > Plant info and care, 1 on](shots/083-settings-sources-and-ai-plant-info-and-care-1-on.png)  
Settings > Sources and AI > Plant info and care, 1 on

- Settings > Sources and AI > Plant info and care, 1 on: opened a new screen or dialog

![Settings > Sources and AI > Safety, 2 on](shots/084-settings-sources-and-ai-safety-2-on.png)  
Settings > Sources and AI > Safety, 2 on

- Settings > Sources and AI > Safety, 2 on: opened a new screen or dialog

![Settings > Sources and AI > Weather, 0 on](shots/085-settings-sources-and-ai-weather-0-on.png)  
Settings > Sources and AI > Weather, 0 on

- Settings > Sources and AI > Weather, 0 on: opened a new screen or dialog

![Settings > Sources and AI > AI write-ups, Off](shots/086-settings-sources-and-ai-ai-write-ups-off.png)  
Settings > Sources and AI > AI write-ups, Off

- Settings > Sources and AI > AI write-ups, Off: opened a new screen or dialog

![Settings > Notifications](shots/087-settings-notifications.png)  
Settings > Notifications

- Settings > Notifications: opened a new screen or dialog

- Settings > Notifications > Daily reminder: changed something on the page

![Settings > Notifications > Daily reminder (changed)](shots/088-settings-notifications-daily-reminder-changed.png)  
Settings > Notifications > Daily reminder (changed)

![Settings > Notifications > About Daily reminder](shots/089-settings-notifications-about-daily-reminder.png)  
Settings > Notifications > About Daily reminder

- Settings > Notifications > About Daily reminder: opened a new screen or dialog

![Settings > Notifications > Time, 7:00 AM](shots/090-settings-notifications-time-7-00-am.png)  
Settings > Notifications > Time, 7:00 AM

- Settings > Notifications > Time, 7:00 AM: opened a new screen or dialog

![Settings > Notifications > Away mode, Off](shots/091-settings-notifications-away-mode-off.png)  
Settings > Notifications > Away mode, Off

- Settings > Notifications > Away mode, Off: opened a new screen or dialog

![Settings > Notifications > About Away mode](shots/092-settings-notifications-about-away-mode.png)  
Settings > Notifications > About Away mode

- Settings > Notifications > About Away mode: opened a new screen or dialog

- Settings > Notifications > Show today's reminder now: **nothing happened**

![Settings > Notifications > About Show today's reminder now](shots/093-settings-notifications-about-show-today-s-reminder-now.png)  
Settings > Notifications > About Show today's reminder now

- Settings > Notifications > About Show today's reminder now: opened a new screen or dialog

- Settings > Notifications > Notification settings: opened another app (com.android.settings)

![Settings > Notifications > About Notification settings](shots/094-settings-notifications-about-notification-settings.png)  
Settings > Notifications > About Notification settings

- Settings > Notifications > About Notification settings: opened a new screen or dialog

![Settings > Permissions](shots/095-settings-permissions.png)  
Settings > Permissions

- Settings > Permissions: opened a new screen or dialog

- Settings > Permissions > Notifications, Allowed: opened another app (com.android.settings)

![Settings > Permissions > About Notifications](shots/096-settings-permissions-about-notifications.png)  
Settings > Permissions > About Notifications

- Settings > Permissions > About Notifications: opened a new screen or dialog

- Settings > Permissions > Camera, Allowed: opened another app (com.android.settings)

![Settings > Permissions > About Camera](shots/097-settings-permissions-about-camera.png)  
Settings > Permissions > About Camera

- Settings > Permissions > About Camera: opened a new screen or dialog

- Settings > Permissions > App permissions: opened another app (com.android.settings)

![Settings > Permissions > About App permissions](shots/098-settings-permissions-about-app-permissions.png)  
Settings > Permissions > About App permissions

- Settings > Permissions > About App permissions: opened a new screen or dialog

![Settings > Make it yours](shots/099-settings-make-it-yours.png)  
Settings > Make it yours

- Settings > Make it yours: opened a new screen or dialog

![Settings > Make it yours > Light or dark, Follow phone](shots/100-settings-make-it-yours-light-or-dark-follow-phone.png)  
Settings > Make it yours > Light or dark, Follow phone

- Settings > Make it yours > Light or dark, Follow phone: opened a new screen or dialog

![Settings > Make it yours > About Light or dark](shots/101-settings-make-it-yours-about-light-or-dark.png)  
Settings > Make it yours > About Light or dark

- Settings > Make it yours > About Light or dark: opened a new screen or dialog

![Settings > Make it yours > Style, Plenty](shots/102-settings-make-it-yours-style-plenty.png)  
Settings > Make it yours > Style, Plenty

- Settings > Make it yours > Style, Plenty: opened a new screen or dialog

![Settings > Make it yours > About Style](shots/103-settings-make-it-yours-about-style.png)  
Settings > Make it yours > About Style

- Settings > Make it yours > About Style: opened a new screen or dialog

- Settings > Make it yours > True black in dark mode: changed something on the page

![Settings > Make it yours > True black in dark mode (changed)](shots/104-settings-make-it-yours-true-black-in-dark-mode-changed.png)  
Settings > Make it yours > True black in dark mode (changed)

![Settings > Make it yours > About True black in dark mode](shots/105-settings-make-it-yours-about-true-black-in-dark-mode.png)  
Settings > Make it yours > About True black in dark mode

- Settings > Make it yours > About True black in dark mode: opened a new screen or dialog

- Settings > Make it yours > Use the Plenty Apps colours: changed something on the page

![Settings > Make it yours > Use the Plenty Apps colours (changed)](shots/106-settings-make-it-yours-use-the-plenty-apps-colours-changed.png)  
Settings > Make it yours > Use the Plenty Apps colours (changed)

![Settings > Make it yours > About Use the Plenty Apps colours](shots/107-settings-make-it-yours-about-use-the-plenty-apps-colours.png)  
Settings > Make it yours > About Use the Plenty Apps colours

- Settings > Make it yours > About Use the Plenty Apps colours: opened a new screen or dialog

![Settings > Make it yours > Accent colour, Orange #B04F2C](shots/108-settings-make-it-yours-accent-colour-orange-b04f2c.png)  
Settings > Make it yours > Accent colour, Orange #B04F2C

- Settings > Make it yours > Accent colour, Orange #B04F2C: opened a new screen or dialog

![Settings > Make it yours > About Accent colour](shots/109-settings-make-it-yours-about-accent-colour.png)  
Settings > Make it yours > About Accent colour

- Settings > Make it yours > About Accent colour: opened a new screen or dialog

![Settings > Make it yours > Theme colour, Green #2D6A45](shots/110-settings-make-it-yours-theme-colour-green-2d6a45.png)  
Settings > Make it yours > Theme colour, Green #2D6A45

- Settings > Make it yours > Theme colour, Green #2D6A45: opened a new screen or dialog

![Settings > Make it yours > About Theme colour](shots/111-settings-make-it-yours-about-theme-colour.png)  
Settings > Make it yours > About Theme colour

- Settings > Make it yours > About Theme colour: opened a new screen or dialog

![Settings > Make it yours > Corners, Round](shots/112-settings-make-it-yours-corners-round.png)  
Settings > Make it yours > Corners, Round

- Settings > Make it yours > Corners, Round: opened a new screen or dialog

![Settings > Make it yours > About Corners](shots/113-settings-make-it-yours-about-corners.png)  
Settings > Make it yours > About Corners

- Settings > Make it yours > About Corners: opened a new screen or dialog

![Settings > Make it yours > Spacing, Normal](shots/114-settings-make-it-yours-spacing-normal.png)  
Settings > Make it yours > Spacing, Normal

- Settings > Make it yours > Spacing, Normal: opened a new screen or dialog

![Settings > Make it yours > About Spacing](shots/115-settings-make-it-yours-about-spacing.png)  
Settings > Make it yours > About Spacing

- Settings > Make it yours > About Spacing: opened a new screen or dialog

![Settings > Make it yours > Names under the tabs, Always](shots/116-settings-make-it-yours-names-under-the-tabs-always.png)  
Settings > Make it yours > Names under the tabs, Always

- Settings > Make it yours > Names under the tabs, Always: opened a new screen or dialog

![Settings > Make it yours > About Names under the tabs](shots/117-settings-make-it-yours-about-names-under-the-tabs.png)  
Settings > Make it yours > About Names under the tabs

- Settings > Make it yours > About Names under the tabs: opened a new screen or dialog

![Settings > Accessibility](shots/118-settings-accessibility.png)  
Settings > Accessibility

- Settings > Accessibility: opened a new screen or dialog

- Settings > Accessibility > Bold text: changed something on the page

![Settings > Accessibility > Bold text (changed)](shots/119-settings-accessibility-bold-text-changed.png)  
Settings > Accessibility > Bold text (changed)

![Settings > Accessibility > About Bold text](shots/120-settings-accessibility-about-bold-text.png)  
Settings > Accessibility > About Bold text

- Settings > Accessibility > About Bold text: opened a new screen or dialog

- Settings > Accessibility > High contrast: changed something on the page

![Settings > Accessibility > High contrast (changed)](shots/121-settings-accessibility-high-contrast-changed.png)  
Settings > Accessibility > High contrast (changed)

![Settings > Accessibility > About High contrast](shots/122-settings-accessibility-about-high-contrast.png)  
Settings > Accessibility > About High contrast

- Settings > Accessibility > About High contrast: opened a new screen or dialog

- Settings > Accessibility > Easier reading spacing: changed something on the page

![Settings > Accessibility > Easier reading spacing (changed)](shots/123-settings-accessibility-easier-reading-spacing-changed.png)  
Settings > Accessibility > Easier reading spacing (changed)

![Settings > Accessibility > About Easier reading spacing](shots/124-settings-accessibility-about-easier-reading-spacing.png)  
Settings > Accessibility > About Easier reading spacing

- Settings > Accessibility > About Easier reading spacing: opened a new screen or dialog

- Settings > Accessibility > Show ticks on switches: changed something on the page

![Settings > Accessibility > Show ticks on switches (changed)](shots/125-settings-accessibility-show-ticks-on-switches-changed.png)  
Settings > Accessibility > Show ticks on switches (changed)

![Settings > Accessibility > About Show ticks on switches](shots/126-settings-accessibility-about-show-ticks-on-switches.png)  
Settings > Accessibility > About Show ticks on switches

- Settings > Accessibility > About Show ticks on switches: opened a new screen or dialog

- Settings > Accessibility > Bigger buttons: changed something on the page

![Settings > Accessibility > Bigger buttons (changed)](shots/127-settings-accessibility-bigger-buttons-changed.png)  
Settings > Accessibility > Bigger buttons (changed)

![Settings > Accessibility > About Bigger buttons](shots/128-settings-accessibility-about-bigger-buttons.png)  
Settings > Accessibility > About Bigger buttons

- Settings > Accessibility > About Bigger buttons: opened a new screen or dialog

- Settings > Accessibility > No swiping: changed something on the page

![Settings > Accessibility > No swiping (changed)](shots/129-settings-accessibility-no-swiping-changed.png)  
Settings > Accessibility > No swiping (changed)

![Settings > Accessibility > About No swiping](shots/130-settings-accessibility-about-no-swiping.png)  
Settings > Accessibility > About No swiping

- Settings > Accessibility > About No swiping: opened a new screen or dialog

- Settings > Accessibility > Less motion: changed something on the page

![Settings > Accessibility > Less motion (changed)](shots/131-settings-accessibility-less-motion-changed.png)  
Settings > Accessibility > Less motion (changed)

![Settings > Accessibility > About Less motion](shots/132-settings-accessibility-about-less-motion.png)  
Settings > Accessibility > About Less motion

- Settings > Accessibility > About Less motion: opened a new screen or dialog

- Settings > Accessibility > Messages stay longer: changed something on the page

![Settings > Accessibility > Messages stay longer (changed)](shots/133-settings-accessibility-messages-stay-longer-changed.png)  
Settings > Accessibility > Messages stay longer (changed)

![Settings > Accessibility > About Messages stay longer](shots/134-settings-accessibility-about-messages-stay-longer.png)  
Settings > Accessibility > About Messages stay longer

- Settings > Accessibility > About Messages stay longer: opened a new screen or dialog

- Settings > Accessibility > Phone's accessibility settings: opened another app (com.android.settings)

![Settings > Language and region](shots/135-settings-language-and-region.png)  
Settings > Language and region

- Settings > Language and region: opened a new screen or dialog

![Settings > Language and region > Language, English](shots/136-settings-language-and-region-language-english.png)  
Settings > Language and region > Language, English

- Settings > Language and region > Language, English: opened a new screen or dialog

![Settings > Language and region > About Language](shots/137-settings-language-and-region-about-language.png)  
Settings > Language and region > About Language

- Settings > Language and region > About Language: opened a new screen or dialog

![Settings > Language and region > Region, As the phone: United States](shots/138-settings-language-and-region-region-as-the-phone-united-stat.png)  
Settings > Language and region > Region, As the phone: United States

- Settings > Language and region > Region, As the phone: United States: opened a new screen or dialog

![Settings > Language and region > About Region](shots/139-settings-language-and-region-about-region.png)  
Settings > Language and region > About Region

- Settings > Language and region > About Region: opened a new screen or dialog

![Settings > Language and region > Format](shots/140-settings-language-and-region-format.png)  
Settings > Language and region > Format

- Settings > Language and region > Format: opened a new screen or dialog

![Settings > Format](shots/141-settings-format.png)  
Settings > Format

- Settings > Format: opened a new screen or dialog

![Settings > Format > Units, Region default: Imperial](shots/142-settings-format-units-region-default-imperial.png)  
Settings > Format > Units, Region default: Imperial

- Settings > Format > Units, Region default: Imperial: opened a new screen or dialog

![Settings > Format > About Units](shots/143-settings-format-about-units.png)  
Settings > Format > About Units

- Settings > Format > About Units: opened a new screen or dialog

![Settings > Format > Temperature, Region default: Fahrenheit (°F)](shots/144-settings-format-temperature-region-default-fahrenheit-f.png)  
Settings > Format > Temperature, Region default: Fahrenheit (°F)

- Settings > Format > Temperature, Region default: Fahrenheit (°F): opened a new screen or dialog

![Settings > Format > About Temperature](shots/145-settings-format-about-temperature.png)  
Settings > Format > About Temperature

- Settings > Format > About Temperature: opened a new screen or dialog

![Settings > Format > Currency, Region default: US Dollar (USD)](shots/146-settings-format-currency-region-default-us-dollar-usd.png)  
Settings > Format > Currency, Region default: US Dollar (USD)

- Settings > Format > Currency, Region default: US Dollar (USD): opened a new screen or dialog

![Settings > Format > About Currency](shots/147-settings-format-about-currency.png)  
Settings > Format > About Currency

- Settings > Format > About Currency: opened a new screen or dialog

![Settings > Format > Date format, Region default: 12/06/2026](shots/148-settings-format-date-format-region-default-12-06-2026.png)  
Settings > Format > Date format, Region default: 12/06/2026

- Settings > Format > Date format, Region default: 12/06/2026: opened a new screen or dialog

![Settings > Format > About Date format](shots/149-settings-format-about-date-format.png)  
Settings > Format > About Date format

- Settings > Format > About Date format: opened a new screen or dialog

![Settings > Format > Time format, Region default: 12-hour](shots/150-settings-format-time-format-region-default-12-hour.png)  
Settings > Format > Time format, Region default: 12-hour

- Settings > Format > Time format, Region default: 12-hour: opened a new screen or dialog

![Settings > Format > About Time format](shots/151-settings-format-about-time-format.png)  
Settings > Format > About Time format

- Settings > Format > About Time format: opened a new screen or dialog

![Settings > Format > First day of the week, Region default: Sunday](shots/152-settings-format-first-day-of-the-week-region-default-sunday.png)  
Settings > Format > First day of the week, Region default: Sunday

- Settings > Format > First day of the week, Region default: Sunday: opened a new screen or dialog

![Settings > Format > About First day of the week](shots/153-settings-format-about-first-day-of-the-week.png)  
Settings > Format > About First day of the week

- Settings > Format > About First day of the week: opened a new screen or dialog

![Settings > Privacy and security](shots/154-settings-privacy-and-security.png)  
Settings > Privacy and security

- Settings > Privacy and security: opened a new screen or dialog

- Settings > Privacy and security > App lock, Off: **crashed**

![Settings > Change home](shots/155-settings-change-home.png)  
Settings > Change home

- Settings > Change home: opened a new screen or dialog

![Settings > Settings](shots/156-settings-settings.png)  
Settings > Settings

- Settings > Settings: opened a new screen or dialog

![Settings > Settings > Plenty Connect](shots/157-settings-settings-plenty-connect.png)  
Settings > Settings > Plenty Connect

- Settings > Settings > Plenty Connect: opened a new screen or dialog

![Settings > Settings > Other ways to sync](shots/158-settings-settings-other-ways-to-sync.png)  
Settings > Settings > Other ways to sync

- Settings > Settings > Other ways to sync: opened a new screen or dialog

![Settings > Settings > Your data](shots/159-settings-settings-your-data.png)  
Settings > Settings > Your data

- Settings > Settings > Your data: opened a new screen or dialog

![Settings > Settings > Recycle bin](shots/160-settings-settings-recycle-bin.png)  
Settings > Settings > Recycle bin

- Settings > Settings > Recycle bin: opened a new screen or dialog

![Settings > Settings > Homes and spots](shots/161-settings-settings-homes-and-spots.png)  
Settings > Settings > Homes and spots

- Settings > Settings > Homes and spots: opened a new screen or dialog

![Settings > Settings > Plants and care](shots/162-settings-settings-plants-and-care.png)  
Settings > Settings > Plants and care

- Settings > Settings > Plants and care: opened a new screen or dialog

![Settings > Settings > Sources and AI](shots/163-settings-settings-sources-and-ai.png)  
Settings > Settings > Sources and AI

- Settings > Settings > Sources and AI: opened a new screen or dialog

![Settings > Settings > Notifications](shots/164-settings-settings-notifications.png)  
Settings > Settings > Notifications

- Settings > Settings > Notifications: opened a new screen or dialog

![Settings > Settings > Permissions](shots/165-settings-settings-permissions.png)  
Settings > Settings > Permissions

- Settings > Settings > Permissions: opened a new screen or dialog

![Settings > Settings > Make it yours](shots/166-settings-settings-make-it-yours.png)  
Settings > Settings > Make it yours

- Settings > Settings > Make it yours: opened a new screen or dialog

![Settings > Settings > Accessibility](shots/167-settings-settings-accessibility.png)  
Settings > Settings > Accessibility

- Settings > Settings > Accessibility: opened a new screen or dialog

![Settings > Settings > Language and region](shots/168-settings-settings-language-and-region.png)  
Settings > Settings > Language and region

- Settings > Settings > Language and region: opened a new screen or dialog

![Settings > Settings > Format](shots/169-settings-settings-format.png)  
Settings > Settings > Format

- Settings > Settings > Format: opened a new screen or dialog

![Settings > Settings > Privacy and security](shots/170-settings-settings-privacy-and-security.png)  
Settings > Settings > Privacy and security

- Settings > Settings > Privacy and security: opened a new screen or dialog

- Settings > Settings > Help: opened another app (com.android.chrome)

![Settings > Settings > About](shots/171-settings-settings-about.png)  
Settings > Settings > About

- Settings > Settings > About: opened a new screen or dialog

- Settings > Search your plants: **nothing happened**

- Settings > All spots: **nothing happened**

![Settings > Lounge](shots/172-settings-lounge.png)  
Settings > Lounge

- Settings > Lounge: opened a new screen or dialog

![Settings > Bedroom](shots/173-settings-bedroom.png)  
Settings > Bedroom

- Settings > Bedroom: opened a new screen or dialog


## dark (true black)


![dark (true black): first open 1](shots/174-dark-true-black-first-open-1.png)  
dark (true black): first open 1

![dark (true black): first open 2](shots/175-dark-true-black-first-open-2.png)  
dark (true black): first open 2

![dark (true black): first open 3](shots/176-dark-true-black-first-open-3.png)  
dark (true black): first open 3

![dark (true black): first open 4](shots/177-dark-true-black-first-open-4.png)  
dark (true black): first open 4

![dark (true black): first open 5](shots/178-dark-true-black-first-open-5.png)  
dark (true black): first open 5

- test data from tools/screens_seed.sh: added

![dark (true black): main screen](shots/179-dark-true-black-main-screen.png)  
dark (true black): main screen

![dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late](shots/180-dark-true-black-main-screen-boston-fern-water-bedroom-1-day-.png)  
dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late

- dark (true black): main screen: opened Boston fern. Water · Bedroom · 1 day late

![dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Edit (changed)](shots/181-dark-true-black-main-screen-boston-fern-water-bedroom-1-day-.png)  
dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Edit (changed)

![dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)](shots/182-dark-true-black-main-screen-boston-fern-water-bedroom-1-day-.png)  
dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)

![dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > More (changed)](shots/183-dark-true-black-main-screen-boston-fern-water-bedroom-1-day-.png)  
dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > More (changed)

![dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)](shots/184-dark-true-black-main-screen-boston-fern-water-bedroom-1-day-.png)  
dark (true black): main screen: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)

![dark (true black): main screen: Monstera. Water · Lounge · 1 day late](shots/185-dark-true-black-main-screen-monstera-water-lounge-1-day-late.png)  
dark (true black): main screen: Monstera. Water · Lounge · 1 day late

- dark (true black): main screen: opened Monstera. Water · Lounge · 1 day late

![dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Edit (changed)](shots/186-dark-true-black-main-screen-monstera-water-lounge-1-day-late.png)  
dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Edit (changed)

![dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Share with someone (changed)](shots/187-dark-true-black-main-screen-monstera-water-lounge-1-day-late.png)  
dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Share with someone (changed)

![dark (true black): main screen: Monstera. Water · Lounge · 1 day late > More (changed)](shots/188-dark-true-black-main-screen-monstera-water-lounge-1-day-late.png)  
dark (true black): main screen: Monstera. Water · Lounge · 1 day late > More (changed)

![dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Add a photo (changed)](shots/189-dark-true-black-main-screen-monstera-water-lounge-1-day-late.png)  
dark (true black): main screen: Monstera. Water · Lounge · 1 day late > Add a photo (changed)

![dark (true black): tab Today, tab 1 of 4](shots/190-dark-true-black-tab-today-tab-1-of-4.png)  
dark (true black): tab Today, tab 1 of 4

![dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late](shots/191-dark-true-black-tab-today-tab-1-of-4-boston-fern-water-bedro.png)  
dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late

- dark (true black): tab Today, tab 1 of 4: opened Boston fern. Water · Bedroom · 1 day late

![dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Edit (changed)](shots/192-dark-true-black-tab-today-tab-1-of-4-boston-fern-water-bedro.png)  
dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Edit (changed)

![dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)](shots/193-dark-true-black-tab-today-tab-1-of-4-boston-fern-water-bedro.png)  
dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Share with someone (changed)

![dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > More (changed)](shots/194-dark-true-black-tab-today-tab-1-of-4-boston-fern-water-bedro.png)  
dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > More (changed)

![dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)](shots/195-dark-true-black-tab-today-tab-1-of-4-boston-fern-water-bedro.png)  
dark (true black): tab Today, tab 1 of 4: Boston fern. Water · Bedroom · 1 day late > Add a photo (changed)

![dark (true black): tab Plants, tab 2 of 4](shots/196-dark-true-black-tab-plants-tab-2-of-4.png)  
dark (true black): tab Plants, tab 2 of 4

![dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care](shots/197-dark-true-black-tab-plants-tab-2-of-4-basil-home-needs-care.png)  
dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care

- dark (true black): tab Plants, tab 2 of 4: opened Basil. Home. Needs care

![dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Edit (changed)](shots/198-dark-true-black-tab-plants-tab-2-of-4-basil-home-needs-care-.png)  
dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Edit (changed)

![dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Share with someone (changed)](shots/199-dark-true-black-tab-plants-tab-2-of-4-basil-home-needs-care-.png)  
dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Share with someone (changed)

![dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > More (changed)](shots/200-dark-true-black-tab-plants-tab-2-of-4-basil-home-needs-care-.png)  
dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > More (changed)

![dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Add a photo (changed)](shots/201-dark-true-black-tab-plants-tab-2-of-4-basil-home-needs-care-.png)  
dark (true black): tab Plants, tab 2 of 4: Basil. Home. Needs care > Add a photo (changed)

![dark (true black): tab Scan, tab 3 of 4](shots/202-dark-true-black-tab-scan-tab-3-of-4.png)  
dark (true black): tab Scan, tab 3 of 4

![dark (true black): tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it](shots/203-dark-true-black-tab-scan-tab-3-of-4-diagnose-a-plant-work-ou.png)  
dark (true black): tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it

- dark (true black): tab Scan, tab 3 of 4: opened Diagnose a plant. Work out what's wrong and how to fix it

![dark (true black): tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it > A plant that isn't in my list (changed)](shots/204-dark-true-black-tab-scan-tab-3-of-4-diagnose-a-plant-work-ou.png)  
dark (true black): tab Scan, tab 3 of 4: Diagnose a plant. Work out what's wrong and how to fix it > A plant that isn't in my list (changed)

![dark (true black): tab Tools, tab 4 of 4](shots/205-dark-true-black-tab-tools-tab-4-of-4.png)  
dark (true black): tab Tools, tab 4 of 4

![dark (true black): tab Tools, tab 4 of 4: Light meter](shots/206-dark-true-black-tab-tools-tab-4-of-4-light-meter.png)  
dark (true black): tab Tools, tab 4 of 4: Light meter

- dark (true black): tab Tools, tab 4 of 4: opened Light meter

![dark (true black): top bar Light meter](shots/207-dark-true-black-top-bar-light-meter.png)  
dark (true black): top bar Light meter

![dark (true black): top bar Water calculator](shots/208-dark-true-black-top-bar-water-calculator.png)  
dark (true black): top bar Water calculator

![dark (true black): top bar Repot checker](shots/209-dark-true-black-top-bar-repot-checker.png)  
dark (true black): top bar Repot checker

![dark (true black): settings](shots/210-dark-true-black-settings.png)  
dark (true black): settings

![Settings > Plenty Connect](shots/211-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen or dialog

![Settings > Other ways to sync](shots/212-settings-other-ways-to-sync.png)  
Settings > Other ways to sync

- Settings > Other ways to sync: opened a new screen or dialog

![Settings > Your data](shots/213-settings-your-data.png)  
Settings > Your data

- Settings > Your data: opened a new screen or dialog

![Settings > Recycle bin](shots/214-settings-recycle-bin.png)  
Settings > Recycle bin

- Settings > Recycle bin: opened a new screen or dialog

![Settings > Homes and spots](shots/215-settings-homes-and-spots.png)  
Settings > Homes and spots

- Settings > Homes and spots: opened a new screen or dialog

![Settings > Plants and care](shots/216-settings-plants-and-care.png)  
Settings > Plants and care

- Settings > Plants and care: opened a new screen or dialog

![Settings > Sources and AI](shots/217-settings-sources-and-ai.png)  
Settings > Sources and AI

- Settings > Sources and AI: opened a new screen or dialog

![Settings > Notifications](shots/218-settings-notifications.png)  
Settings > Notifications

- Settings > Notifications: opened a new screen or dialog

![Settings > Permissions](shots/219-settings-permissions.png)  
Settings > Permissions

- Settings > Permissions: opened a new screen or dialog

![Settings > Make it yours](shots/220-settings-make-it-yours.png)  
Settings > Make it yours

- Settings > Make it yours: opened a new screen or dialog

![Settings > Accessibility](shots/221-settings-accessibility.png)  
Settings > Accessibility

- Settings > Accessibility: opened a new screen or dialog

![Settings > Language and region](shots/222-settings-language-and-region.png)  
Settings > Language and region

- Settings > Language and region: opened a new screen or dialog

![Settings > Format](shots/223-settings-format.png)  
Settings > Format

- Settings > Format: opened a new screen or dialog

![Settings > Privacy and security](shots/224-settings-privacy-and-security.png)  
Settings > Privacy and security

- Settings > Privacy and security: opened a new screen or dialog

- Settings > Help: opened another app (com.android.chrome)

![Settings > About](shots/225-settings-about.png)  
Settings > About

- Settings > About: opened a new screen or dialog


## The icon on the home screen


![app drawer](shots/226-app-drawer.png)  
app drawer
