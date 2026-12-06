package org.plentysoftware.plants

import android.app.Activity
import android.app.DatePickerDialog
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import java.text.DateFormat
import java.util.Calendar
import java.util.Date
import kotlin.math.PI
import kotlin.math.roundToInt

/**
 * The Tools tab's tools, one screen each: water calculator, repot checker, pet and kid safety, Queensland weeds, pests,
 * soil sensors, away mode, pot labels, propagation, the veggie calendar, supplies and care guides.
 */
class ToolActivity : PlantsBaseActivity() {
    private val store by lazy { PlantStore.get(this) }
    private val prefs by lazy { PlantsPrefs(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private var kind = ""
    private val listener: () -> Unit = { runOnUiThread { if (!isDestroyed && kind in LIVE) draw() } }

    // water calculator
    private var potCm = 18
    private var thirst = "average"
    private var light = Light.MEDIUM.key
    // repot checker
    private val repotSigns = LinkedHashSet<String>()
    private var repotPlant: Plant? = null
    // labels
    private val picked = LinkedHashSet<String>()
    // veggie calendar
    private var month = Calendar.getInstance().get(Calendar.MONTH) + 1
    private var climate: Climate? = null
    // guides, pests
    private var open = ""
    private var query = ""
    // sensors
    private var sensors: List<Sensors.Sensor>? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        kind = intent.getStringExtra(EXTRA_KIND).orEmpty()
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(titleOf(kind)))
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        PlantStore.onChange(listener)
        val home = store.home(prefs.home) ?: store.homes().firstOrNull()
        climate = home?.let { Climate.of(it.climate) }
        if (kind == SENSORS) loadSensors(false)
        draw()
    }

    override fun onDestroy() {
        PlantStore.removeListener(listener)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
    }

    private fun draw() {
        col.removeAllViews()
        when (kind) {
            WATER -> water()
            REPOT -> repot()
            SAFETY -> safety()
            WEEDS -> weeds()
            PESTS -> pests()
            SENSORS -> sensors()
            AWAY -> away()
            LABELS -> labels()
            PROPAGATION -> propagation()
            VEGGIE -> veggie()
            SUPPLIES -> supplies()
            GUIDES -> guides()
            else -> finish()
        }
    }

    private fun gap(dp: Int = 8) = col.addView(View(this), LinearLayout.LayoutParams(1, Bits.dp(this, dp)))
    private fun text(s: CharSequence, scale: Float = 0.92f, bold: Boolean = false) = PlentyUi.text(this, s, scale, bold = bold)
    private fun bullet(parent: LinearLayout, s: String) = parent.addView(PlentyUi.text(this, "•  $s", 0.9f).apply { setPadding(0, Bits.dp(this@ToolActivity, 3), 0, Bits.dp(this@ToolActivity, 3)) })
    private fun growing() = store.all().filter { it.isGrowing }.sortedBy { it.name.lowercase() }

    // -------------------------------------------------------------------------------------------- water calculator

