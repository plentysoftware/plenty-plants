package org.plentysoftware.plants

import android.content.Context

/** Plenty Plants' own settings (the family's shared ones are in plenty-apps). Kept on this phone. */
class PlantsPrefs(context: Context) {
    private val p = context.applicationContext.getSharedPreferences("plenty_plants", Context.MODE_PRIVATE)

    /** The home Today and Plants show ("" for all homes). */
    var home: String
        get() = p.getString("home", "") ?: ""
        set(v) = p.edit().putString("home", v).apply()

    /** Watering follows the seasons (slower in the cool or dry season, no feeding outside the growing season). */
    var seasons: Boolean
        get() = p.getBoolean("seasons", true)
        set(v) = p.edit().putBoolean("seasons", v).apply()

    /** Outdoor plants skip a watering when it rains, and get it early on a hot day. */
    var weatherCare: Boolean
        get() = p.getBoolean("weather_care", true)
        set(v) = p.edit().putBoolean("weather_care", v).apply()

    /** Rain (mm, fallen or due) that counts as a watering for outdoor plants. */
    var rainSkipMm: Int
        get() = p.getInt("rain_skip_mm", 6)
        set(v) = p.edit().putInt("rain_skip_mm", v).apply()

    /** A day this hot (°C) brings outdoor watering forward a day. */
    var hotDay: Int
        get() = p.getInt("hot_day", 33)
        set(v) = p.edit().putInt("hot_day", v).apply()

    /** Who lives with the plants: "dog", "cat", "kids" (any of them), for the safety warnings. */
    var household: Set<String>
        get() = p.getStringSet("household", emptySet()) ?: emptySet()
        set(v) = p.edit().putStringSet("household", v).apply()

    /** The daily reminder: on, and when (minutes after midnight). */
    var remind: Boolean
        get() = p.getBoolean("remind", true)
        set(v) = p.edit().putBoolean("remind", v).apply()
    var remindAt: Int
        get() = p.getInt("remind_at", 7 * 60)
        set(v) = p.edit().putInt("remind_at", v).apply()

    /** How Plants is sorted: "name", "care" (needs care first), "recent". */
    var sort: String
        get() = p.getString("sort", "care") ?: "care"
        set(v) = p.edit().putString("sort", v).apply()

    /** Who sees a new plant or home on Plenty Connect: "household" or "private". */
    var whoSees: String
        get() = p.getString("who_sees", "household") ?: "household"
        set(v) = p.edit().putString("who_sees", v).apply()

    /** Units for the light meter's reading: "lux" or "fc" (foot-candles). */
    var lightUnit: String
        get() = p.getString("light_unit", "lux") ?: "lux"
        set(v) = p.edit().putString("light_unit", v).apply()

    /** Your name in the household's care log, when you're not on Plenty Connect. */
    var myName: String
        get() = p.getString("my_name", "") ?: ""
        set(v) = p.edit().putString("my_name", v).apply()

    /** Away mode: reminders paused until then (0: home). */
    var awayUntil: Long
        get() = p.getLong("away_until", 0)
        set(v) = p.edit().putLong("away_until", v).apply()

    val hasPets get() = household.contains("dog") || household.contains("cat")
}
