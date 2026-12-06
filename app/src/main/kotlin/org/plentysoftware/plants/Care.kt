package org.plentysoftware.plants

import android.content.Context
import java.util.Calendar

/**
 * When each plant needs what. A plant's own numbers are its warm-season schedule; the cool (or dry) season stretches
 * watering out (by its library entry, or half again), feeding stops outside the growing season, and outdoor plants
 * skip a watering when rain has fallen or is coming, and get it a day early on a hot day. A soil sensor, when there
 * is one, decides watering on its own.
 */
object Care {
    class Due(
        val plant: Plant,
        val task: Task,
        /** Days past due (0: due today). */
        val late: Int,
        /** Why it's shown the way it is ("Rain due, 14 mm", "Hot day, 36°", "Soil 18%"), or "". */
        val note: String,
        /** Rain means it isn't needed today: shown, but not counted. */
        val skipped: Boolean = false,
    )

    private const val DAY = 86_400_000L

    fun startOfDay(at: Long = System.currentTimeMillis()): Long = Calendar.getInstance().apply {
        timeInMillis = at
        set(Calendar.HOUR_OF_DAY, 0); set(Calendar.MINUTE, 0); set(Calendar.SECOND, 0); set(Calendar.MILLISECOND, 0)
    }.timeInMillis

    /** Days between two times, by calendar day. */
    fun days(from: Long, to: Long): Int = ((startOfDay(to) - startOfDay(from) + DAY / 2) / DAY).toInt()

    /** How many days between this kind of care right now, at this home (0: not now). */
    fun interval(c: Context, p: Plant, t: Task, home: Home?, prefs: PlantsPrefs = PlantsPrefs(c)): Int {
        val base = p.every(t)
        if (base <= 0) return 0
        if (!prefs.seasons) return base
        val warm = Weather.isWarmSeason(home)
        val climate = Climate.of(home?.climate)
        val e = Library.get(c, p.careKey)
        return when (t) {
            Task.WATER -> {
                if (warm) {
                    val k = when (climate) {
                        Climate.ARID -> 0.85
                        Climate.COOL -> 1.1
                        else -> 1.0
                    }
                    (base * k).toInt().coerceAtLeast(1)
                } else {
                    if (e != null && e.waterCool == 0) return 0
                    val ratio = if (e != null && e.waterWarm > 0) e.waterCool.toDouble() / e.waterWarm else 1.5
                    // the tropics' dry season is still warm: watering slows less
                    val k = if (climate == Climate.TROPICAL) minOf(ratio, 1.3) else ratio
                    (base * k).toInt().coerceAtLeast(1)
                }
            }
            Task.FERTILISE -> if (warm || climate == Climate.TROPICAL) base else 0
            Task.MIST -> if (warm) base else (base * 1.5).toInt()
            else -> base
        }
    }

    /** What's due today (or overdue) across [plants], with the reasons. Weather and sensors come from [extra]. */
    fun due(c: Context, plants: List<Plant>, homes: List<Home>, extra: Extra = Extra()): List<Due> {
        val prefs = PlantsPrefs(c)
        val now = System.currentTimeMillis()
        val out = ArrayList<Due>()
        for (p in plants) {
            if (!p.isGrowing) continue
            val home = homes.firstOrNull { it.id == p.homeId }
            val spot = home?.spot(p.spotId)
            for (t in Task.entries) {
                if (t == Task.CHECK) {
                    if (p.checkAt in 1..endOfToday()) out.add(Due(p, t, maxOf(0, days(p.checkAt, now)), p.checkWhy))
                    continue
                }
                if ((p.snoozed[t.key] ?: 0L) > now) continue
                val every = interval(c, p, t, home, prefs)
                if (every <= 0) continue
                val last = p.last(t).takeIf { it > 0 } ?: p.created
                var dueIn = every - days(last, now)
                var note = ""
                var skipped = false
                if (t == Task.WATER) {
                    val reading = extra.soil[p.sensor]
                    if (p.sensor.isNotEmpty() && reading != null) {
                        // the sensor decides
                        dueIn = if (reading < p.dryBelow) 0 else 99
                        note = c.getString(R.string.pl_due_soil, reading)
                    } else {
                        val wx = home?.let { extra.weather[it.id] }
                        val outside = spot?.outdoors == true
                        if (wx != null && outside && prefs.weatherCare) {
                            val hot = wx.maxToday >= prefs.hotDay
                            if (hot && dueIn == 1) {
                                dueIn = 0
                                note = c.getString(R.string.pl_due_hot, Units.deg(c, wx.maxToday))
                            }
                            if (dueIn <= 0) {
                                val rain = maxOf(wx.rainToday, wx.rainYesterday)
                                if (rain >= prefs.rainSkipMm) {
                                    skipped = true
                                    note = if (wx.rainToday >= wx.rainYesterday) c.getString(R.string.pl_due_rain_coming, Units.rain(c, wx.rainToday))
                                    else c.getString(R.string.pl_due_rained, Units.rain(c, wx.rainYesterday))
                                } else if (hot && note.isEmpty()) note = c.getString(R.string.pl_due_hot, Units.deg(c, wx.maxToday))
                            }
                        }
                    }
                }
                if (dueIn <= 0) out.add(Due(p, t, -dueIn, note, skipped))
            }
        }
        return out.sortedWith(compareBy<Due> { it.skipped }.thenByDescending { it.late }.thenBy { it.task.ordinal }.thenBy { it.plant.name.lowercase() })
    }

