# What Plenty Plants uses on Plenty Connect

Everything here is in Plenty Connect 0.20.0. With an older server the app keeps everything on the phone and says
so: Settings › Plenty Connect shows *"Your Plenty Connect server needs an update before it can keep plants"*, the
"Your Plenty Connect server" identify source and soil sensors quietly do nothing, and AI on the server says it can't
be reached. The app finds out what the server has from `GET /api/v1/hello` (`collections`, `features`), never from
its version number.

Errors are said in plain words: `429 slow` (each person's fair share of the household's identifications and AI),
`503 plantnet-limit`, `502 plantnet-key`, `403 ha-access` (an admin hasn't given you Home Assistant), and the sync
errors `full`, `too-big` and `private-only` (the home or plant stays on the phone and goes again).

## 1. Two new collections (sync)

Add to `COLLECTIONS` in `src/store.mjs`:

```js
planthomes: 'Plant homes and spots',
plants: 'Plants and their care journals',
```

The app checks `collections` in `GET /api/v1/hello` and only syncs when both are listed.

Records use the normal sync rules (`/api/v1/sync`, ConnectPush, ConnectPull, ConnectRestore, last change wins for
edits). Sharing is `household` by default, or `private` (Settings › Plants and care › Who sees new plants), and any
plant or home can be shared with some people instead, each able to change it or only see it (Share with someone).
Every field is always sent (an empty value rather than a missing key), so a field taken off a plant is taken off on
the server too.

**`planthomes`**: one record per home.

```json
{
  "name": "Home",
  "place": "Bohle Plains, Queensland",
  "lat": -19.31, "lon": 146.69,
  "climate": "tropical",
  "spots": [
    { "id": "…", "name": "Lounge", "light": "medium", "outdoors": false, "lux": 1800, "luxAt": 1764900000000 }
  ],
  "created": 1764900000000, "changed": 1764900000000
}
```

**`plants`**: one record per plant, with its care journal.

```json
{
  "name": "Monstera",
  "scientific": "Monstera deliciosa",
  "family": "Araceae",
  "homeId": "<the home's record id>",
  "spotId": "<a spot id inside that home>",
  "status": "growing",
  "careKey": "monstera",
  "every": { "water": 7, "fertilise": 28 },
  "last": { "water": 1764900000000 },
  "snoozed": {},
  "toxicity": "toxic", "toxicNote": "…",
  "lightNeed": "bright", "potCm": 20, "notes": "",
  "photos": ["<file hash>", "…"],
  "log": [ { "id": "…", "kind": "water", "at": 1764900000000, "by": "Declan", "text": "", "photo": "<file hash or empty>" } ],
  "parentId": "<another plant's record id, for cuttings>",
  "sensor": "sensor.monstera_soil_moisture", "dryBelow": 25,
  "checkAt": 0, "checkWhy": "",
  "created": 1764900000000, "changed": 1764900000000
}
```

Photos go up through the existing `POST /api/v1/files` and are referenced by hash, like recipe photos.

Suggested web page listing (`/api/v1/web/list/plants`): the `name`, with `scientific` under it.

## 2. `POST /api/v1/plants/identify` (optional)

For a plant identifier running on the server (a bigger model than the phone's, or a proxy to Pl@ntNet with one
household key). Signed phone request, like every other app call.

Request:

```json
{ "images": ["<base64 JPEG>", "…"], "organs": ["leaf", "flower", "auto"] }
```

Up to 5 images, each at most 1280 px on the long side.

Answer:

```json
{ "results": [ { "scientific": "Monstera deliciosa", "common": "Monstera", "family": "Araceae", "score": 0.91 } ] }
```

Any error (including 404 on an older server) and the app leaves this source out without a message.

## 3. `POST /api/v1/plants/ai` (optional)

For a household AI on the server (for example Ollama), so phones don't each need a key.

Request:

```json
{ "prompt": "…", "image": "<base64 JPEG, optional>" }
```

Answer:

```json
{ "text": "A short answer in plain words." }
```

## 4. `GET /api/v1/plants/sensors` (Home Assistant soil moisture)

The server already holds Home Assistant's address and token for Plenty To Do. This lists the household's soil
moisture sensors so a plant can be watered by its sensor instead of a schedule.

Answer:

```json
{ "sensors": [ { "entity": "sensor.monstera_soil_moisture", "name": "Monstera soil", "value": 31 } ] }
```

Suggested selection: entities with `device_class: moisture` and unit `%`, only for people allowed to use Home
Assistant (`ha.canUse(person)`). A 404 shows *"Your Plenty Connect server needs an update for soil sensors"*; an
empty list shows *"No soil moisture sensors found"*. The phone caches the answer for 15 minutes.