    private fun water() {
        col.addView(Bits.note(this, getString(R.string.pl_water_calc_info)))
        col.addView(Bits.label(this, getString(R.string.pl_pot_size)))
        col.addView(Bits.flow(this, listOf(10, 12, 15, 18, 20, 25, 30, 35, 40, 50).map { cm ->
            Bits.chip(this, Units.pot(this, cm), cm == potCm) { potCm = cm; draw() }
        }))
        col.addView(Bits.label(this, getString(R.string.pl_kind_of_plant)))
        col.addView(Bits.flow(this, listOf("dry" to R.string.pl_thirst_dry, "average" to R.string.pl_thirst_average, "thirsty" to R.string.pl_thirst_thirsty).map { (k, s) ->
            Bits.chip(this, getString(s), thirst == k) { thirst = k; draw() }
        }))
        col.addView(Bits.label(this, getString(R.string.pl_dx_light)))
        col.addView(Bits.flow(this, Light.entries.map { l -> Bits.chip(this, Bits.lightName(this, l.key), light == l.key) { light = l.key; draw() } }))
        val home = store.home(prefs.home) ?: store.homes().firstOrNull()
        val warm = Weather.isWarmSeason(home)
        // a pot about as tall as it is wide, a little narrower at the bottom
        val r = potCm / 2.0
        val litres = PI * r * r * potCm * 0.8 / 1000.0
        val ml = (litres * 1000 * when (thirst) { "dry" -> 0.15; "thirsty" -> 0.3; else -> 0.22 } / 10).roundToInt() * 10
        var days = when (thirst) { "dry" -> 14.0; "thirsty" -> 4.0; else -> 7.0 }
        days *= when (Light.of(light)) { Light.LOW -> 1.5; Light.MEDIUM -> 1.2; Light.SUN -> 0.8; else -> 1.0 }
        days *= when { potCm <= 12 -> 0.8; potCm >= 30 -> 1.3; else -> 1.0 }
        if (!warm) days *= if (thirst == "dry") 2.0 else 1.5
        val every = days.roundToInt().coerceIn(2, 30)
        col.addView(Bits.label(this, getString(R.string.pl_about_right)))
        col.addView(Bits.card(this, vertical = true) {
            addView(Bits.iconLine(context, R.drawable.pl_ic_water, Units.water(context, ml), Bits.cool(context), bold = true))
            addView(Bits.iconLine(context, R.drawable.pl_ic_calendar, Bits.everyWords(context, every) + "  ·  " + getString(if (warm) R.string.pl_warm_season else R.string.pl_cool_season), Bits.green(context), bold = true).apply {
                setPadding(0, Bits.dp(context, 6), 0, 0)
            })
            addView(PlentyUi.text(context, getString(if (org.plentysoftware.theme.PlentyRegion.metric(context)) R.string.pl_water_calc_check else R.string.pl_water_calc_check_in), 0.88f).apply { alpha = 0.85f; setPadding(0, Bits.dp(context, 10), 0, 0) })
        })
        val plants = growing()
        if (plants.isNotEmpty()) col.addView(Bits.button(this, getString(R.string.pl_use_for_plant), true, R.drawable.pl_ic_plants) {
            PlentyDialogs.choose(this, getString(R.string.pl_use_for_plant), getString(R.string.pl_use_for_plant_info, Bits.everyWords(this, every)), plants.filter { !it.viewOnly }.map { p ->
                PlentyChoice(p.name, Bits.everyWords(this, p.every(Task.WATER))) {
                    ensureBackgroundThread {
                        // the plant's numbers are its warm-season ones: put back what the cool season stretched
                        val base = if (warm) every else (every / (if (thirst == "dry") 2.0 else 1.5)).roundToInt().coerceAtLeast(2)
                        store.get(p.id)?.let { x -> store.save(x.copy(every = x.every + (Task.WATER.key to base), potCm = if (x.potCm == 0) potCm else x.potCm)) }
                        PlantsSync.soon(this)
                    }
                    toast(getString(R.string.pl_set_for, p.name))
                }
            })
        }.apply { layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 8) } })
    }

    // -------------------------------------------------------------------------------------------- repot checker

    private fun repot() {
        val p = repotPlant
        col.addView(Bits.label(this, getString(R.string.pl_dx_which_plant)))
        col.addView(Bits.card(this) {
            addView(Bits.photo(context, p, 44))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, p?.name ?: getString(R.string.pl_any_plant), 1f, bold = true))
                if (p != null) {
                    val repotted = p.log.lastOrNull { it.kind == LogEntry.REPOT }?.at
                    val words = if (repotted != null) getString(R.string.pl_repot_last, PlentyUi.ago(context, repotted))
                    else getString(R.string.pl_repot_since, PlentyUi.ago(context, p.created))
                    addView(PlentyUi.text(context, words +
                        if (p.potCm > 0) " · " + Units.pot(context, p.potCm) else "", 0.85f).apply { alpha = 0.8f })
                }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, getString(R.string.pl_change), 0.9f, color = Bits.accentText(context), bold = true))
            Bits.clickable(this) {
                PlentyDialogs.choose(this@ToolActivity, getString(R.string.pl_dx_which_plant), null, growing().map { x ->
                    PlentyChoice(x.name) { repotPlant = x; draw() }
                } + PlentyChoice(getString(R.string.pl_any_plant)) { repotPlant = null; draw() }, picked = p?.let { x -> growing().indexOfFirst { it.id == x.id } } ?: growing().size)
            }
        })
        col.addView(Bits.label(this, getString(R.string.pl_repot_signs)))
        val signs = listOf(
            "roots_out" to R.string.pl_rp_roots_out, "circling" to R.string.pl_rp_circling, "runs_through" to R.string.pl_rp_runs_through,
            "dries_fast" to R.string.pl_rp_dries_fast, "tips" to R.string.pl_rp_tips, "slow" to R.string.pl_rp_slow, "crust" to R.string.pl_rp_crust,
            "pushed_up" to R.string.pl_rp_pushed_up,
        )
        col.addView(Bits.flow(this, signs.map { (k, s) -> Bits.chip(this, getString(s), k in repotSigns) { if (k in repotSigns) repotSigns.remove(k) else repotSigns.add(k); draw() } }))
        // two years in the same mix counts as a sign of its own
        val years = p?.let { (System.currentTimeMillis() - (it.log.lastOrNull { e -> e.kind == LogEntry.REPOT }?.at ?: it.created)) / (365.25 * 86_400_000L) } ?: 0.0
        var score = repotSigns.sumOf { if (it == "roots_out" || it == "circling" || it == "pushed_up") 2 else 1 }
        if (years >= 2) score += 2
        val home = store.home(p?.homeId) ?: store.home(prefs.home) ?: store.homes().firstOrNull()
        val warm = Weather.isWarmSeason(home)
        val (verdict, colour) = when {
            score >= 3 -> getString(R.string.pl_repot_now) to Bits.warm(this)
            score >= 1 -> getString(R.string.pl_repot_soon) to Bits.cool(this)
            else -> getString(R.string.pl_repot_not_yet) to Bits.green(this)
        }
        col.addView(Bits.label(this, getString(R.string.pl_verdict)))
        col.addView(Bits.card(this, vertical = true) {
            addView(Bits.iconLine(context, R.drawable.pl_ic_pot, verdict, colour, bold = true))
            if (years >= 2) addView(PlentyUi.text(context, getString(R.string.pl_repot_years, years.toInt()), 0.88f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
            if (score >= 1) {
                addView(PlentyUi.text(context, getString(if (warm) R.string.pl_repot_season_good else R.string.pl_repot_season_wait), 0.88f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
                val now = p?.potCm ?: 0
                if (now > 0) addView(PlentyUi.text(context, getString(R.string.pl_repot_next_size, Units.pot(context, now + if (now < 20) 2 else 5)), 0.88f, bold = true).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
                listOf(R.string.pl_repot_tip1, R.string.pl_repot_tip2, R.string.pl_repot_tip3).forEach { bullet(this, getString(it)) }
            }
        })
        if (p != null && score >= 1 && !p.viewOnly) col.addView(Bits.button(this, getString(R.string.pl_mark_repotted), true, R.drawable.pl_ic_pot) {
            PlentyDialogs.choose(this, getString(R.string.pl_new_pot_size), null, listOf(0, 12, 15, 18, 20, 25, 30, 35, 40, 50).map { cm ->
                PlentyChoice(if (cm == 0) getString(R.string.pl_same_pot) else Units.pot(this, cm)) {
                    ensureBackgroundThread {
                        store.logCare(p.id, Task.REPOT, LogEntry(kind = LogEntry.REPOT, by = PlantsSync.myName(this)))
                        if (cm > 0) store.get(p.id)?.let { x -> store.save(x.copy(potCm = cm)) }
                        PlantsSync.soon(this)
                    }
                    repotSigns.clear()
                    toast(R.string.pl_logged)
                }
            })
        }.apply { layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 8) } })
    }

    // -------------------------------------------------------------------------------------------- pet and kid safety

    private fun safety() {
        col.addView(Bits.label(this, getString(R.string.pl_who_lives_here)))
        val house = prefs.household
        col.addView(Bits.flow(this, listOf("dog" to R.string.pl_dogs, "cat" to R.string.pl_cats, "kids" to R.string.pl_kids).map { (k, s) ->
            Bits.chip(this, getString(s), k in house) { prefs.household = if (k in house) house - k else house + k; draw() }
        }))
        val plants = growing()
        val toxic = plants.filter { it.isToxic }
        val unknown = plants.filter { it.toxicity.isEmpty() }
        col.addView(Bits.label(this, getString(R.string.pl_your_plants)))
        col.addView(Bits.card(this, vertical = true) {
            addView(Bits.iconLine(context, R.drawable.pl_ic_shield,
                if (toxic.isEmpty()) getString(R.string.pl_safety_none_toxic) else resources.getQuantityString(R.plurals.pl_safety_toxic_n, toxic.size, toxic.size),
                if (toxic.isEmpty()) Bits.green(context) else Bits.danger(context), bold = true))
            if (house.isEmpty() && toxic.isNotEmpty()) addView(PlentyUi.text(context, getString(R.string.pl_safety_set_house), 0.86f).apply { alpha = 0.8f; setPadding(0, Bits.dp(context, 6), 0, 0) })
        })
        for (p in toxic) col.addView(plantLine(p, p.toxicNote.ifEmpty { getString(R.string.pl_toxic_generic) }, Bits.danger(this)))
        if (unknown.isNotEmpty()) {
            col.addView(Bits.label(this, getString(R.string.pl_safety_unknown)))
            col.addView(Bits.note(this, getString(R.string.pl_safety_unknown_info)))
            for (p in unknown) col.addView(plantLine(p, getString(R.string.pl_safety_check), Bits.warm(this)))
        }
        // pet-safe plants to try, from the care library
        val safe = Library.all(this).filter { it.toxic == "safe" && it.kind == "indoor" }.sortedBy { it.name }
        if (safe.isNotEmpty()) {
            col.addView(Bits.label(this, getString(R.string.pl_safe_to_try)))
            col.addView(Bits.flow(this, safe.map { e -> Bits.chip(this, e.name, false, toggle = false) { libraryEntry(e) } }))
        }
        col.addView(Bits.label(this, getString(R.string.pl_if_eaten)))
        col.addView(Bits.card(this, vertical = true) {
            listOf(R.string.pl_if_eaten_people, R.string.pl_if_eaten_pets, R.string.pl_if_eaten_bring).forEach { bullet(this, getString(it)) }
        })
        col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_call_poisons), true) { dial("131126") },
            Bits.button(this, "ASPCA", false) { Photos.openUrl(this, "https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants") },
        ))
        col.addView(Bits.note(this, getString(R.string.pl_safety_note)))
    }

    private fun dial(number: String) = try {
        startActivity(Intent(Intent.ACTION_DIAL, android.net.Uri.parse("tel:$number")))
    } catch (_: Exception) {
        toast(number)
    }

    private fun plantLine(p: Plant, info: String, colour: Int): View = Bits.card(this) {
        addView(Bits.photo(context, p, 44))
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), 0, 0, 0)
            addView(PlentyUi.text(context, p.name, 1f, bold = true))
            addView(PlentyUi.text(context, info, 0.85f, color = colour))
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        contentDescription = p.name + ", " + info
        Bits.clickable(this) { startActivity(Intent(this@ToolActivity, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id)) }
    }

    // -------------------------------------------------------------------------------------------- weeds

    private fun weeds() {
        col.addView(Bits.note(this, getString(R.string.pl_weeds_info)))
        val mine = growing().mapNotNull { p -> Weeds.find(this, p.scientific)?.let { p to it } }
        if (mine.isNotEmpty()) {
            col.addView(Bits.label(this, getString(R.string.pl_weeds_yours)))
            for ((p, w) in mine) col.addView(plantLine(p, w.name + " · " + getString(if (w.restricted) R.string.pl_restricted else R.string.pl_env_weed), Bits.danger(this)))
        }
        val all = Weeds.all(this)
        for ((restricted, title) in listOf(true to R.string.pl_weeds_restricted, false to R.string.pl_weeds_other)) {
            col.addView(Bits.label(this, getString(title)))
            for (w in all.filter { it.restricted == restricted }) col.addView(expander(w.key, w.name, w.sci) {
                addView(PlentyUi.text(context, w.look, 0.9f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
                addView(PlentyUi.text(context, w.why, 0.9f, color = Bits.danger(context)).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
                addView(PlentyUi.text(context, getString(R.string.pl_how_to_remove), 0.8f, color = Bits.green(context), bold = true).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
                addView(PlentyUi.text(context, w.remove, 0.9f))
            })
        }
        col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_call_biosecurity), true) { dial("132523") },
            Bits.button(this, getString(R.string.pl_more_info), false) { Photos.openUrl(this, Weeds.moreUrl.ifEmpty { "https://www.business.qld.gov.au" }) },
        ))
        col.addView(Bits.note(this, getString(R.string.pl_weeds_note)))
    }

    /** A card that opens to show more. */
    private fun expander(key: String, title: String, sub: String, icon: Int? = null, body: LinearLayout.() -> Unit): View = Bits.card(this, vertical = true) {
        gravity = Gravity.CENTER_VERTICAL
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = Bits.dp(context, 36)
            if (icon != null) addView(android.widget.ImageView(context).apply {
                setImageResource(icon)
                imageTintList = android.content.res.ColorStateList.valueOf(Bits.green(context))
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(Bits.dp(context, 22), Bits.dp(context, 22)).apply { marginEnd = Bits.dp(context, 12) })
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(context, title, 1f, bold = true))
                if (sub.isNotEmpty()) addView(PlentyUi.text(context, sub, 0.82f).apply { setTypeface(typeface, android.graphics.Typeface.ITALIC); alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, if (open == key) "–" else "+", 1.3f, color = Bits.accentText(context), bold = true))
        })
        if (open == key) body()
        contentDescription = title + ", " + getString(if (open == key) R.string.pl_open_word else R.string.pl_closed_word)
        androidx.core.view.ViewCompat.setStateDescription(this, getString(if (open == key) R.string.pl_open_word else R.string.pl_closed_word))
        Bits.clickable(this) { open = if (open == key) "" else key; draw() }
    }

    // -------------------------------------------------------------------------------------------- pests

    private fun pests() {
        col.addView(Bits.note(this, getString(R.string.pl_pests_info)))
        for (p in Pests.all(this)) col.addView(expander(p.key, p.name, "") {
            addView(PlentyUi.text(context, p.signs, 0.9f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            addView(PlentyUi.text(context, p.what, 0.86f).apply { alpha = 0.85f; setPadding(0, Bits.dp(context, 4), 0, 0) })
            addView(PlentyUi.text(context, getString(R.string.pl_natural_first), 0.8f, color = Bits.green(context), bold = true).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            p.steps.forEachIndexed { i, s -> addView(PlentyUi.text(context, "${i + 1}.  $s", 0.9f).apply { setPadding(0, Bits.dp(context, 3), 0, Bits.dp(context, 3)) }) }
            if (p.ifNeeded.isNotEmpty()) addView(PlentyUi.text(context, p.ifNeeded, 0.86f).apply { alpha = 0.85f; setPadding(0, Bits.dp(context, 6), 0, 0) })
        })
        gap()
        col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_diagnose_a_plant), true, R.drawable.pl_ic_diagnose) { startActivity(Intent(this, DiagnoseActivity::class.java)) }))
    }

    // -------------------------------------------------------------------------------------------- soil sensors

    private fun loadSensors(force: Boolean) {
        ensureBackgroundThread {
            val list = try { Sensors.all(this, force) } catch (_: Exception) { emptyList() }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                sensors = list
                draw()
            }
        }
    }

    private fun sensors() {
        val list = sensors
        if (!list.isNullOrEmpty()) col.addView(Bits.note(this, getString(R.string.pl_sensors_info)))
        if (list == null) {
            col.addView(Bits.empty(this, getString(R.string.pl_loading)))
            return
        }
        if (list.isEmpty()) {
            col.addView(Bits.card(this, vertical = true) {
                addView(Bits.iconLine(context, R.drawable.pl_ic_sensor, Sensors.problem ?: getString(R.string.pl_sensors_none), Bits.warm(context), bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_sensors_setup), 0.88f).apply { setPadding(Bits.dp(context, 32), Bits.dp(context, 6), 0, 0) })
            })
            col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_try_again), false) { sensors = null; draw(); loadSensors(true) }))
            return
        }
        val plants = store.all()
        for (s in list) {
            val users = plants.filter { it.sensor == s.entity }
            col.addView(Bits.card(this) {
                addView(Bits.tile(context, R.drawable.pl_ic_sensor, Bits.soft(context, 0xFF3C4C63.toInt()), Bits.cool(context), 44))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(Bits.dp(context, 12), 0, 0, 0)
                    addView(PlentyUi.text(context, s.name.ifEmpty { s.entity }, 1f, bold = true))
                    addView(PlentyUi.text(context, if (users.isEmpty()) getString(R.string.pl_sensor_unused) else users.joinToString(", ") { it.name }, 0.85f).apply { alpha = 0.8f })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                val dry = users.any { s.value < it.dryBelow }
                addView(PlentyUi.text(context, "${s.value}%", 1.15f, color = if (dry) Bits.warm(context) else Bits.green(context), bold = true))
                contentDescription = s.name + ", " + s.value + "%"
                Bits.clickable(this) {
                    PlentyDialogs.choose(this@ToolActivity, getString(R.string.pl_sensor_for), s.name, growing().filter { !it.viewOnly }.map { p ->
                        PlentyChoice(p.name, if (p.sensor == s.entity) getString(R.string.pl_sensor_in_use) else null) {
                            ensureBackgroundThread { store.get(p.id)?.let { x -> store.save(x.copy(sensor = if (x.sensor == s.entity) "" else s.entity)) }; PlantsSync.soon(this@ToolActivity) }
                        }
                    })
                }
            })
        }
        col.addView(Bits.button(this, getString(R.string.pl_refresh), false) { sensors = null; draw(); loadSensors(true) }.apply {
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 8) }
        })
    }

    // -------------------------------------------------------------------------------------------- away mode

    private fun away() {
        val until = prefs.awayUntil
        val away = until > System.currentTimeMillis()
        col.addView(Bits.card(this, vertical = true) {
            addView(Bits.iconLine(context, if (away) R.drawable.pl_ic_away else R.drawable.pl_ic_home, if (away) getString(R.string.pl_away_until, Units.date(context, until)) else getString(R.string.pl_away_off), if (away) Bits.warm(context) else Bits.green(context), bold = true))
            addView(PlentyUi.text(context, getString(R.string.pl_away_info), 0.88f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
        })
        if (away) col.addView(Bits.button(this, getString(R.string.pl_im_home), true, R.drawable.pl_ic_home) {
            prefs.awayUntil = 0
            Reminders.schedule(this)
            draw()
        }) else {
            col.addView(Bits.label(this, getString(R.string.pl_away_for)))
            col.addView(Bits.flow(this, listOf(3, 7, 14, 21).map { d ->
                Bits.chip(this, resources.getQuantityString(R.plurals.pl_days, d, d), false, toggle = false) { setAway(Care.startOfDay() + (d + 1) * 86_400_000L) }
            } + Bits.chip(this, getString(R.string.pl_pick_date), false, toggle = false) {
                val cal = Calendar.getInstance().apply { add(Calendar.DAY_OF_YEAR, 7) }
                DatePickerDialog(this, { _, y, m, d ->
                    setAway(Care.startOfDay(Calendar.getInstance().apply { set(y, m, d) }.timeInMillis) + 86_400_000L)
                }, cal.get(Calendar.YEAR), cal.get(Calendar.MONTH), cal.get(Calendar.DAY_OF_MONTH)).apply {
                    datePicker.minDate = System.currentTimeMillis()
                }.show()
            }))
        }
        col.addView(Bits.label(this, getString(R.string.pl_plant_sitter)))
        col.addView(Bits.note(this, getString(R.string.pl_plant_sitter_info)))
        col.addView(Bits.button(this, getString(R.string.pl_share_sitter_note), !away, R.drawable.pl_ic_note) { shareSitterNote(if (away) until else Care.startOfDay() + 8 * 86_400_000L) })
    }

    private fun setAway(until: Long) {
        prefs.awayUntil = until
        Reminders.schedule(this)
        draw()
    }

    /** What each plant needs while you're away: where it is, and the days to water. */
    private fun shareSitterNote(until: Long) {
        val homes = store.homes()
        val fmt = java.text.SimpleDateFormat("EEE d MMM", java.util.Locale.getDefault())
        val text = buildString {
            append(getString(R.string.pl_sitter_title)).append("\n\n")
            for ((homeId, plants) in growing().filter { it.every(Task.WATER) > 0 }.groupBy { it.homeId }) {
                val h = homes.firstOrNull { it.id == homeId }
                if (h != null) append(h.name.uppercase()).append("\n")
                for (p in plants.sortedBy { h?.spot(it.spotId)?.name.orEmpty() }) {
                    val every = Care.interval(this@ToolActivity, p, Task.WATER, h)
                    val last = p.last(Task.WATER).takeIf { it > 0 } ?: System.currentTimeMillis()
                    val days = ArrayList<String>()
                    var next = Care.startOfDay(last) + every * 86_400_000L
                    while (next < Care.startOfDay()) next += every * 86_400_000L
                    while (next < until && days.size < 10) { days.add(fmt.format(Date(next))); next += every * 86_400_000L }
                    append("• ").append(p.name)
                    h?.spot(p.spotId)?.let { append(" (").append(it.name).append(")") }
                    append(": ")
                    append(if (days.isEmpty()) getString(R.string.pl_sitter_none) else getString(R.string.pl_sitter_water, days.joinToString(", ")))
                    if (p.notes.isNotBlank()) append("\n   ").append(p.notes.lines().first())
                    append("\n")
                }
                append("\n")
            }
            append(getString(R.string.pl_sitter_footer))
        }
        startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text)
            .putExtra(Intent.EXTRA_SUBJECT, getString(R.string.pl_sitter_title)), getString(R.string.pl_share_sitter_note)))
    }

    // -------------------------------------------------------------------------------------------- pot labels

    private fun labels() {
        col.addView(Bits.note(this, getString(R.string.pl_labels_info)))
        val plants = growing()
        if (plants.isEmpty()) {
            col.addView(Bits.empty(this, getString(R.string.pl_no_plants_yet)))
            return
        }
        col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_select_all), false) { picked.addAll(plants.map { it.id }); draw() },
            Bits.button(this, getString(R.string.pl_select_none), false) { picked.clear(); draw() },
        ))
        gap()
        col.addView(Bits.flow(this, plants.map { p -> Bits.chip(this, p.name, p.id in picked) { if (p.id in picked) picked.remove(p.id) else picked.add(p.id); draw() } }))
        gap(12)
        val chosen = plants.filter { it.id in picked }
        col.addView(Bits.button(this, if (chosen.isEmpty()) getString(R.string.pl_pick_plants) else resources.getQuantityString(R.plurals.pl_make_labels, chosen.size, chosen.size), chosen.isNotEmpty(), R.drawable.pl_ic_qr) {
            if (chosen.isNotEmpty()) Labels.share(this, chosen)
        })
        gap()
        col.addView(Bits.button(this, getString(R.string.pl_scan_label), false, R.drawable.pl_ic_qr) { LabelScan.start(this) })
    }

    // -------------------------------------------------------------------------------------------- propagation

    private fun propagation() {
        val all = store.all()
        val going = all.filter { it.status == Plant.PROPAGATING }.sortedByDescending { it.created }
        col.addView(Bits.button(this, getString(R.string.pl_add_cutting), true, R.drawable.pl_ic_cutting) {
            val parents = all.filter { it.status == Plant.GROWING }.sortedBy { it.name.lowercase() }
            if (parents.isEmpty()) toast(R.string.pl_no_plants_yet)
            else PlentyDialogs.choose(this, getString(R.string.pl_cutting_from_which), null, parents.map { p -> PlentyChoice(p.name) { PlantActivity.addCutting(this, p) } })
        })
        col.addView(Bits.label(this, getString(R.string.pl_on_the_go)))
        if (going.isEmpty()) col.addView(Bits.empty(this, getString(R.string.pl_no_cuttings)))
        for (p in going) {
            val parent = all.firstOrNull { it.id == p.parentId }
            val days = Care.days(p.created, System.currentTimeMillis())
            col.addView(Bits.card(this) {
                addView(Bits.photo(context, p, 44))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(Bits.dp(context, 12), 0, Bits.dp(context, 8), 0)
                    addView(PlentyUi.text(context, p.name, 1f, bold = true))
                    addView(PlentyUi.text(context, listOfNotNull(parent?.let { getString(R.string.pl_from_parent, it.name) }, resources.getQuantityString(R.plurals.pl_days_old, days, days)).joinToString(" · "), 0.85f).apply { alpha = 0.8f })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                if (!p.viewOnly) addView(PlentyUi.text(context, getString(R.string.pl_rooted), 0.9f, color = Bits.accentText(context), bold = true).apply {
                    setPadding(Bits.dp(context, 10), Bits.dp(context, 10), Bits.dp(context, 4), Bits.dp(context, 10))
                    contentDescription = getString(R.string.pl_rooted_info, p.name)
                    Bits.clickable(this) {
                        ensureBackgroundThread {
                            store.get(p.id)?.let { x ->
                                val parentEvery = parent?.every ?: emptyMap()
                                store.save(x.copy(status = Plant.GROWING, every = parentEvery.ifEmpty { x.every }))
                                store.logCare(x.id, null, LogEntry(kind = LogEntry.NOTE, by = PlantsSync.myName(this@ToolActivity), text = getString(R.string.pl_rooted_log)))
                            }
                            PlantsSync.soon(this@ToolActivity)
                        }
                        toast(getString(R.string.pl_now_growing, p.name))
                    }
                })
                Bits.clickable(this) { startActivity(Intent(this@ToolActivity, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id)) }
            })
        }
        Guides.all(this).firstOrNull { it.icon == "pl_ic_cutting" }?.let { g ->
            col.addView(Bits.label(this, g.title))
            col.addView(Bits.card(this, vertical = true) { g.points.forEach { bullet(this, it) } })
        }
    }

    // -------------------------------------------------------------------------------------------- veggie calendar

    private fun veggie() {
        val c = climate ?: Climate.TEMPERATE
        col.addView(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_weather, Bits.soft(context, 0xFF2D6A45.toInt()), Bits.green(context), 44))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_climate), 0.8f).apply { alpha = 0.8f })
                addView(PlentyUi.text(context, Bits.climateName(context, c.key), 1f, bold = true))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, getString(R.string.pl_change), 0.9f, color = Bits.accentText(context), bold = true))
            Bits.clickable(this) {
                PlentyDialogs.choose(this@ToolActivity, getString(R.string.pl_climate), null, Climate.entries.map { x -> PlentyChoice(Bits.climateName(this@ToolActivity, x.key)) { climate = x; draw() } }, picked = Climate.entries.indexOf(c))
            }
        })
        val months = java.text.DateFormatSymbols.getInstance().shortMonths.take(12)
        col.addView(Bits.label(this, getString(R.string.pl_month)))
        col.addView(Bits.flow(this, months.mapIndexed { i, name -> Bits.chip(this, name, month == i + 1) { month = i + 1; draw() } }))
        val now = Veggies.sowNow(this, c, month)
        col.addView(Bits.label(this, getString(R.string.pl_sow_in, java.text.DateFormatSymbols.getInstance().months[month - 1])))
        col.addView(Bits.card(this, vertical = true) {
            if (now.isEmpty()) addView(PlentyUi.text(context, getString(R.string.pl_sow_nothing), 0.92f))
            else now.forEach { bullet(this, it) }
        })
        col.addView(Bits.label(this, getString(R.string.pl_whole_year)))
        col.addView(Bits.card(this, vertical = true) {
            val sun = 0xFFE8B23A.toInt()
            val off = PlentyTheme.mix(PlentyUi.cardColor(context), getProperTextColor(), 0.12f)
            for (v in Veggies.all(context)) {
                val sow = v.sow[c.key] ?: emptyList()
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
                    addView(PlentyUi.text(context, v.name, 0.85f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.2f))
                    for (m in 1..12) addView(View(context).apply {
                        background = PlentyUi.rounded(context, if (m in sow) sun else off, 3, stroke = if (m == month) getProperTextColor() else 0)
                    }, LinearLayout.LayoutParams(0, Bits.dp(context, 14), 0.15f).apply { marginStart = Bits.dp(context, 2) })
                    contentDescription = v.name + ": " + if (sow.isEmpty()) getString(R.string.pl_sow_not_here) else sow.joinToString(", ") { months[it - 1] }
                })
            }
        })
        col.addView(Bits.note(this, getString(R.string.pl_veggie_note)))
    }

    // -------------------------------------------------------------------------------------------- supplies

    private fun supplies() {
        col.addView(Bits.button(this, getString(R.string.pl_add_supply), true, org.fossify.commons.R.drawable.ic_plus_vector) { editSupply(null) })
        val list = store.supplies().sortedWith(compareByDescending<Supply> { it.low }.thenBy { it.name.lowercase() })
        if (list.isEmpty()) {
            col.addView(Bits.empty(this, getString(R.string.pl_supplies_empty)))
            return
        }
        col.addView(Bits.label(this, getString(R.string.pl_supplies)))
        for (s in list) col.addView(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_box, Bits.soft(context, if (s.low) 0xFF8A4A00.toInt() else 0xFF2D6A45.toInt()), if (s.low) Bits.warm(context) else Bits.green(context), 40))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, s.name, 1f, bold = true))
                val sub = listOf(s.amount, s.note).filter { it.isNotBlank() }.joinToString(" · ")
                if (sub.isNotEmpty()) addView(PlentyUi.text(context, sub, 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(Bits.chip(context, getString(if (s.low) R.string.pl_running_low else R.string.pl_plenty_left), s.low, toggle = false) {
                ensureBackgroundThread { store.saveSupply(s.copy(low = !s.low)) }
            })
            contentDescription = s.name + if (s.low) ", " + getString(R.string.pl_running_low) else ""
            Bits.clickable(this) { editSupply(s) }
        })
    }

    private fun editSupply(s: Supply?) {
        if (s == null) {
            PlentyDialogs.ask(this, getString(R.string.pl_add_supply), getString(R.string.pl_supply_hint)) { n -> ensureBackgroundThread { store.saveSupply(Supply(name = n)) } }
            return
        }
        PlentyDialogs.choose(this, s.name, null, listOf(
            PlentyChoice(getString(R.string.pl_rename)) { PlentyDialogs.ask(this, getString(R.string.pl_rename), getString(R.string.pl_supply_hint), s.name) { n -> ensureBackgroundThread { store.saveSupply(s.copy(name = n)) } } },
            PlentyChoice(getString(R.string.pl_amount), s.amount.ifEmpty { null }) { PlentyDialogs.ask(this, getString(R.string.pl_amount), getString(R.string.pl_amount_hint), s.amount) { n -> ensureBackgroundThread { store.saveSupply(s.copy(amount = n)) } } },
            PlentyChoice(getString(R.string.pl_note), s.note.ifEmpty { null }) { PlentyDialogs.ask(this, getString(R.string.pl_note), getString(R.string.pl_supply_note_hint), s.note) { n -> ensureBackgroundThread { store.saveSupply(s.copy(note = n)) } } },
            PlentyChoice(getString(R.string.pl_delete), danger = true) { ensureBackgroundThread { store.deleteSupply(s.id) } },
        ))
    }

    // -------------------------------------------------------------------------------------------- care guides

    private fun guides() {
        for (g in Guides.all(this)) {
            val icon = resources.getIdentifier(g.icon, "drawable", packageName).takeIf { it != 0 } ?: R.drawable.pl_ic_note
            col.addView(expander(g.title, g.title, "", icon) {
                addView(View(context), LinearLayout.LayoutParams(1, Bits.dp(context, 6)))
                g.points.forEach { bullet(this, it) }
            })
        }
        col.addView(Bits.label(this, getString(R.string.pl_care_library)))
        val results = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        lateinit var fill: () -> Unit
        col.addView(Bits.searchBox(this, Bits.searchField(this, getString(R.string.pl_search_library), query) { query = it; fill() }))
        col.addView(results)
        fill = {
            results.removeAllViews()
            val list = if (query.isBlank()) Library.all(this).sortedBy { it.name } else Library.search(this, query)
            for (e in list.take(80)) results.addView(Bits.card(this) {
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(PlentyUi.text(context, e.name, 1f, bold = true))
                    addView(PlentyUi.text(context, listOf(Bits.lightName(context, e.light), Bits.everyWords(context, e.waterWarm)).joinToString(" · "), 0.84f).apply { alpha = 0.8f })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                if (e.isToxic) addView(PlentyUi.text(context, getString(R.string.pl_toxic_badge), 0.75f, color = Bits.danger(context), bold = true))
                contentDescription = e.name
                Bits.clickable(this) {
                    libraryEntry(e)
                }
            })
        }
        fill()
    }

    /** A care library plant: what it is, how to keep it, and Add to my plants. */
    private fun libraryEntry(e: Library.Entry) {
        val msg = buildString {
            if (e.sci.isNotEmpty()) append(e.sci).append("\n\n")
            append(e.about)
            if (e.tips.isNotEmpty()) append("\n\n").append(e.tips.joinToString("\n") { "• $it" })
            if (e.toxicNote.isNotEmpty()) append("\n\n").append(e.toxicNote)
        }
        PlentyDialogs.show(this, e.name, msg, getString(R.string.pl_add_to_plants), {
            AddPlantActivity.create(this, e.name, e.sci, "", e, null, false)
        }, getString(R.string.pl_close))
    }

    companion object {
        const val EXTRA_KIND = "kind"
        const val WATER = "water"
        const val REPOT = "repot"
        const val SAFETY = "safety"
        const val WEEDS = "weeds"
        const val PESTS = "pests"
        const val SENSORS = "sensors"
        const val AWAY = "away"
        const val LABELS = "labels"
        const val PROPAGATION = "propagation"
        const val VEGGIE = "veggie"
        const val SUPPLIES = "supplies"
        const val GUIDES = "guides"
        /** Tools that show the plants as they are, redrawn when they change. */
        private val LIVE = setOf(SAFETY, WEEDS, SENSORS, LABELS, PROPAGATION, SUPPLIES, REPOT)

        fun titleOf(kind: String) = when (kind) {
            WATER -> R.string.pl_tool_water
            REPOT -> R.string.pl_tool_repot
            SAFETY -> R.string.pl_tool_safety
            WEEDS -> R.string.pl_tool_weeds
            PESTS -> R.string.pl_tool_pests
            SENSORS -> R.string.pl_tool_sensors
            AWAY -> R.string.pl_tool_away
            LABELS -> R.string.pl_tool_labels
            PROPAGATION -> R.string.pl_tool_propagation
            VEGGIE -> R.string.pl_tool_veggie
            SUPPLIES -> R.string.pl_tool_supplies
            else -> R.string.pl_tool_guides
        }

        fun open(a: Activity, kind: String) = a.startActivity(Intent(a, ToolActivity::class.java).putExtra(EXTRA_KIND, kind))
    }
}
