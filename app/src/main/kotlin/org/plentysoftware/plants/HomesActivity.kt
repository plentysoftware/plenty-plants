package org.plentysoftware.plants

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask

/**
 * Homes and spots: each home has its own weather and climate (a town picked from a search), and spots inside it
 * (rooms, the patio, a garden bed), each with how much light it gets and whether it's outdoors.
 */
class HomesActivity : PlantsBaseActivity() {
    private val store by lazy { PlantStore.get(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private val changed = { runOnUiThread { if (!isDestroyed) draw() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.pl_homes))
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        PlantStore.onChange(changed)
        when {
            intent.getBooleanExtra(EXTRA_ADD, false) -> newHome(this)
            intent.getStringExtra(EXTRA_EDIT) != null -> store.home(intent.getStringExtra(EXTRA_EDIT))?.let { editHome(it) }
        }
    }

    override fun onDestroy() {
        PlantStore.removeListener(changed)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
        draw()
    }

    private fun draw() {
        col.removeAllViews()
        col.addView(Bits.note(this, getString(R.string.pl_homes_intro)))
        val prefs = PlantsPrefs(this)
        val plants = store.all()
        for (h in store.homes()) {
            col.addView(Bits.card(this, vertical = true) {
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    addView(Bits.tile(context, R.drawable.pl_ic_home, PlentyTheme.barColor(context), PlentyTheme.onColor(PlentyTheme.barColor(context))))
                    addView(LinearLayout(context).apply {
                        orientation = LinearLayout.VERTICAL
                        setPadding(Bits.dp(context, 12), 0, 0, 0)
                        addView(PlentyUi.text(context, h.name, 1.1f, bold = true))
                        val where = h.place.ifEmpty { getString(R.string.pl_no_place) }
                        val n = plants.count { it.homeId == h.id && it.isGrowing }
                        addView(PlentyUi.text(context, listOf(where, Bits.climateName(context, h.climate), resources.getQuantityString(R.plurals.pl_plants_n, n, n).replace(' ', '\u00A0')).joinToString(" · "), 0.85f).apply { alpha = 0.8f })
                        if (h.id == prefs.home && store.homes().size > 1) addView(PlentyUi.text(context, getString(R.string.pl_shown_now), 0.8f, color = Bits.green(context), bold = true))
                        Bits.whose(context, h.owner, h.share)?.let { addView(PlentyUi.text(context, it, 0.8f, color = Bits.green(context), bold = true)) }
                    }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    if (h.isMine) addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_edit_vector, getString(R.string.pl_edit_home_x, h.name), Bits.accentText(context)) { editHome(h) })
                })
                addView(Bits.label(context, getString(R.string.pl_spots)))
                val spotViews = h.spots.map { s ->
                    Bits.chip(context, s.name + " · " + (if (s.lux > 0) getString(R.string.pl_lux_short, s.lux) else Bits.lightName(context, s.light)) + if (s.outdoors) " · " + getString(R.string.pl_outdoors) else "", false, toggle = false) {
                        if (h.isMine) editSpot(h, s)
                    }
                } + if (h.isMine) listOf(Bits.chip(context, "+ " + getString(R.string.pl_add_spot), false, toggle = false) { addSpot(h) {} }) else emptyList()
                addView(Bits.flow(context, spotViews))
                if (h.id != prefs.home && store.homes().size > 1) addView(Bits.row(context, Bits.button(context, getString(R.string.pl_show_this_home), false) {
                    prefs.home = h.id
                    draw()
                }))
            })
        }
        col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_add_home), true, org.fossify.commons.R.drawable.ic_plus_vector) { newHome(this) }))
        if (org.plentysoftware.connect.Connect.client(this).isJoined) col.addView(Bits.note(this, getString(R.string.pl_homes_family_note)))
    }

    private fun editHome(h: Home) {
        PlentyDialogs.choose(this, h.name, null, listOf(
            PlentyChoice(getString(R.string.pl_rename), h.name) {
                PlentyDialogs.ask(this, getString(R.string.pl_rename), getString(R.string.pl_home_name_hint), h.name) { n -> ensureBackgroundThread { store.saveHome(h.copy(name = n)); PlantsSync.soon(this) } }
            },
            PlentyChoice(getString(R.string.pl_set_place), h.place.ifEmpty { getString(R.string.pl_set_place_info) }) { findPlace(this, h.place) { place -> if (place != null) savePlace(h, place) } },
            PlentyChoice(getString(R.string.pl_climate), Bits.climateName(this, h.climate)) {
                PlentyDialogs.choose(this, getString(R.string.pl_climate), getString(R.string.pl_climate_info), Climate.entries.map { cl ->
                    PlentyChoice(Bits.climateName(this, cl.key), climateInfo(cl)) { ensureBackgroundThread { store.saveHome(h.copy(climate = cl.key)); PlantsSync.soon(this) } }
                })
            },
            PlentyChoice(getString(R.string.pl_share_with), getString(R.string.pl_share_home_info)) { PlantsShare.home(this, h) },
            PlentyChoice(getString(R.string.pl_delete_home), getString(R.string.pl_delete_home_info), danger = true) {
                PlentyDialogs.show(this, getString(R.string.pl_delete_home_q, h.name), getString(R.string.pl_delete_home_body), getString(R.string.pl_delete), {
                    ensureBackgroundThread {
                        // to the recycle bin for 30 days; its plants stay, and go back in if it's put back
                        store.deleteHome(h)
                        if (h.remote.isNotEmpty()) PlantsSync.deleteRemote(this, PlantsSync.HOMES, h.remote) else PlantsSync.soon(this)
                        runOnUiThread { org.plentysoftware.bin.PlentyBin.tellIfPending(this) }
                    }
                }, getString(org.fossify.commons.R.string.cancel))
            },
        ))
    }

    private fun climateInfo(cl: Climate) = getString(when (cl) {
        Climate.TROPICAL -> R.string.pl_climate_tropical_info
        Climate.SUBTROPICAL -> R.string.pl_climate_subtropical_info
        Climate.ARID -> R.string.pl_climate_arid_info
        Climate.COOL -> R.string.pl_climate_cool_info
        Climate.TEMPERATE -> R.string.pl_climate_temperate_info
    })

    private fun savePlace(h: Home, place: Weather.Place) {
        ensureBackgroundThread {
            store.saveHome(h.copy(place = place.label, lat = place.lat, lon = place.lon, climate = if (h.hasPlace) h.climate else Climate.guess(place.lat).key))
            PlantsSync.soon(this)
            store.home(h.id)?.let { Weather.report(this, it, force = true) }
        }
    }

    private fun editSpot(h: Home, s: Spot) {
        PlentyDialogs.choose(this, s.name, null, listOf(
            PlentyChoice(getString(R.string.pl_rename), s.name) {
                PlentyDialogs.ask(this, getString(R.string.pl_rename), getString(R.string.pl_spot_name_hint), s.name) { n -> saveSpot(h, s.copy(name = n)) }
            },
            PlentyChoice(getString(R.string.pl_spot_light), Bits.lightName(this, s.light)) {
                PlentyDialogs.choose(this, getString(R.string.pl_spot_light), getString(R.string.pl_spot_light_info), Light.entries.map { l ->
                    PlentyChoice(Bits.lightName(this, l.key), lightInfo(l)) { saveSpot(h, s.copy(light = l.key)) }
                })
            },
            PlentyChoice(if (s.outdoors) getString(R.string.pl_make_indoors) else getString(R.string.pl_make_outdoors), getString(R.string.pl_outdoors_info)) { saveSpot(h, s.copy(outdoors = !s.outdoors)) },
            PlentyChoice(getString(R.string.pl_measure_light)) {
                startActivity(Intent(this, LightMeterActivity::class.java).putExtra(LightMeterActivity.EXTRA_HOME, h.id).putExtra(LightMeterActivity.EXTRA_SPOT, s.id))
            },
            PlentyChoice(getString(R.string.pl_delete_spot), getString(R.string.pl_delete_spot_info), danger = true) {
                ensureBackgroundThread {
                    store.saveHome(h.copy(spots = h.spots.filter { it.id != s.id }))
                    store.saveAll(store.all().filter { it.spotId == s.id }.map { it.copy(spotId = "", dirty = it.remote.isNotEmpty() || it.dirty, changed = System.currentTimeMillis()) })
                    PlantsSync.soon(this)
                }
            },
        ))
    }

    private fun lightInfo(l: Light) = getString(when (l) {
        Light.LOW -> R.string.pl_light_low_info
        Light.MEDIUM -> R.string.pl_light_medium_info
        Light.BRIGHT -> R.string.pl_light_bright_info
        Light.SUN -> R.string.pl_light_sun_info
    })

    private fun saveSpot(h: Home, s: Spot) {
        ensureBackgroundThread {
            val fresh = store.home(h.id) ?: return@ensureBackgroundThread
            store.saveHome(fresh.copy(spots = fresh.spots.map { if (it.id == s.id) s else it }))
            PlantsSync.soon(this)
        }
    }

    private fun addSpot(h: Home, then: (Spot) -> Unit) = Companion.addSpot(this, h, then)

    companion object {
        private const val EXTRA_ADD = "add"
        private const val EXTRA_EDIT = "edit"

        fun add(a: Activity) = a.startActivity(Intent(a, HomesActivity::class.java).putExtra(EXTRA_ADD, true))
        fun edit(a: Activity, id: String) = a.startActivity(Intent(a, HomesActivity::class.java).putExtra(EXTRA_EDIT, id))

        /** A new home: its name, then where it is (for the weather), then its first spots. */
        fun newHome(a: Activity, then: (Home) -> Unit = {}) {
            PlentyDialogs.ask(a, a.getString(R.string.pl_add_home), a.getString(R.string.pl_home_name_hint),
                note = a.getString(R.string.pl_home_name_note)) { name ->
                findPlace(a, "") { place ->
                    val home = Home(name = name, place = place?.label.orEmpty(), lat = place?.lat ?: 0.0, lon = place?.lon ?: 0.0,
                        climate = place?.let { Climate.guess(it.lat).key } ?: Climate.TEMPERATE.key,
                        spots = listOf(
                            Spot(name = a.getString(R.string.pl_spot_lounge), light = Light.MEDIUM.key),
                            Spot(name = a.getString(R.string.pl_spot_outside), light = Light.SUN.key, outdoors = true),
                        ),
                        share = PlantsPrefs(a).whoSees)
                    ensureBackgroundThread {
                        PlantStore.get(a).saveHome(home, touch = false)
                        if (PlantStore.get(a).homes().size == 1) PlantsPrefs(a).home = home.id
                        PlantsSync.soon(a)
                        if (home.hasPlace) Weather.report(a, home, force = true)
                        a.runOnUiThread {
                            a.toast(a.getString(R.string.pl_home_added, home.name))
                            then(home)
                        }
                    }
                }
            }
        }

        /**
         * Searches towns (Open-Meteo's place search) and hands back the one picked, or null for "Skip". Open-Meteo is
         * an online source, off to start with: the first time, it asks before anything is sent.
         */
        fun findPlace(a: Activity, initial: String, then: (Weather.Place?) -> Unit) {
            if (!Sources.isOn(a, Sources.WEATHER_OPENMETEO)) {
                askWeather(a, { findPlace(a, initial, then) }) { then(null) }
                return
            }
            PlentyDialogs.ask(a, a.getString(R.string.pl_where_is_it), a.getString(R.string.pl_town_hint), initial, note = a.getString(R.string.pl_town_note),
                yes = a.getString(R.string.pl_search_town)) { q ->
                ensureBackgroundThread {
                    val found = try {
                        Weather.search(q)
                    } catch (_: Exception) {
                        null
                    }
                    a.runOnUiThread {
                        if (a.isDestroyed) return@runOnUiThread
                        if (found == null) {
                            a.toast(R.string.pl_town_offline)
                            then(null)
                            return@runOnUiThread
                        }
                        if (found.isEmpty()) {
                            a.toast(a.getString(R.string.pl_town_none, q))
                            findPlace(a, q, then)
                            return@runOnUiThread
                        }
                        PlentyDialogs.choose(a, a.getString(R.string.pl_which_town), null, found.map { pl ->
                            PlentyChoice(pl.label, pl.country) { then(pl) }
                        } + PlentyChoice(a.getString(R.string.pl_skip_place), a.getString(R.string.pl_skip_place_info)) { then(null) })
                    }
                }
            }
        }

        /** Weather (Open-Meteo) is an online source, off to start with: says what it sends, and turns it on if you say so. */
        fun askWeather(a: Activity, on: () -> Unit, notNow: () -> Unit = {}) {
            PlentyDialogs.show(a, a.getString(R.string.pl_weather_ask_title), a.getString(R.string.pl_weather_ask), a.getString(R.string.pl_weather_turn_on), {
                Sources.setOn(a, Sources.WEATHER_OPENMETEO, true)
                on()
            }, a.getString(R.string.pl_not_now)) { notNow() }
        }

        fun addSpot(a: Activity, h: Home, then: (Spot) -> Unit) {
            PlentyDialogs.ask(a, a.getString(R.string.pl_add_spot), a.getString(R.string.pl_spot_name_hint)) { name ->
                PlentyDialogs.choose(a, a.getString(R.string.pl_spot_light), a.getString(R.string.pl_spot_light_info), Light.entries.map { l ->
                    PlentyChoice(Bits.lightName(a, l.key)) {
                        val s = Spot(name = name, light = l.key, outdoors = l == Light.SUN)
                        ensureBackgroundThread {
                            val fresh = PlantStore.get(a).home(h.id) ?: return@ensureBackgroundThread
                            PlantStore.get(a).saveHome(fresh.copy(spots = fresh.spots + s))
                            PlantsSync.soon(a)
                            a.runOnUiThread { then(s) }
                        }
                    }
                })
            }
        }
    }
}

