package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/**
 * Where Plenty Plants gets its answers, area by area: Identify, Diagnose, Plant info and care, Safety and Weather.
 * The sources on the phone itself start switched on; every online one (and AI) starts switched off and is turned on
 * by the person (0.20.0: before, they all started on). Each area has its own order and its own "Add a source".
 * Sources you add (an API key, your own server, a web page) and every key are kept on this phone only, in a file of
 * their own ([KEYS_FILE]) that never goes in a settings file, a Move or Export everything file, or to the server.
 */
object Sources {
    const val IDENTIFY = "identify"
    const val DIAGNOSE = "diagnose"
    const val INFO = "info"
    const val SAFETY = "safety"
    const val WEATHER = "weather"
    val AREAS = listOf(IDENTIFY, DIAGNOSE, INFO, SAFETY, WEATHER)

    // built in
    const val ID_PHONE = "id-phone"
    const val ID_SERVER = "id-server"
    const val ID_PLANTNET = "id-plantnet"
    const val ID_INAT = "id-inat"
    const val DX_CHECKER = "dx-checker"
    const val DX_PLANTNET = "dx-plantnet"
    const val INFO_LIBRARY = "info-library"
    const val INFO_WIKIPEDIA = "info-wikipedia"
    const val INFO_GBIF = "info-gbif"
    const val SAFETY_LIST = "safety-list"
    const val SAFETY_ASPCA = "safety-aspca"
    const val SAFETY_WEEDS = "safety-weeds"
    const val WEATHER_OPENMETEO = "weather-openmeteo"

    /** What a source you add is. */
    const val KIND_PLANTNET = "plantnet"
    const val KIND_PLANTID = "plantid"
    const val KIND_LINK = "link"
    const val KIND_OPENMETEO = "openmeteo"

    class Source(
        val id: String,
        val area: String,
        val name: String,
        val about: String,
        val builtIn: Boolean,
        val kind: String = "",
        val url: String = "",
        val key: String = "",
    ) {
        fun toJson(): JSONObject = JSONObject().put("id", id).put("area", area).put("name", name).put("about", about)
            .put("kind", kind).put("url", url).put("key", key)

        companion object {
            fun fromJson(o: JSONObject) = Source(o.optString("id"), o.optString("area"), o.optString("name"), o.optString("about"), false,
                o.optString("kind"), o.optString("url"), o.optString("key"))
        }
    }

    /** Which sources are on, their order, and AI's on/off, kind and model: settings (they travel, see PlantsApp). */
    const val FILE = "plenty_plants_sources"

    /** Sources you add, keys and addresses: this phone only (never registered as a settings file). */
    const val KEYS_FILE = "plenty_plants_keys"

    /** The built-in sources that work on the phone and send nothing: on to start with. Every other one starts off. */
    val ON_PHONE = setOf(ID_PHONE, DX_CHECKER, INFO_LIBRARY, SAFETY_LIST, SAFETY_WEEDS)

    /** The built-in online sources (and links): off to start with, and a settings file can only switch them off. */
    val ONLINE = listOf(ID_SERVER, ID_PLANTNET, ID_INAT, DX_PLANTNET, INFO_WIKIPEDIA, INFO_GBIF, SAFETY_ASPCA, WEATHER_OPENMETEO)

    private fun prefs(c: Context) = c.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    private fun keys(c: Context): android.content.SharedPreferences {
        val k = c.applicationContext.getSharedPreferences(KEYS_FILE, Context.MODE_PRIVATE)
        moveKeys(c, k)
        return k
    }

    /** Before 0.20.0 the sources you added and the keys were kept with the settings: moved to their own file once. */
    private fun moveKeys(c: Context, k: android.content.SharedPreferences) {
        if (k.getBoolean("moved", false)) return
        val old = prefs(c)
        val e = k.edit()
        old.getString("custom", null)?.let { e.putString("custom", it) }
        old.getString("plantnet_key", null)?.let { e.putString("plantnet_key", it) }
        old.getString("ai_url", null)?.let { e.putString("ai_url", it) }
        old.getString("ai_key", null)?.let { e.putString("ai_key", it) }
        e.putBoolean("moved", true).commit()
        old.edit().remove("custom").remove("plantnet_key").remove("ai_url").remove("ai_key").apply()
    }

