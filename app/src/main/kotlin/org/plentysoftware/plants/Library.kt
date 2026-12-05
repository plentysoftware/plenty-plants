package org.plentysoftware.plants

import android.content.Context
import org.json.JSONObject

/**
 * The care library built into the app (assets/care.json): watering, feeding, light and pet safety for the plants
 * people grow most in Australian homes and gardens. It works offline and is the first "Plant info and care" source.
 */
object Library {
    class Entry(
        val key: String,
        val name: String,
        val aka: List<String>,
        val sci: String,
        val match: List<String>,
        /** Days between waterings in the warm season and the cool season (0: let it rest dry). */
        val waterWarm: Int,
        val waterCool: Int,
        val feed: Int,
        val mist: Int,
        val light: String,
        /** "pets", "pets-severe", "cats-severe", "irritant", "safe" or "check". */
        val toxic: String,
        val toxicNote: String,
        val level: String,
        val about: String,
        val tips: List<String>,
        val outdoor: Boolean,
        val kind: String,
    ) {
        val isToxic get() = toxic == "pets" || toxic == "pets-severe" || toxic == "cats-severe" || toxic == "irritant"
        val isWeed get() = kind == "weed"
    }

    @Volatile
    private var entries: List<Entry>? = null

    fun all(context: Context): List<Entry> = entries ?: synchronized(this) {
        entries ?: load(context).also { entries = it }
    }

    private fun load(context: Context): List<Entry> = try {
        val o = JSONObject(context.assets.open("care.json").bufferedReader().use { it.readText() })
        val a = o.getJSONArray("plants")
        (0 until a.length()).map { i ->
            val p = a.getJSONObject(i)
            fun strings(name: String) = p.optJSONArray(name)?.let { x -> (0 until x.length()).map { x.optString(it) } } ?: emptyList()
            val water = p.optJSONArray("water")
            Entry(
                key = p.getString("key"),
                name = p.optString("name"),
                aka = strings("aka"),
                sci = p.optString("sci"),
                match = strings("match"),
                waterWarm = water?.optInt(0) ?: 7,
                waterCool = water?.optInt(1) ?: 10,
                feed = p.optInt("feed"),
                mist = p.optInt("mist"),
                light = p.optString("light", "medium"),
                toxic = p.optString("toxic", "check"),
                toxicNote = p.optString("toxicNote"),
                level = p.optString("level"),
                about = p.optString("about"),
                tips = strings("tips"),
                outdoor = p.optBoolean("outdoor"),
                kind = p.optString("kind", "indoor"),
            )
        }
    } catch (_: Exception) {
        emptyList()
    }

    fun get(context: Context, key: String?): Entry? = if (key.isNullOrEmpty()) null else all(context).firstOrNull { it.key == key }

    /** The entry for a plant's scientific name (the most specific match), or its common name. */
    fun find(context: Context, scientific: String, common: String = ""): Entry? {
        val s = clean(scientific)
        if (s.isNotEmpty()) {
            var best: Entry? = null
            var bestLen = 0
            for (e in all(context)) for (m in e.match) {
                if ((s == m || s.startsWith("$m ") || s.startsWith(m)) && m.length > bestLen) {
                    best = e
                    bestLen = m.length
                }
            }
            if (best != null) return best
        }
        val c = common.trim().lowercase()
        if (c.isNotEmpty()) return all(context).firstOrNull { e -> e.name.lowercase() == c || e.aka.any { it.lowercase() == c } }
        return null
    }

    /** Plants whose name, other names or scientific name has [q] in it. */
    fun search(context: Context, q: String): List<Entry> {
        val w = q.trim().lowercase()
        if (w.isEmpty()) return all(context).sortedBy { it.name }
        return all(context).filter { e -> e.name.lowercase().contains(w) || e.sci.lowercase().contains(w) || e.aka.any { it.lowercase().contains(w) } }
            .sortedBy { it.name }
    }

    /** "Aglaonema 'Osaka'" -> "aglaonema 'osaka'"; author names and "×" are dropped. */
    fun clean(s: String): String = s.lowercase().replace("×", "x").replace(Regex("\\s+"), " ").trim()

    /** A new plant's schedule and safety, from its library entry. */
    fun applyTo(p: Plant, e: Entry): Plant = p.copy(
        careKey = e.key,
        every = buildMap {
            put(Task.WATER.key, e.waterWarm)
            if (e.feed > 0) put(Task.FERTILISE.key, e.feed)
            if (e.mist > 0) put(Task.MIST.key, e.mist)
            if (!e.outdoor || e.kind == "indoor") put(Task.ROTATE.key, 30)
        },
        toxicity = when {
            e.isToxic -> Plant.TOXIC
            e.toxic == "safe" -> Plant.SAFE
            else -> ""
        },
        toxicNote = e.toxicNote,
        lightNeed = e.light,
        scientific = p.scientific.ifEmpty { e.sci },
    )
}