/** Picks where a plant lives: a home, then a spot in it (or a new home or spot on the way). */
object PlacePicker {
    fun pick(a: Activity, homeId: String, spotId: String, then: (String, String) -> Unit) {
        val homes = PlantStore.get(a).homes()
        if (homes.isEmpty()) {
            HomesActivity.newHome(a) { h -> spot(a, h, spotId, then) }
            return
        }
        PlentyDialogs.choose(a, a.getString(R.string.pl_which_home), null, homes.map { h ->
            PlentyChoice(h.name, h.place.ifEmpty { null }) { spot(a, h, spotId, then) }
        } + PlentyChoice(a.getString(R.string.pl_add_home)) { HomesActivity.newHome(a) { h -> spot(a, h, spotId, then) } }, picked = homes.indexOfFirst { it.id == homeId })
    }

    private fun spot(a: Activity, h: Home, spotId: String, then: (String, String) -> Unit) {
        val fresh = PlantStore.get(a).home(h.id) ?: h
        PlentyDialogs.choose(a, a.getString(R.string.pl_which_spot, fresh.name), null, fresh.spots.map { s ->
            PlentyChoice(s.name, Bits.lightName(a, s.light) + if (s.outdoors) " · " + a.getString(R.string.pl_outdoors) else "") { then(fresh.id, s.id) }
        } + listOf(
            PlentyChoice(a.getString(R.string.pl_add_spot)) { HomesActivity.addSpot(a, fresh) { s -> then(fresh.id, s.id) } },
            PlentyChoice(a.getString(R.string.pl_no_spot_pick)) { then(fresh.id, "") },
        ), picked = fresh.spots.indexOfFirst { it.id == spotId })
    }
}