    /** When a task is next due, for the plant page ("in 3 days", "today", "not in the cool season"). */
    fun nextIn(c: Context, p: Plant, t: Task, home: Home?): Int? {
        val every = interval(c, p, t, home)
        if (every <= 0) return null
        val last = p.last(t).takeIf { it > 0 } ?: p.created
        return every - days(last, System.currentTimeMillis())
    }

    fun endOfToday() = startOfDay() + DAY - 1

    /** What was done today (for "Watered by Sarah · 7:40am"). */
    fun doneToday(plants: List<Plant>): List<Pair<Plant, LogEntry>> {
        val start = startOfDay()
        val careKinds = Task.entries.map { it.key }.toSet()
        return plants.flatMap { p -> p.log.filter { it.at >= start && it.kind in careKinds }.map { p to it } }.sortedByDescending { it.second.at }
    }

    /** Weather per home and soil readings per sensor, when the app has them. */
    class Extra(val weather: Map<String, Weather.Report> = emptyMap(), val soil: Map<String, Int> = emptyMap())

    fun taskName(c: Context, t: Task): String = c.getString(when (t) {
        Task.WATER -> R.string.pl_task_water
        Task.FERTILISE -> R.string.pl_task_fertilise
        Task.MIST -> R.string.pl_task_mist
        Task.ROTATE -> R.string.pl_task_rotate
        Task.REPOT -> R.string.pl_task_repot
        Task.CHECK -> R.string.pl_task_check
    })

    /** "Watered", "Fed" for the log and the Done button. */
    fun doneName(c: Context, kind: String): String = c.getString(when (kind) {
        LogEntry.WATER -> R.string.pl_log_water
        LogEntry.FERTILISE -> R.string.pl_log_fertilise
        LogEntry.MIST -> R.string.pl_log_mist
        LogEntry.ROTATE -> R.string.pl_log_rotate
        LogEntry.REPOT -> R.string.pl_log_repot
        LogEntry.CHECK -> R.string.pl_log_check
        LogEntry.NOTE -> R.string.pl_log_note
        LogEntry.PHOTO -> R.string.pl_log_photo
        LogEntry.DIAGNOSE -> R.string.pl_log_diagnose
        LogEntry.IDENTIFY -> R.string.pl_log_identify
        LogEntry.LIGHT -> R.string.pl_log_light
        LogEntry.MOVED -> R.string.pl_log_moved
        LogEntry.SKIPPED -> R.string.pl_log_skipped
        else -> R.string.pl_log_added
    })

    fun taskIcon(t: Task): Int = when (t) {
        Task.WATER -> R.drawable.pl_ic_water
        Task.FERTILISE -> R.drawable.pl_ic_feed
        Task.MIST -> R.drawable.pl_ic_mist
        Task.ROTATE -> R.drawable.pl_ic_rotate
        Task.REPOT -> R.drawable.pl_ic_pot
        Task.CHECK -> R.drawable.pl_ic_diagnose
    }
}
