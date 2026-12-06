package org.plentysoftware.plants

import android.app.Activity
import android.content.Intent
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.SendOnce
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose

/**
 * Share with someone, the same three ways as every Plenty app: on Plenty Connect (the household or some people, each
 * able to change it or only see it), to a phone nearby (a QR code their Plenty Plants reads, over Wi-Fi when it's
 * big; nothing goes through a server), or as words through any app. For a plant, or a home with the plants in it.
 */
object PlantsShare {
    fun plant(a: Activity, p: Plant) {
        val choices = ArrayList<PlentyChoice>()
        if (p.isMine && !p.viewOnly && Connect.client(a).isJoined) choices.add(PlentyChoice(a.getString(R.string.pl_share_on_connect), Sharing.label(a, p.share.ifEmpty { PlantsPrefs(a).whoSees })) {
            onConnect(a, p.name, p.share.ifEmpty { PlantsPrefs(a).whoSees }) { share -> PlantStore.get(a).get(p.id)?.let { PlantStore.get(a).save(it.copy(share = share)) } }
        })
        choices.add(PlentyChoice(a.getString(R.string.pl_send_nearby), a.getString(R.string.pl_send_nearby_info)) { nearby(a, p.name, listOf(p), null) })
        choices.add(PlentyChoice(a.getString(R.string.pl_send_words), a.getString(R.string.pl_send_words_info)) { words(a, p.name, plantWords(a, p)) })
        PlentyDialogs.choose(a, a.getString(R.string.pl_share_with), p.name, choices)
    }

    fun home(a: Activity, h: Home) {
        val store = PlantStore.get(a)
        val plants = store.all().filter { it.homeId == h.id && it.isMine && !it.viewOnly }
        val choices = ArrayList<PlentyChoice>()
        if (h.isMine && Connect.client(a).isJoined) choices.add(PlentyChoice(a.getString(R.string.pl_share_on_connect), a.getString(R.string.pl_share_home_connect_info)) {
            onConnect(a, h.name, h.share.ifEmpty { PlantsPrefs(a).whoSees }) { share ->
                ensureBackgroundThread {
                    // the home, and your plants in it with it
                    store.home(h.id)?.let { store.saveHome(it.copy(share = share)) }
                    store.saveAll(store.all().filter { it.homeId == h.id && it.isMine && !it.viewOnly }.map {
                        it.copy(share = share, dirty = it.remote.isNotEmpty() || it.dirty, changed = System.currentTimeMillis())
                    })
                    PlantsSync.soon(a)
                }
            }
        })
        choices.add(PlentyChoice(a.getString(R.string.pl_send_nearby), a.resources.getQuantityString(R.plurals.pl_send_home_info, plants.size, plants.size)) { nearby(a, h.name, plants, h) })
        choices.add(PlentyChoice(a.getString(R.string.pl_send_words), a.getString(R.string.pl_send_words_info)) { words(a, h.name, homeWords(a, h, plants)) })
        PlentyDialogs.choose(a, a.getString(R.string.pl_share_with), h.name, choices)
    }

    /** Who it's shared with on your Plenty Connect server (only you, the household, or some people). */
    private fun onConnect(a: Activity, title: String, share: String, done: (String) -> Unit) {
        val place = if (Sharing.isShared(share)) ShareSheet.Place.FAMILY else ShareSheet.Place.ACCOUNT
        ShareSheet.show(a, title, share, place, allowDevice = false) { picked, _ ->
            done(picked)
            PlantsSync.soon(a)
        }
    }

    private fun nearby(a: Activity, title: String, plants: List<Plant>, home: Home?) {
        a.toast(R.string.pl_preparing)
        ensureBackgroundThread {
            val made = try {
                PlantsData.sendText(a, plants, home)
            } catch (_: Exception) {
                null
            }
            a.runOnUiThread {
                if (a.isFinishing || a.isDestroyed) return@runOnUiThread
                if (made == null) {
                    a.toast(R.string.pl_went_wrong)
                    return@runOnUiThread
                }
                if (!made.second) a.toast(R.string.pl_send_some_photos)
                val words = if (home != null) homeWords(a, home, plants) else plants.firstOrNull()?.let { plantWords(a, it) }.orEmpty()
                SendOnce(a, title, made.first, shareText = words)
            }
        }
    }

    private fun words(a: Activity, title: String, text: String) {
        try {
            a.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text).putExtra(Intent.EXTRA_SUBJECT, title), title))
        } catch (_: Exception) {
            a.toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    fun plantWords(a: Activity, p: Plant): String = buildString {
        append(p.name)
        if (p.scientific.isNotEmpty()) append(" (").append(p.scientific).append(")")
        append("\n")
        Task.entries.filter { p.every(it) > 0 }.forEach { t -> append(Care.taskName(a, t)).append(": ").append(Bits.everyWords(a, p.every(t)).lowercase()).append("\n") }
        if (p.isToxic) append(a.getString(R.string.pl_toxic_pets)).append("\n")
        if (p.notes.isNotEmpty()) append(p.notes).append("\n")
        append("\n").append(a.getString(R.string.pl_shared_from))
    }

    private fun homeWords(a: Activity, h: Home, plants: List<Plant>): String = buildString {
        append(h.name)
        if (h.place.isNotEmpty()) append(" (").append(h.place).append(")")
        append("\n\n")
        for (p in plants.sortedBy { h.spot(it.spotId)?.name.orEmpty() + it.name }) {
            append("• ").append(p.name)
            h.spot(p.spotId)?.let { append(" (").append(it.name).append(")") }
            val water = p.every(Task.WATER)
            if (water > 0) append(": ").append(Care.taskName(a, Task.WATER).lowercase()).append(" ").append(Bits.everyWords(a, water).lowercase())
            append("\n")
        }
        append("\n").append(a.getString(R.string.pl_shared_from))
    }
}
