package org.plentysoftware.plants

import android.Manifest
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import org.fossify.commons.helpers.ensureBackgroundThread
import java.util.Calendar

/**
 * One reminder a day, at the time set in Settings: what needs care today across every home (rain-skipped outdoor plants
 * left out), and any Diagnose follow-ups. Nothing while you're away. Uses an inexact alarm, so no exact-alarm permission.
 */
object Reminders {
    const val CHANNEL = "plants_care"
    private const val ID = 4101
    private const val REQUEST = 41

    fun channels(c: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        val nm = c.getSystemService(NotificationManager::class.java) ?: return
        nm.createNotificationChannel(NotificationChannel(CHANNEL, c.getString(R.string.pl_channel_care), NotificationManager.IMPORTANCE_DEFAULT).apply {
            description = c.getString(R.string.pl_channel_care_info)
        })
    }

    private fun pending(c: Context) = PendingIntent.getBroadcast(c, REQUEST, Intent(c, ReminderReceiver::class.java).setAction(ACTION),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)

    const val ACTION = "org.plentysoftware.plants.REMIND"

    /** Sets (or clears) tomorrow's or today's reminder at the time in Settings. */
    fun schedule(c: Context) {
        val am = c.getSystemService(AlarmManager::class.java) ?: return
        val prefs = PlantsPrefs(c)
        am.cancel(pending(c))
        if (!prefs.remind) return
        val at = Calendar.getInstance().apply {
            set(Calendar.HOUR_OF_DAY, prefs.remindAt / 60)
            set(Calendar.MINUTE, prefs.remindAt % 60)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
            if (timeInMillis <= System.currentTimeMillis() + 30_000) add(Calendar.DAY_OF_YEAR, 1)
        }.timeInMillis
        try {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pending(c))
        } catch (_: Exception) {
            am.set(AlarmManager.RTC_WAKEUP, at, pending(c))
        }
    }

    /**
     * The daily reminder is on to start with, but Android 13+ needs notifications allowed: asked once, the first time
     * a plant with a schedule is opened (so the question comes with a reason).
     */
    fun askOnce(a: org.fossify.commons.activities.BaseSimpleActivity) {
        if (Build.VERSION.SDK_INT < 33 || !PlantsPrefs(a).remind) return
        val p = a.getSharedPreferences("plenty_plants", Context.MODE_PRIVATE)
        if (p.getBoolean("asked_notifications", false)) return
        if (ContextCompat.checkSelfPermission(a, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) return
        p.edit().putBoolean("asked_notifications", true).apply()
        a.handleNotificationPermission { granted -> if (granted) schedule(a) }
    }

    /** What [show] did: shown, nothing due, reminders off or away, or notifications not allowed. */
    enum class Shown { SHOWN, NOTHING_DUE, OFF, NOT_ALLOWED }

    /** Builds and shows today's reminder (background thread). */
    fun show(c: Context): Shown {
        val prefs = PlantsPrefs(c)
        if (!prefs.remind || prefs.awayUntil > System.currentTimeMillis()) return Shown.OFF
        if (Build.VERSION.SDK_INT >= 33 && ContextCompat.checkSelfPermission(c, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return Shown.NOT_ALLOWED
        val store = PlantStore.get(c)
        val homes = store.homes()
        val weather = homes.mapNotNull { h -> Weather.report(c, h)?.let { h.id to it } }.toMap()
        val soil = try { Sensors.readings(c, store.all()) } catch (_: Exception) { emptyMap() }
        val due = Care.due(c, store.all().filter { it.isGrowing }, homes, Care.Extra(weather, soil)).filter { !it.skipped }
        if (due.isEmpty()) {
            c.getSystemService(NotificationManager::class.java)?.cancel(ID)
            return Shown.NOTHING_DUE
        }
        val plants = due.map { it.plant.id }.distinct().size
        val title = c.resources.getQuantityString(R.plurals.pl_remind_title, plants, plants)
        val lines = due.groupBy { it.task }.map { (t, list) -> Care.taskName(c, t) + ": " + list.joinToString(", ") { it.plant.name } }
        val open = PendingIntent.getActivity(c, 0, Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        val n = NotificationCompat.Builder(c, CHANNEL)
            .setSmallIcon(R.drawable.pl_ic_plants)
            .setColor(0xFF2D6A45.toInt())
            .setContentTitle(title)
            .setContentText(lines.first())
            .setStyle(NotificationCompat.BigTextStyle().bigText(lines.joinToString("\n")))
            .setContentIntent(open)
            .setAutoCancel(true)
            .build()
        return try {
            c.getSystemService(NotificationManager::class.java)?.notify(ID, n)
            Shown.SHOWN
        } catch (_: SecurityException) {
            Shown.NOT_ALLOWED
        }
    }
}

/** The daily reminder going off, the phone starting up, or the time changing: show it (if due) and set the next one. */
class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = context.applicationContext
        val result = goAsync()
        ensureBackgroundThread {
            try {
                if (intent.action == Reminders.ACTION) Reminders.show(app)
            } catch (_: Exception) {
            } finally {
                Reminders.schedule(app)
                result.finish()
            }
        }
    }
}
