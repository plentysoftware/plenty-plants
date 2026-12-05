package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

/** Reads one of the app's own data files (assets), or an empty object. */
internal fun asset(c: Context, name: String): JSONObject = try {
    JSONObject(c.assets.open(name).bufferedReader().use { it.readText() })
} catch (_: Exception) {
    JSONObject()
}

internal fun JSONArray?.strings(): List<String> = if (this == null) emptyList() else (0 until length()).map { optString(it) }

/**
 * Queensland's invasive plants that turn up in gardens (assets/weeds.json): the restricted ones under the Biosecurity
 * Act 2014, and other environmental weeds councils ask people to remove. Identify warns when it finds one.
 */
object Weeds {
    class Weed(val key: String, val name: String, val sci: String, val match: List<String>, val restricted: Boolean, val look: String, val why: String, val remove: String)

    @Volatile
    private var list: List<Weed>? = null
    var moreUrl = ""
        private set

    fun all(c: Context): List<Weed> = list ?: synchronized(this) {
        list ?: asset(c, "weeds.json").let { o ->
            moreUrl = o.optString("more")
            val a = o.optJSONArray("weeds") ?: JSONArray()
            (0 until a.length()).map { i ->
                val w = a.getJSONObject(i)
                Weed(w.optString("key"), w.optString("name"), w.optString("sci"), w.optJSONArray("match").strings(), w.optString("status") == "restricted",
                    w.optString("look"), w.optString("why"), w.optString("remove"))
            }
        }.also { list = it }
    }

    /** The weed a scientific name is, or null (only when the weed list source is on). */
    fun find(c: Context, scientific: String): Weed? {
        if (scientific.isBlank() || !Sources.isOn(c, Sources.SAFETY_WEEDS)) return null
        val s = Library.clean(scientific)
        return all(c).firstOrNull { w -> Library.clean(w.sci) == s || w.match.any { s == it || s.startsWith("$it ") } }
            ?: all(c).firstOrNull { w -> s.split(' ').take(2).joinToString(" ").let { two -> Library.clean(w.sci) == two } }
    }
}

/** Pests and problems, the natural way first (assets/pests.json). */
object Pests {
    class Pest(val key: String, val name: String, val signs: String, val what: String, val steps: List<String>, val ifNeeded: String)

    fun all(c: Context): List<Pest> {
        val a = asset(c, "pests.json").optJSONArray("pests") ?: return emptyList()
        return (0 until a.length()).map { i ->
            val p = a.getJSONObject(i)
            Pest(p.optString("key"), p.optString("name"), p.optString("signs"), p.optString("what"), p.optJSONArray("steps").strings(), p.optString("ifNeeded"))
        }
    }
}

/** What to sow each month by climate (assets/veggies.json): a guide for Australian gardens. */
object Veggies {
    class Veggie(val name: String, val sow: Map<String, List<Int>>)

    fun all(c: Context): List<Veggie> {
        val a = asset(c, "veggies.json").optJSONArray("veggies") ?: return emptyList()
        return (0 until a.length()).map { i ->
            val v = a.getJSONObject(i)
            val s = v.optJSONObject("sow") ?: JSONObject()
            Veggie(v.optString("name"), s.keys().asSequence().associateWith { k -> s.optJSONArray(k)?.let { m -> (0 until m.length()).map { m.optInt(it) } } ?: emptyList() })
        }
    }

    /** What to sow in [month] (1–12) in [climate]. */
    fun sowNow(c: Context, climate: Climate, month: Int): List<String> = all(c).filter { month in (it.sow[climate.key] ?: emptyList()) }.map { it.name }
}

/** Short care guides (assets/guides.json). */
object Guides {
    class Guide(val title: String, val icon: String, val points: List<String>)

    fun all(c: Context): List<Guide> {
        val a = asset(c, "guides.json").optJSONArray("guides") ?: return emptyList()
        return (0 until a.length()).map { i -> a.getJSONObject(i).let { Guide(it.optString("title"), it.optString("icon"), it.optJSONArray("points").strings()) } }
    }
}
