package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Each home's weather, from Open-Meteo (free, no account; it blends national weather models, the Bureau of
 * Meteorology's included). Only the home's position is sent. Kept for an hour so the app isn't asking all the time.
 * A self-hosted Open-Meteo server can be used instead (Sources and AI).
 */
object Weather {
    class Day(val date: String, val max: Double, val min: Double, val rain: Double, val rainChance: Int, val code: Int)

    class Report(
        val at: Long,
        val now: Double,
        val humidity: Int,
        val code: Int,
        val days: List<Day>,
    ) {
        private val today get() = Weather.today()
        fun day(offset: Int): Day? {
            val key = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date(System.currentTimeMillis() + offset * 86_400_000L))
            return days.firstOrNull { it.date == key }
        }
        val todayDay get() = days.firstOrNull { it.date == today }
        /** Rain that fell yesterday and is due today (mm). */
        val rainYesterday get() = day(-1)?.rain ?: 0.0
        val rainToday get() = todayDay?.rain ?: 0.0
        val maxToday get() = todayDay?.max ?: now
        /** Hottest of the last three days (Diagnose asks about heat). */
        val recentMax get() = listOfNotNull(day(-2), day(-1), todayDay).maxOfOrNull { it.max } ?: now
    }

    class Place(val name: String, val region: String, val country: String, val lat: Double, val lon: Double) {
        val label get() = listOf(name, region).filter { it.isNotBlank() }.joinToString(", ")
    }

    private const val DEFAULT = "https://api.open-meteo.com"
    private const val GEO = "https://geocoding-api.open-meteo.com"
    private const val HOUR = 3600_000L

    fun today(): String = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_plants_weather", Context.MODE_PRIVATE)

    /** The cached report for a home, even if old (null if there's none yet). */
    fun cached(c: Context, home: Home): Report? = prefs(c).getString(home.id, null)?.let { parse(it) }?.takeIf { it.days.isNotEmpty() }

    /** A fresh report (fetched if the cache is over an hour old), or the cached one if the fetch fails. Background only. */
    fun report(c: Context, home: Home, force: Boolean = false): Report? {
        if (!home.hasPlace || !Sources.isOn(c, Sources.WEATHER_OPENMETEO)) return null
        val old = cached(c, home)
        if (!force && old != null && System.currentTimeMillis() - old.at < HOUR && old.todayDay != null) return old
        return try {
            val base = Sources.weatherServer(c).ifEmpty { DEFAULT }.trimEnd('/')
            val url = "$base/v1/forecast?latitude=${home.lat}&longitude=${home.lon}" +
                "&current=temperature_2m,relative_humidity_2m,weather_code" +
                "&daily=temperature_2m_max,temperature_2m_min,precipitation_sum,precipitation_probability_max,weather_code" +
                "&past_days=2&forecast_days=3&timezone=auto"
            val text = Net.get(url)
            val r = parse(JSONObject(text).put("_at", System.currentTimeMillis()).toString())
            if (r != null) prefs(c).edit().putString(home.id, JSONObject(text).put("_at", System.currentTimeMillis()).toString()).apply()
            r ?: old
        } catch (_: Exception) {
            old
        }
    }

    private fun parse(s: String): Report? = try {
        val o = JSONObject(s)
        val cur = o.optJSONObject("current")
        val d = o.optJSONObject("daily")
        val dates = d?.optJSONArray("time") ?: JSONArray()
        fun dbl(name: String, i: Int) = d?.optJSONArray(name)?.optDouble(i, 0.0)?.takeUnless { it.isNaN() } ?: 0.0
        val days = (0 until dates.length()).map { i ->
            Day(dates.optString(i), dbl("temperature_2m_max", i), dbl("temperature_2m_min", i), dbl("precipitation_sum", i),
                d?.optJSONArray("precipitation_probability_max")?.optInt(i, 0) ?: 0, d?.optJSONArray("weather_code")?.optInt(i, 0) ?: 0)
        }
        Report(o.optLong("_at"), cur?.optDouble("temperature_2m", 0.0) ?: 0.0, cur?.optInt("relative_humidity_2m", 0) ?: 0,
            cur?.optInt("weather_code", 0) ?: 0, days)
    } catch (_: Exception) {
        null
    }

    /** Towns matching what was typed, for a home's place. Background only. */
    fun search(q: String): List<Place> {
        if (q.trim().length < 2) return emptyList()
        val text = Net.get("$GEO/v1/search?name=${Net.enc(q.trim())}&count=10&language=en&format=json")
        val a = JSONObject(text).optJSONArray("results") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val o = a.optJSONObject(i) ?: return@mapNotNull null
            Place(o.optString("name"), o.optString("admin1"), o.optString("country"), o.optDouble("latitude"), o.optDouble("longitude"))
        }
    }

    /** Words for a WMO weather code ("Storms", "Light rain"). */
    fun words(c: Context, code: Int): String = c.getString(when (code) {
        0 -> R.string.pl_wx_clear
        1, 2 -> R.string.pl_wx_partly
        3 -> R.string.pl_wx_cloudy
        45, 48 -> R.string.pl_wx_fog
        51, 53, 55, 56, 57 -> R.string.pl_wx_drizzle
        61, 63, 66, 80, 81 -> R.string.pl_wx_rain
        65, 67, 82 -> R.string.pl_wx_heavy_rain
        71, 73, 75, 77, 85, 86 -> R.string.pl_wx_snow
        95, 96, 99 -> R.string.pl_wx_storms
        else -> R.string.pl_wx_cloudy
    })

    /** Southern hemisphere months are flipped: is it the warm half of the year at this home now? */
    fun isWarmSeason(home: Home?, month: Int = java.util.Calendar.getInstance().get(java.util.Calendar.MONTH)): Boolean {
        val south = (home?.lat ?: -27.0) < 0
        val summerish = month in 3..8 // April to September
        return if (south) !summerish else summerish
    }
}
