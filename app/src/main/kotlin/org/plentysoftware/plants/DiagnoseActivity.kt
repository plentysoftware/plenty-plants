package org.plentysoftware.plants

import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask

/**
 * Diagnose: a photo of the whole plant and up to three close-ups, a few answers (most filled in from the plant's
 * history, spot and the home's weather), what you've noticed, then the likely causes and natural fixes first.
 */
class DiagnoseActivity : PlantsBaseActivity() {
    private val store by lazy { PlantStore.get(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private var plant: Plant? = null
    private val shots = ArrayList<java.io.File>()
    private val symptoms = LinkedHashSet<String>()
    private val changes = LinkedHashSet<String>()
    private var light = ""
    private var lightFrom = ""
    private var waterDays = 0
    private var waterFrom = ""
    private var outdoors = false
    private var drains = ""
    private var note = ""
    private var weather: Weather.Report? = null
    private var running = false
    private var report: Diagnose.Report? = null
    private var writeUp: String? = null
    private var writing = false
    private var scanId = ""
    private var noteField: EditText? = null

    private val photos = Photos(this) { files ->
        val room = 4 - shots.size
        shots.addAll(files.take(room))
        if (files.size > room) toast(R.string.pl_four_photos)
        draw()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.pl_diagnose))
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        intent.getStringExtra(EXTRA_SCAN)?.let { reopen(it) }
        if (report == null) usePlant(store.get(intent.getStringExtra(EXTRA_PLANT)))
        draw()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
    }

    private fun reopen(id: String) {
        val s = store.scans().firstOrNull { it.id == id } ?: return
        try {
            val o = JSONObject(s.data)
            report = Diagnose.Report.fromJson(o.getJSONObject("report"))
            writeUp = o.optString("writeUp").ifEmpty { null }
            plant = store.get(s.plantId)
            scanId = s.id
            store.photoFile(s.photo)?.let { shots.add(it) }
        } catch (_: Exception) {
        }
    }