    /**
     * Once, at start: an install from before 0.20.0 (when every source started on) keeps the sources it had on, so an
     * update doesn't quietly stop its weather or Wikipedia. A new install starts with the online ones off.
     */
    fun keepOldDefaults(c: Context, hadData: Boolean) {
        // the marker is kept with the keys (this phone only), so Reset all settings doesn't bring the old defaults back;
        // reading that file also moves the keys out of the settings, before anything can save settings to a file
        val k = keys(c)
        if (k.getBoolean("set_020", false)) return
        val p = prefs(c)
        val e = p.edit()
        if (hadData) ONLINE.forEach { id -> if (!p.contains("on_$id")) e.putBoolean("on_$id", true) }
        e.commit()
        k.edit().putBoolean("set_020", true).apply()
    }

    /** This file's settings with their defaults, for settings files and phone sync. */
    fun defaults(): Map<String, Any> = (ON_PHONE.map { "on_$it" to true } + ONLINE.map { "on_$it" to false } +
        AREAS.map { "order_$it" to "" } + listOf("ai_on" to false, "ai_kind" to "", "ai_model" to "")).toMap()

    /** The values a settings file may give this file's text settings. */
    val TEXT_RULES: Map<String, (String) -> Boolean> = AREAS.associate { a -> "order_$a" to { v: String -> v.length <= 2000 && Regex("^[A-Za-z0-9,_-]*$").matches(v) } } +
        ("ai_kind" to { v: String -> v in setOf("", "openai", "anthropic", "server") }) +
        ("ai_model" to { v: String -> v.length <= 120 && v.none { it.code < 0x20 } })

    fun builtIns(c: Context): List<Source> = listOf(
        Source(ID_PHONE, IDENTIFY, c.getString(R.string.pl_src_phone), c.getString(R.string.pl_src_phone_about), true),
        Source(ID_SERVER, IDENTIFY, c.getString(R.string.pl_src_server), c.getString(R.string.pl_src_server_about), true),
        Source(ID_PLANTNET, IDENTIFY, "Pl@ntNet", c.getString(R.string.pl_src_plantnet_about), true),
        Source(ID_INAT, IDENTIFY, c.getString(R.string.pl_src_inat), c.getString(R.string.pl_src_inat_about), true),
        Source(DX_CHECKER, DIAGNOSE, c.getString(R.string.pl_src_checker), c.getString(R.string.pl_src_checker_about), true),
        Source(DX_PLANTNET, DIAGNOSE, c.getString(R.string.pl_src_plantnet_dx), c.getString(R.string.pl_src_plantnet_dx_about), true),
        Source(INFO_LIBRARY, INFO, c.getString(R.string.pl_src_library), c.getString(R.string.pl_src_library_about), true),
        Source(INFO_WIKIPEDIA, INFO, "Wikipedia", c.getString(R.string.pl_src_wikipedia_about), true),
        Source(INFO_GBIF, INFO, "GBIF", c.getString(R.string.pl_src_gbif_about), true),
        Source(SAFETY_LIST, SAFETY, c.getString(R.string.pl_src_safety_list), c.getString(R.string.pl_src_safety_list_about), true),
        Source(SAFETY_ASPCA, SAFETY, c.getString(R.string.pl_src_aspca), c.getString(R.string.pl_src_aspca_about), true),
        Source(SAFETY_WEEDS, SAFETY, c.getString(R.string.pl_src_weeds), c.getString(R.string.pl_src_weeds_about), true),
        Source(WEATHER_OPENMETEO, WEATHER, "Open-Meteo", c.getString(R.string.pl_src_openmeteo_about), true),
    )

    fun custom(c: Context): List<Source> = try {
        val a = JSONArray(keys(c).getString("custom", "[]"))
        (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(Source::fromJson) }
    } catch (_: Exception) {
        emptyList()
    }

    private fun saveCustom(c: Context, list: List<Source>) = keys(c).edit().putString("custom", JSONArray(list.map { it.toJson() }).toString()).apply()

    fun addCustom(c: Context, s: Source): Source {
        val x = Source(s.id.ifEmpty { "my-" + UUID.randomUUID().toString().take(8) }, s.area, s.name, s.about, false, s.kind, s.url.trim(), s.key.trim())
        saveCustom(c, custom(c).filter { it.id != x.id } + x)
        setOn(c, x.id, true)
        return x
    }

