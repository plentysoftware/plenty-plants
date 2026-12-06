package org.plentysoftware.plants

import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/** How much light a spot gets (or a plant needs), from dark to full sun. */
enum class Light(val key: String, val minLux: Int, val maxLux: Int) {
    LOW("low", 50, 800),
    MEDIUM("medium", 800, 2500),
    BRIGHT("bright", 2500, 10000),
    SUN("sun", 10000, 120000);

    companion object {
        fun of(key: String?): Light? = entries.firstOrNull { it.key == key }
        fun ofLux(lux: Int): Light = when {
            lux < 800 -> LOW
            lux < 2500 -> MEDIUM
            lux < 10000 -> BRIGHT
            else -> SUN
        }
    }
}

/** A climate, picked for each home: it sets how watering changes through the year. */
enum class Climate(val key: String) {
    TROPICAL("tropical"), SUBTROPICAL("subtropical"), TEMPERATE("temperate"), ARID("arid"), COOL("cool");

    companion object {
        fun of(key: String?): Climate = entries.firstOrNull { it.key == key } ?: TEMPERATE

        /** A first guess from how far the home is from the equator (the person can change it). */
        fun guess(lat: Double): Climate {
            val a = kotlin.math.abs(lat)
            return when {
                a < 20 -> TROPICAL
                a < 30 -> SUBTROPICAL
                a < 42 -> TEMPERATE
                else -> COOL
            }
        }
    }
}

/** A place inside a home: a room, the patio, a garden bed. */
data class Spot(
    val id: String = UUID.randomUUID().toString(),
    val name: String,
    val light: String = Light.MEDIUM.key,
    val outdoors: Boolean = false,
    /** The last light meter reading saved here (average lux), and when. */
    val lux: Int = 0,
    val luxAt: Long = 0,
) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("name", name).put("light", light).put("outdoors", outdoors)
        .put("lux", lux).put("luxAt", luxAt)

    companion object {
        fun fromJson(o: JSONObject) = Spot(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            name = o.optString("name"),
            light = o.optString("light", Light.MEDIUM.key),
            outdoors = o.optBoolean("outdoors"),
            lux = o.optInt("lux"),
            luxAt = o.optLong("luxAt"),
        )
    }
}

/** A home: your own place, a family member's, a work desk. Each has its own weather and climate. */
data class Home(
    val id: String = UUID.randomUUID().toString(),
    val name: String,
    /** The town it's in, as picked from the place search ("Bohle Plains, Queensland"). */
    val place: String = "",
    val lat: Double = 0.0,
    val lon: Double = 0.0,
    val climate: String = Climate.TEMPERATE.key,
    val spots: List<Spot> = emptyList(),
    val created: Long = System.currentTimeMillis(),
    /** When it last changed here (the last change wins between your phones). */
    val changed: Long = created,
    // Plenty Connect
    val remote: String = "",
    val rev: Long = 0,
    val dirty: Boolean = false,
    val owner: String = "",
    val share: String = "",
) {
    val hasPlace get() = lat != 0.0 || lon != 0.0
    val isMine get() = owner.isEmpty()
    fun spot(id: String?) = spots.firstOrNull { it.id == id }

    fun toJson(): JSONObject = JSONObject().put("id", id).put("name", name).put("place", place).put("lat", lat).put("lon", lon)
        .put("climate", climate).put("spots", JSONArray(spots.map { it.toJson() })).put("created", created).put("changed", changed)
        .put("remote", remote).put("rev", rev).put("dirty", dirty).put("owner", owner).put("share", share)

    companion object {
        fun fromJson(o: JSONObject) = Home(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            name = o.optString("name"),
            place = o.optString("place"),
            lat = o.optDouble("lat", 0.0).takeUnless { it.isNaN() } ?: 0.0,
            lon = o.optDouble("lon", 0.0).takeUnless { it.isNaN() } ?: 0.0,
            climate = o.optString("climate", Climate.TEMPERATE.key),
            spots = o.optJSONArray("spots")?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(Spot::fromJson) } } ?: emptyList(),
            created = o.optLong("created", System.currentTimeMillis()),
            changed = o.optLong("changed", 0).takeIf { it > 0 } ?: o.optLong("created", System.currentTimeMillis()),
            remote = o.optString("remote"),
            rev = o.optLong("rev"),
            dirty = o.optBoolean("dirty"),
            owner = o.optString("owner"),
            share = o.optString("share"),
        )
    }
}