    /** Fills in what the app already knows about the plant: where it lives, its light, how often it's watered. */
    private fun usePlant(p: Plant?) {
        plant = p
        light = ""; lightFrom = ""; waterDays = 0; waterFrom = ""; outdoors = false
        val home = store.home(p?.homeId) ?: store.home(PlantsPrefs(this).home) ?: store.homes().firstOrNull()
        if (p != null) {
            val spot = home?.spot(p.spotId)
            if (spot != null) {
                outdoors = spot.outdoors
                light = if (spot.lux > 0) Light.ofLux(spot.lux).key else spot.light
                lightFrom = getString(if (spot.lux > 0) R.string.pl_from_light_meter else R.string.pl_from_plants)
            }
            // how often it's really been watered lately, from the log
            val waters = p.log.filter { it.kind == LogEntry.WATER }.map { it.at }.sorted().takeLast(6)
            if (waters.size >= 3) {
                waterDays = ((waters.last() - waters.first()) / (waters.size - 1) / 86_400_000L).toInt().coerceAtLeast(1)
                waterFrom = getString(R.string.pl_from_log)
            } else if (p.every(Task.WATER) > 0) {
                waterDays = Care.interval(this, p, Task.WATER, home)
                waterFrom = getString(R.string.pl_from_schedule)
            }
        }
        weather = null
        if (home != null) ensureBackgroundThread {
            val wx = Weather.report(this, home)
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                weather = wx
                if (report == null && !running) draw()
            }
        }
    }

    private fun draw() {
        noteField?.let { note = it.text.toString() }
        col.removeAllViews()
        val r = report
        if (r != null) {
            result(r)
            return
        }
        // 1: which plant
        col.addView(Bits.label(this, getString(R.string.pl_dx_which_plant)))
        val p = plant
        col.addView(Bits.card(this) {
            addView(Bits.photo(context, p, 48))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, p?.name ?: getString(R.string.pl_dx_any_plant), 1f, bold = true))
                addView(PlentyUi.text(context, if (p != null) Bits.where(context, p, store.homes()) else getString(R.string.pl_dx_any_plant_info), 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, getString(R.string.pl_change), 0.9f, color = Bits.accentText(context), bold = true))
            Bits.clickable(this) { pickPlant() }
        })
        // 2: photos
        col.addView(Bits.label(this, getString(R.string.pl_dx_photos)))
        col.addView(Bits.note(this, getString(R.string.pl_dx_photos_info)))
        val grid = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        for (i in 0 until 4) {
            val f = shots.getOrNull(i)
            val label = getString(if (i == 0) R.string.pl_dx_whole else R.string.pl_dx_closeup)
            grid.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                background = if (f != null) PlentyUi.rounded(context, PlentyUi.cardColor(context), 14)
                else PlentyUi.rounded(context, PlentyUi.cardColor(context), 14, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.6f))
                minimumHeight = Bits.dp(context, 96)
                if (f != null) {
                    val img = ImageView(context).apply {
                        scaleType = ImageView.ScaleType.CENTER_CROP
                        clipToOutline = true
                        background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14)
                        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                    }
                    addView(img, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 72)))
                    ensureBackgroundThread { PlantStore.loadUpright(f, 220)?.let { b -> runOnUiThread { img.setImageBitmap(b) } } }
                } else addView(ImageView(context).apply {
                    setImageResource(org.fossify.commons.R.drawable.ic_camera_vector)
                    imageTintList = android.content.res.ColorStateList.valueOf(Bits.accentText(context))
                    importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                }, LinearLayout.LayoutParams(Bits.dp(context, 28), Bits.dp(context, 28)))
                addView(PlentyUi.text(context, label, 0.72f, bold = true).apply { gravity = Gravity.CENTER; setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4)) })
                contentDescription = label + if (f != null) ", " + getString(R.string.pl_done_word) else ""
                Bits.clickable(this) { if (f != null) { shots.remove(f); draw() } else addPhoto() }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { if (i > 0) marginStart = Bits.dp(this@DiagnoseActivity, 6) })
        }
        col.addView(grid)
        // 3: about it
        col.addView(Bits.label(this, getString(R.string.pl_dx_about)))
        col.addView(Bits.card(this, vertical = true) {
            setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
            addView(answer(getString(R.string.pl_dx_where), getString(if (outdoors) R.string.pl_outdoors else R.string.pl_indoors), if (plant != null && lightFrom.isNotEmpty()) getString(R.string.pl_from_plants) else "") {
                outdoors = !outdoors; draw()
            })
            addView(answer(getString(R.string.pl_dx_light), if (light.isEmpty()) getString(R.string.pl_dont_know) else Bits.lightName(context, light), lightFrom) {
                PlentyDialogs.choose(this@DiagnoseActivity, getString(R.string.pl_dx_light), null, Light.entries.map { l ->
                    PlentyChoice(Bits.lightName(this@DiagnoseActivity, l.key)) { light = l.key; lightFrom = ""; draw() }
                } + PlentyChoice(getString(R.string.pl_dont_know)) { light = ""; lightFrom = ""; draw() }, picked = if (light.isEmpty()) Light.entries.size else Light.entries.indexOf(Light.of(light)))
            })
            addView(answer(getString(R.string.pl_dx_water), if (waterDays > 0) Bits.everyWords(context, waterDays) else getString(R.string.pl_dont_know), waterFrom) {
                PlentyDialogs.choose(this@DiagnoseActivity, getString(R.string.pl_dx_water), null, listOf(1, 2, 3, 4, 5, 7, 10, 14, 21, 30).map { n ->
                    PlentyChoice(Bits.everyWords(this@DiagnoseActivity, n)) { waterDays = n; waterFrom = ""; draw() }
                } + PlentyChoice(getString(R.string.pl_dont_know)) { waterDays = 0; waterFrom = ""; draw() }, picked = if (waterDays > 0) listOf(1, 2, 3, 4, 5, 7, 10, 14, 21, 30).indexOf(waterDays) else 10)
            })
            addView(answer(getString(R.string.pl_dx_drains), when (drains) { "yes" -> getString(R.string.pl_yes); "no" -> getString(R.string.pl_no); else -> getString(R.string.pl_dont_know) }, "") {
                PlentyDialogs.choose(this@DiagnoseActivity, getString(R.string.pl_dx_drains), getString(R.string.pl_dx_drains_info), listOf(
                    PlentyChoice(getString(R.string.pl_yes)) { drains = "yes"; draw() },
                    PlentyChoice(getString(R.string.pl_no)) { drains = "no"; draw() },
                    PlentyChoice(getString(R.string.pl_dont_know)) { drains = ""; draw() },
                ), picked = when (drains) { "yes" -> 0; "no" -> 1; else -> 2 })
            })
            weather?.let { wx ->
                addView(answer(getString(R.string.pl_dx_weather), getString(R.string.pl_dx_weather_value, Units.deg(this@DiagnoseActivity, wx.recentMax), Units.rain(this@DiagnoseActivity, wx.days.sumOf { it.rain })), getString(R.string.pl_from_weather)) {})
            }
        })
        // 4: what you've noticed
        col.addView(Bits.label(this, getString(R.string.pl_dx_noticed)))
        col.addView(Bits.flow(this, Diagnose.symptoms(this).map { (id, words) ->
            Bits.chip(this, words, id in symptoms) {
                if (id in symptoms) symptoms.remove(id) else symptoms.add(id)
                draw()
            }
        }))
        col.addView(Bits.label(this, getString(R.string.pl_dx_changes)))
        col.addView(Bits.flow(this, Diagnose.changes(this).map { (id, words) ->
            Bits.chip(this, words, id in changes) {
                if (id in changes) changes.remove(id) else changes.add(id)
                draw()
            }
        }))
        val field = EditText(this).apply {
            hint = getString(R.string.pl_dx_note_hint)
            contentDescription = hint
            setText(note)
            imeOptions = EditorInfo.IME_ACTION_DONE
            setTextColor(getProperTextColor())
            PlentyUi.readableHint(this)
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE
            minHeight = Bits.dp(context, 52)
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 16, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.8f))
            setPadding(Bits.dp(context, 16), Bits.dp(context, 8), Bits.dp(context, 16), Bits.dp(context, 8))
        }
        noteField = field
        col.addView(field, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@DiagnoseActivity, 10) })
        col.addView(View(this), LinearLayout.LayoutParams(1, Bits.dp(this, 12)))
        if (running) col.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(0, Bits.dp(context, 12), 0, Bits.dp(context, 12))
            addView(ProgressBar(context), LinearLayout.LayoutParams(Bits.dp(context, 36), Bits.dp(context, 36)))
            addView(PlentyUi.text(context, getString(R.string.pl_checking), 1f, bold = true).apply { setPadding(Bits.dp(context, 12), 0, 0, 0) })
        }) else col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_check_my_plant), true, R.drawable.pl_ic_diagnose) { run() }))
        val dx = Sources.active(this, Sources.DIAGNOSE).filter { !(it.id == Sources.DX_PLANTNET && Sources.plantNetKey(this).isEmpty()) }.map { it.name }
        col.addView(Bits.note(this, getString(R.string.pl_dx_uses, dx.joinToString(", ").ifEmpty { "-" }) + " " +
            getString(if (Sources.Ai.ready(this)) R.string.pl_dx_ai_on else R.string.pl_dx_ai_off)))
    }

    private fun answer(title: String, value: String, from: String, onClick: () -> Unit): View = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = Bits.dp(context, 60)
        setPadding(Bits.dp(context, 16), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 8))
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            addView(PlentyUi.text(context, title, 0.8f).apply { alpha = 0.8f })
            addView(PlentyUi.text(context, value, 1f, bold = true))
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (from.isNotEmpty()) addView(PlentyUi.text(context, from, 0.7f, color = Bits.green(context), bold = true).apply {
            background = PlentyUi.rounded(context, Bits.soft(context, 0xFF2D6A45.toInt()), 8)
            setPadding(Bits.dp(context, 8), Bits.dp(context, 3), Bits.dp(context, 8), Bits.dp(context, 3))
        })
        contentDescription = "$title: $value" + if (from.isNotEmpty()) ", $from" else ""
        Bits.clickable(this) { onClick() }
    }

    private fun pickPlant() {
        val list = store.all().filter { it.isGrowing }.sortedBy { it.name.lowercase() }
        PlentyDialogs.choose(this, getString(R.string.pl_dx_which_plant), null, list.map { x ->
            PlentyChoice(x.name, Bits.where(this, x, store.homes())) { usePlant(x); draw() }
        } + PlentyChoice(getString(R.string.pl_dx_any_plant), getString(R.string.pl_dx_any_plant_info)) { usePlant(null); draw() })
    }

    private fun addPhoto() {
        PlentyDialogs.choose(this, getString(R.string.pl_add_photo), getString(R.string.pl_dx_photos_info), listOf(
            PlentyChoice(getString(R.string.pl_take_photo)) { photos.take() },
            PlentyChoice(getString(R.string.pl_pick_photo)) { photos.pick() },
        ))
    }

    private fun run() {
        noteField?.let { note = it.text.toString() }
        if (symptoms.isEmpty() && shots.isEmpty()) {
            toast(R.string.pl_dx_need_something)
            return
        }
        running = true
        draw()
        val answers = Diagnose.Answers(symptoms.toSet(), changes.toSet(), light, waterDays, outdoors, drains, note)
        val closeUps = shots.drop(1).ifEmpty { shots }.map { ScanPhoto(it, "leaf") }
        val p = plant
        ensureBackgroundThread {
            val r = Diagnose.run(this, p, answers, closeUps, weather)
            val photo = shots.firstOrNull()?.let { store.savePhoto(it) }.orEmpty()
            val s = Scan(kind = Scan.DIAGNOSE, title = p?.name ?: getString(R.string.pl_dx_any_plant), detail = r.headline, plantId = p?.id.orEmpty(), photo = photo,
                data = JSONObject().put("report", r.toJson()).toString())
            store.addScan(s)
            scanId = s.id
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                running = false
                report = r
                draw()
                if (Sources.Ai.ready(this)) aiWriteUp(r, answers)
            }
        }
    }

    private fun aiWriteUp(r: Diagnose.Report, a: Diagnose.Answers) {
        writing = true
        val photo = shots.firstOrNull()
        ensureBackgroundThread {
            val text = Diagnose.writeUp(this, plant, r, a, photo)
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                writing = false
                writeUp = text ?: ""
                if (text != null) ensureBackgroundThread {
                    store.scans().firstOrNull { it.id == scanId }?.let { s ->
                        store.deleteScan(s.id)
                        store.addScan(s.copy(data = JSONObject(s.data).put("writeUp", text).toString()))
                    }
                }
                draw()
            }
        }
    }

    private fun result(r: Diagnose.Report) {
        val p = plant
        val colour = when (r.status) {
            Diagnose.Report.ATTENTION -> 0xFF9A3412.toInt()
            Diagnose.Report.STRESSED -> 0xFF8A4A00.toInt()
            Diagnose.Report.WATCH -> 0xFF3C4C63.toInt()
            else -> 0xFF2D6A45.toInt()
        }
        col.addView(Bits.card(this) {
            background = PlentyUi.rounded(context, Bits.soft(context, colour), 20)
            addView(Bits.tile(context, if (r.status == Diagnose.Report.HEALTHY) R.drawable.pl_ic_plants else R.drawable.pl_ic_diagnose, colour, 0xFFFFFFFF.toInt(), 52))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 14), 0, 0, 0)
                addView(PlentyUi.text(context, p?.name ?: getString(R.string.pl_dx_any_plant), 0.85f).apply { alpha = 0.85f })
                addView(PlentyUi.text(context, r.headline, 1.15f, color = PlentyTheme.readableAccent(colour, PlentyUi.cardColor(context), true), bold = true))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })
        // AI write-up (only when switched on)
        if (Sources.Ai.ready(this)) {
            val w = writeUp
            col.addView(Bits.card(this, vertical = true) {
                addView(Bits.iconLine(context, R.drawable.pl_ic_ai, getString(R.string.pl_ai_summary), Bits.accentText(context), bold = true))
                addView(PlentyUi.text(context, when {
                    writing || w == null -> getString(R.string.pl_ai_writing)
                    w.isEmpty() -> getString(R.string.pl_ai_failed)
                    else -> w
                }, 0.92f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
                addView(PlentyUi.text(context, getString(R.string.pl_ai_guess_note), 0.78f).apply { alpha = 0.75f; setPadding(0, Bits.dp(context, 6), 0, 0) })
            })
        }
        val groups = listOf(Diagnose.Verdict.LIKELY to R.string.pl_verdict_likely, Diagnose.Verdict.POSSIBLE to R.string.pl_verdict_possible,
            Diagnose.Verdict.NORMAL to R.string.pl_verdict_normal, Diagnose.Verdict.RULE_OUT to R.string.pl_verdict_rule_out)
        if (r.causes.isEmpty()) col.addView(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, getString(R.string.pl_dx_nothing_found), 0.95f))
        })
        col.addView(Bits.label(this, getString(R.string.pl_likely_causes)))
        for (cause in r.causes) {
            val (verdict, label) = groups.first { it.first == cause.verdict }
            val badge = when (verdict) {
                Diagnose.Verdict.LIKELY -> 0xFF8A4A00.toInt()
                Diagnose.Verdict.POSSIBLE -> 0xFF3C4C63.toInt()
                Diagnose.Verdict.NORMAL -> 0xFF2D6A45.toInt()
                Diagnose.Verdict.RULE_OUT -> 0xFF5B6470.toInt()
            }
            col.addView(Bits.card(this, vertical = true) {
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    gravity = Gravity.CENTER_VERTICAL
                    addView(PlentyUi.text(context, getString(label), 0.72f, color = 0xFFFFFFFF.toInt(), bold = true).apply {
                        background = PlentyUi.rounded(context, badge, 8)
                        setPadding(Bits.dp(context, 8), Bits.dp(context, 3), Bits.dp(context, 8), Bits.dp(context, 3))
                    })
                    addView(PlentyUi.text(context, cause.title, 1f, bold = true).apply { setPadding(Bits.dp(context, 10), 0, 0, 0) }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                })
                addView(PlentyUi.text(context, cause.why, 0.9f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
                if (cause.verdict != Diagnose.Verdict.RULE_OUT && cause.steps.isNotEmpty()) {
                    addView(PlentyUi.text(context, getString(R.string.pl_natural_first), 0.8f, color = Bits.green(context), bold = true).apply { setPadding(0, Bits.dp(context, 10), 0, Bits.dp(context, 2)) })
                    cause.steps.forEachIndexed { i, s -> addView(PlentyUi.text(context, "${i + 1}.  $s", 0.9f).apply { setPadding(0, Bits.dp(context, 3), 0, Bits.dp(context, 3)) }) }
                    if (cause.ifNeeded.isNotEmpty()) addView(PlentyUi.text(context, cause.ifNeeded, 0.85f).apply { alpha = 0.85f; setPadding(0, Bits.dp(context, 6), 0, 0) })
                }
                contentDescription = getString(label) + ": " + cause.title + ". " + cause.why
            })
        }
        col.addView(Bits.label(this, getString(R.string.pl_what_now)))
        if (p != null && !p.viewOnly) col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_check_again_week), true, R.drawable.pl_ic_calendar) {
                val why = r.causes.firstOrNull { it.verdict == Diagnose.Verdict.LIKELY }?.title ?: r.headline
                ensureBackgroundThread {
                    store.get(p.id)?.let { x -> store.save(x.copy(checkAt = Care.startOfDay() + 7 * 86_400_000L + 9 * 3600_000L, checkWhy = getString(R.string.pl_check_why, why))) }
                    PlantsSync.soon(this)
                }
                toast(R.string.pl_check_set)
            },
            Bits.button(this, getString(R.string.pl_save_journal), false, R.drawable.pl_ic_note) {
                val text = r.headline + "\n" + r.causes.filter { it.verdict == Diagnose.Verdict.LIKELY || it.verdict == Diagnose.Verdict.POSSIBLE }.joinToString("\n") { "• " + it.title }
                ensureBackgroundThread {
                    val photo = shots.firstOrNull()?.let { store.savePhoto(it) }.orEmpty()
                    store.logCare(p.id, null, LogEntry(kind = LogEntry.DIAGNOSE, by = PlantsSync.myName(this), text = text, photo = photo))
                    if (photo.isNotEmpty()) store.get(p.id)?.let { x -> store.save(x.copy(photos = x.photos + photo)) }
                    PlantsSync.soon(this)
                }
                toast(R.string.pl_saved_journal)
            },
        ))
        // open the plant and start again side by side, the same as the buttons above
        val again = Bits.button(this, getString(R.string.pl_diagnose_again), false) { report = null; writeUp = null; draw() }
        col.addView(if (p != null) Bits.row(this, Bits.button(this, getString(R.string.pl_open_plant_short), false, R.drawable.pl_ic_plants) {
            startActivity(Intent(this, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id))
        }.apply { contentDescription = getString(R.string.pl_open_plant, p.name) }, again) else Bits.row(this, again))
        if (r.problems.isNotEmpty()) col.addView(Bits.note(this, getString(R.string.pl_some_sources_failed) + "\n" + r.problems.joinToString("\n")))
        col.addView(Bits.note(this, getString(R.string.pl_dx_checked_with, r.sources.joinToString(", ").ifEmpty { "-" })))
    }

    companion object {
        const val EXTRA_PLANT = "plant"
        const val EXTRA_SCAN = "scan"
    }
}
