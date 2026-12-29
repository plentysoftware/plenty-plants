# Household check: org.plentysoftware.plants.debug

## Problems

- The Plenty Connect app didn't join the test household
- Fresh install: 2 things from Declan's old phone didn't come back (still on the old phone's name: the app doesn't take them over with ConnectRestore yet)
- Reinstall: the new install didn't get a device of its own (it would write over the old install's things)
- Leave and join again: the app wasn't joined to Plenty Connect after the reinstall (its Plenty Connect page offers to join)
- screenshots allowed in org.plentysoftware.plants.debug before its first start (run-as)

Screen: normal, 1080x2400, text 1x (set up by the workflow)


## Plenty Connect app first


- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

![Plenty Connect app: didn't join](shots/001-plenty-connect-app-didn-t-join.png)  
Plenty Connect app: didn't join


## light


![light: first open 1](shots/002-light-first-open-1.png)  
light: first open 1

![light: main screen](shots/003-light-main-screen.png)  
light: main screen

![light: tab Today](shots/004-light-tab-today.png)  
light: tab Today

![light: tab Plants](shots/005-light-tab-plants.png)  
light: tab Plants

![light: tab Scan](shots/006-light-tab-scan.png)  
light: tab Scan

![light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it](shots/007-light-tab-scan-diagnose-a-plant-work-out-what-s-wrong-and-ho.png)  
light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it

- light: tab Scan: opened Diagnose a plant. Work out what's wrong and how to fix it

![light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it > Which plant?, A plant that isn't in my list (changed)](shots/008-light-tab-scan-diagnose-a-plant-work-out-what-s-wrong-and-ho.png)  
light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it > Which plant?, A plant that isn't in my list (changed)

![light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it > Add a photo (changed)](shots/009-light-tab-scan-diagnose-a-plant-work-out-what-s-wrong-and-ho.png)  
light: tab Scan: Diagnose a plant. Work out what's wrong and how to fix it > Add a photo (changed)

![light: tab Tools](shots/010-light-tab-tools.png)  
light: tab Tools

![light: tab Tools: Pet and kid safety](shots/011-light-tab-tools-pet-and-kid-safety.png)  
light: tab Tools: Pet and kid safety

- light: tab Tools: opened Pet and kid safety

![light: tab Tools: Pet and kid safety > Who lives here. Set who lives here to get warnings when you add a toxic plant. (changed)](shots/012-light-tab-tools-pet-and-kid-safety-who-lives-here-set-who-li.png)  
light: tab Tools: Pet and kid safety > Who lives here. Set who lives here to get warnings when you add a toxic plant. (changed)

![light: top bar Light meter](shots/013-light-top-bar-light-meter.png)  
light: top bar Light meter

![light: top bar Water calculator](shots/014-light-top-bar-water-calculator.png)  
light: top bar Water calculator

![light: top bar Repot checker](shots/015-light-top-bar-repot-checker.png)  
light: top bar Repot checker

![light: settings](shots/016-light-settings.png)  
light: settings

![Settings > Plenty Connect](shots/017-settings-plenty-connect.png)  
Settings > Plenty Connect

- Settings > Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect](shots/018-settings-plenty-connect-join-plenty-connect.png)  
Settings > Plenty Connect > Join Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect: opened a new screen

![Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect](shots/019-settings-plenty-connect-join-plenty-connect-yes-use-plenty-c.png)  
Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect

- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen


## Scenarios (checked on the server)


- first install, after the Plenty Connect app: {"devices": [["s1:FZ5ZgnEjit0ugNJPEDW-E9Dc4AN9dIWB-6b9MyiapdlkxUfwAg", "dev_EBKSbdxH.", "removed", null], ["s1:_wM76e1xOujuyBjcfSiwP2WVzEB1b2bKYewSc4-C6RsLSNoxKgg", "dev_AT561dQK.", "on", null], ["s1:48NYkLRH5zuAZpEPeXIeViNugdtnNtxYbS65oKZDBX30ycr2qmsABzrsWzFEYPf4eEytZDEO", "dev_jElletkK.", "on", null]], "records": {"planthomes": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}, "plants": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}}}

- screenshots allowed in org.plentysoftware.plants.debug before its first start (run-as)

![reinstalled: first open 1](shots/020-reinstalled-first-open-1.png)  
reinstalled: first open 1

- uninstalled and installed again: {"devices": [["s1:FZ5ZgnEjit0ugNJPEDW-E9Dc4AN9dIWB-6b9MyiapdlkxUfwAg", "dev_EBKSbdxH.", "removed", null], ["s1:_wM76e1xOujuyBjcfSiwP2WVzEB1b2bKYewSc4-C6RsLSNoxKgg", "dev_AT561dQK.", "on", null], ["s1:48NYkLRH5zuAZpEPeXIeViNugdtnNtxYbS65oKZDBX30ycr2qmsABzrsWzFEYPf4eEytZDEO", "dev_jElletkK.", "on", null]], "records": {"planthomes": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}, "plants": {"dev_AT561dQK.": 1, "dev_EBKSbdxH.": 1}}}

![reinstalled: main screen](shots/021-reinstalled-main-screen.png)  
reinstalled: main screen

![Plenty Connect page](shots/022-plenty-connect-page.png)  
Plenty Connect page

![Plenty Connect page: no Disconnect this app](shots/023-plenty-connect-page-no-disconnect-this-app.png)  
Plenty Connect page: no Disconnect this app
# The test household

- Declan (admin): the app on the emulator joins as him.
- Sam: shares a calendar (Sam's footy), a note (Holiday ideas) and a list (Camping gear) with Declan, can edit;
  keeps a diary note and a text to himself (Declan must not see them).
- The household: Family calendar (with Dinner at Nan's), School terms (a calendar link, from the server),
  Groceries shopping list, a Wi-Fi note (view only), Aunty May (a family contact), a library card in Wallet.
- Declan's old phone (removed from the server): one of each thing for every app, "From your old phone (…)". They must come back.
- Declan's work phone (still on the server): one of each, "From your other phone (…)". They stay that phone's.
- Recordings (with their audio): from the old phone, a plain one, a WAV meeting with a description, transcript and markers, a FLAC
  song idea and a 41 MB WAV lecture (sent in pieces); one from the work phone; and "Sam's voice memo" shared with Declan, view only.
- Recipes: a meal on the plan with each recipe. Warranty: a warranty. Plants: a home with a plant in it. Files: Declan's settings with two clouds, from the old phone.
- Talk: a contact, a call and a text from each phone (and the same for Contacts, Phone and Messages on their own).

## Server log
```
plenty-connect: not set up yet. Open the web page and use this setup code: TEST-HOUS-EHLD
Plenty Connect 0.35.5 on port 8787, data in /data
```