/** The kinds of care a plant gets on a schedule. */
enum class Task(val key: String) {
    WATER("water"), FERTILISE("fertilise"), MIST("mist"), ROTATE("rotate"), REPOT("repot"), CHECK("check");

    companion object {
        fun of(key: String?) = entries.firstOrNull { it.key == key }
    }
}

/** One thing that happened to a plant: watered, fed, moved, a photo, a diagnosis. */
data class LogEntry(
    val id: String = UUID.randomUUID().toString(),
    val kind: String,
    val at: Long = System.currentTimeMillis(),
    /** Who did it ("" is you; a name came from someone else in the household). */
    val by: String = "",
    val text: String = "",
    val photo: String = "",
) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("kind", kind).put("at", at).put("by", by).put("text", text).put("photo", photo)

    companion object {
        const val WATER = "water"
        const val FERTILISE = "fertilise"
        const val MIST = "mist"
        const val ROTATE = "rotate"
        const val REPOT = "repot"
        const val CHECK = "check"
        const val NOTE = "note"
        const val PHOTO = "photo"
        const val DIAGNOSE = "diagnose"
        const val IDENTIFY = "identify"
        const val LIGHT = "light"
        const val MOVED = "moved"
        const val SKIPPED = "skipped"
        const val ADDED = "added"

        fun fromJson(o: JSONObject) = LogEntry(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            kind = o.optString("kind"),
            at = o.optLong("at"),
            by = o.optString("by"),
            text = o.optString("text"),
            photo = o.optString("photo"),
        )
    }
}