    fun removeCustom(c: Context, id: String) {
        saveCustom(c, custom(c).filter { it.id != id })
        prefs(c).edit().remove("on_$id").apply()
    }

    fun get(c: Context, id: String): Source? = builtIns(c).firstOrNull { it.id == id } ?: custom(c).firstOrNull { it.id == id }

    /** An area's sources in the order they're tried (yours can be moved anywhere). */
    fun inArea(c: Context, area: String): List<Source> {
        val all = builtIns(c).filter { it.area == area } + custom(c).filter { it.area == area }
        val order = prefs(c).getString("order_$area", "")!!.split(',').filter { it.isNotEmpty() }
        return all.sortedBy { s -> order.indexOf(s.id).let { if (it < 0) 1000 + all.indexOf(s) else it } }
    }

    fun move(c: Context, area: String, id: String, by: Int) {
        val ids = inArea(c, area).map { it.id }.toMutableList()
        val i = ids.indexOf(id)
        val j = (i + by).coerceIn(0, ids.size - 1)
        if (i < 0 || i == j) return
        ids.removeAt(i)
        ids.add(j, id)
        prefs(c).edit().putString("order_$area", ids.joinToString(",")).apply()
    }

    /** On-phone sources and ones you added start on; the built-in online ones start off. */
    fun isOn(c: Context, id: String) = prefs(c).getBoolean("on_$id", id !in ONLINE)
    fun setOn(c: Context, id: String, on: Boolean) = prefs(c).edit().putBoolean("on_$id", on).apply()

    /** Switched-on sources of an area, in order. */
    fun active(c: Context, area: String) = inArea(c, area).filter { isOn(c, it.id) }

    // ------------------------------------------------------------------------------------------------ keys

    /** Your free Pl@ntNet API key (my.plantnet.org). Kept on this phone only. */
    fun plantNetKey(c: Context): String = keys(c).getString("plantnet_key", "") ?: ""

    /** Saving a key is the person saying yes to Pl@ntNet: it's switched on for Identify and Diagnose. */
    fun setPlantNetKey(c: Context, v: String) {
        keys(c).edit().putString("plantnet_key", v.trim()).apply()
        if (v.isNotBlank()) {
            setOn(c, ID_PLANTNET, true)
            setOn(c, DX_PLANTNET, true)
        }
    }

    /** A self-hosted Open-Meteo server ("" for open-meteo.com). */
    fun weatherServer(c: Context): String = custom(c).firstOrNull { it.area == WEATHER && it.kind == KIND_OPENMETEO && isOn(c, it.id) }?.url.orEmpty()

    // ------------------------------------------------------------------------------------------------ AI (off to start with)

    object Ai {
        const val NONE = ""
        const val OPENAI = "openai"
        const val ANTHROPIC = "anthropic"
        const val SERVER = "server"

        fun on(c: Context) = prefs(c).getBoolean("ai_on", false)
        fun setOn(c: Context, v: Boolean) = prefs(c).edit().putBoolean("ai_on", v).apply()
        /** Which kind of AI: an OpenAI-style API (OpenAI, Gemini, OpenRouter, Ollama, LM Studio), Anthropic, or your server. */
        fun kind(c: Context) = prefs(c).getString("ai_kind", NONE) ?: NONE
        fun url(c: Context) = keys(c).getString("ai_url", "") ?: ""
        fun key(c: Context) = keys(c).getString("ai_key", "") ?: ""
        fun model(c: Context) = prefs(c).getString("ai_model", "") ?: ""
        fun set(c: Context, kind: String, url: String, key: String, model: String) {
            prefs(c).edit().putString("ai_kind", kind).putString("ai_model", model.trim()).apply()
            keys(c).edit().putString("ai_url", url.trim()).putString("ai_key", key.trim()).apply()
        }
        fun forget(c: Context) {
            prefs(c).edit().remove("ai_kind").remove("ai_model").putBoolean("ai_on", false).apply()
            keys(c).edit().remove("ai_url").remove("ai_key").apply()
        }
        fun ready(c: Context) = on(c) && kind(c).isNotEmpty() && (kind(c) == SERVER || model(c).isNotEmpty())
    }
}