/** A plant you look after (or one you'd like, or a cutting on the go). */
data class Plant(
    val id: String = UUID.randomUUID().toString(),
    val name: String,
    val scientific: String = "",
    val family: String = "",
    val homeId: String = "",
    val spotId: String = "",
    val status: String = GROWING,
    /** The care library entry it follows (its key), or "" for one set by hand. */
    val careKey: String = "",
    /** Days between each kind of care (0: not on a schedule), as set for this plant. */
    val every: Map<String, Int> = emptyMap(),
    /** When each kind of care was last done. */
    val last: Map<String, Long> = emptyMap(),
    /** A task put off until then (Snooze). */
    val snoozed: Map<String, Long> = emptyMap(),
    /** "toxic", "safe" or "" (not known). */
    val toxicity: String = "",
    val toxicNote: String = "",
    val lightNeed: String = "",
    val potCm: Int = 0,
    val notes: String = "",
    /** Photo files, oldest first (the last is the one shown). */
    val photos: List<String> = emptyList(),
    val log: List<LogEntry> = emptyList(),
    /** A cutting's or pup's parent plant. */
    val parentId: String = "",
    /** A Home Assistant soil moisture sensor (entity id), and below which % it needs water. */
    val sensor: String = "",
    val dryBelow: Int = 25,
    /** A Diagnose follow-up: check again then, and why. */
    val checkAt: Long = 0,
    val checkWhy: String = "",
    val created: Long = System.currentTimeMillis(),
    val changed: Long = System.currentTimeMillis(),
    // Plenty Connect
    val remote: String = "",
    val rev: Long = 0,
    val dirty: Boolean = false,
    val owner: String = "",
    val share: String = "",
    val viewOnly: Boolean = false,
) {
    val photo get() = photos.lastOrNull().orEmpty()
    val isMine get() = owner.isEmpty()
    val isGrowing get() = status == GROWING || status == PROPAGATING
    val isToxic get() = toxicity == TOXIC
    fun every(t: Task) = every[t.key] ?: 0
    fun last(t: Task) = last[t.key] ?: 0L

    val searchText: String
        get() = listOf(name, scientific, family, notes, status).joinToString(" ").lowercase()

    fun toJson(): JSONObject = JSONObject().put("id", id).put("name", name).put("scientific", scientific).put("family", family)
        .put("homeId", homeId).put("spotId", spotId).put("status", status).put("careKey", careKey)
        .put("every", JSONObject(every as Map<*, *>)).put("last", JSONObject(last as Map<*, *>)).put("snoozed", JSONObject(snoozed as Map<*, *>))
        .put("toxicity", toxicity).put("toxicNote", toxicNote).put("lightNeed", lightNeed).put("potCm", potCm).put("notes", notes)
        .put("photos", JSONArray(photos)).put("log", JSONArray(log.map { it.toJson() })).put("parentId", parentId)
        .put("sensor", sensor).put("dryBelow", dryBelow).put("checkAt", checkAt).put("checkWhy", checkWhy)
        .put("created", created).put("changed", changed)
        .put("remote", remote).put("rev", rev).put("dirty", dirty).put("owner", owner).put("share", share).put("viewOnly", viewOnly)

    companion object {
        const val GROWING = "growing"
        const val WISHLIST = "wishlist"
        const val PROPAGATING = "propagating"
        const val GONE = "gone"
        const val TOXIC = "toxic"
        const val SAFE = "safe"

        private fun ints(o: JSONObject?): Map<String, Int> = o?.keys()?.asSequence()?.associateWith { o.optInt(it) } ?: emptyMap()
        private fun longs(o: JSONObject?): Map<String, Long> = o?.keys()?.asSequence()?.associateWith { o.optLong(it) } ?: emptyMap()

        fun fromJson(o: JSONObject) = Plant(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            name = o.optString("name"),
            scientific = o.optString("scientific"),
            family = o.optString("family"),
            homeId = o.optString("homeId"),
            spotId = o.optString("spotId"),
            status = o.optString("status", GROWING).ifEmpty { GROWING },
            careKey = o.optString("careKey"),
            every = ints(o.optJSONObject("every")),
            last = longs(o.optJSONObject("last")),
            snoozed = longs(o.optJSONObject("snoozed")),
            toxicity = o.optString("toxicity"),
            toxicNote = o.optString("toxicNote"),
            lightNeed = o.optString("lightNeed"),
            potCm = o.optInt("potCm"),
            notes = o.optString("notes"),
            photos = o.optJSONArray("photos")?.let { a -> (0 until a.length()).map { a.optString(it) }.filter { it.isNotEmpty() } } ?: emptyList(),
            log = o.optJSONArray("log")?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(LogEntry::fromJson) } } ?: emptyList(),
            parentId = o.optString("parentId"),
            sensor = o.optString("sensor"),
            dryBelow = o.optInt("dryBelow", 25),
            checkAt = o.optLong("checkAt"),
            checkWhy = o.optString("checkWhy"),
            created = o.optLong("created", System.currentTimeMillis()),
            changed = o.optLong("changed", System.currentTimeMillis()),
            remote = o.optString("remote"),
            rev = o.optLong("rev"),
            dirty = o.optBoolean("dirty"),
            owner = o.optString("owner"),
            share = o.optString("share"),
            viewOnly = o.optBoolean("viewOnly"),
        )
    }
}

/** Something kept for the plants: fertiliser, potting mix, pots, neem oil. */
data class Supply(
    val id: String = UUID.randomUUID().toString(),
    val name: String,
    val amount: String = "",
    val low: Boolean = false,
    val note: String = "",
) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("name", name).put("amount", amount).put("low", low).put("note", note)

    companion object {
        fun fromJson(o: JSONObject) = Supply(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            name = o.optString("name"),
            amount = o.optString("amount"),
            low = o.optBoolean("low"),
            note = o.optString("note"),
        )
    }
}

/** A scan that's been looked at: what it found, kept for Recent scans. */
data class Scan(
    val id: String = UUID.randomUUID().toString(),
    val kind: String,
    val at: Long = System.currentTimeMillis(),
    val title: String,
    val detail: String,
    val plantId: String = "",
    val photo: String = "",
    /** The whole result, to open it again. */
    val data: String = "",
) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("kind", kind).put("at", at).put("title", title).put("detail", detail)
        .put("plantId", plantId).put("photo", photo).put("data", data)

    companion object {
        const val IDENTIFY = "identify"
        const val DIAGNOSE = "diagnose"

        fun fromJson(o: JSONObject) = Scan(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            kind = o.optString("kind"),
            at = o.optLong("at"),
            title = o.optString("title"),
            detail = o.optString("detail"),
            plantId = o.optString("plantId"),
            photo = o.optString("photo"),
            data = o.optString("data"),
        )
    }
}
