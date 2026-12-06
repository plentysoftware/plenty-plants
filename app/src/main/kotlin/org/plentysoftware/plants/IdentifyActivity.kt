package org.plentysoftware.plants

import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import java.io.File

/**
 * Identify: up to five photos of the same plant (leaf, flower, fruit, bark or the whole plant), then the best matches
 * from every source that's switched on, with what each one thought. Add it to your plants, your wishlist, or just look.
 */
class IdentifyActivity : PlantsBaseActivity() {
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private val shots = ArrayList<ScanPhoto>()
    private var running = false
    private var outcome: Identify.Outcome? = null
    private var picked = 0
    private var scanId = ""
    private var savedPhoto = ""

    private val photos = Photos(this) { files ->
        val room = 5 - shots.size
        files.take(room).forEach { shots.add(ScanPhoto(it, nextOrgan())) }
        if (files.size > room) toast(R.string.pl_five_photos)
        outcome = null
        draw()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.pl_identify_plant))
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        Photos.sweep(this)
        intent.getStringExtra(EXTRA_SCAN)?.let { reopen(it) }
        if (savedInstanceState == null && intent.getBooleanExtra(EXTRA_PICK, false)) photos.pick()
        draw()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
    }

    private fun nextOrgan() = if (shots.isEmpty()) "auto" else "auto"

    private fun reopen(id: String) {
        val s = PlantStore.get(this).scans().firstOrNull { it.id == id } ?: return
        try {
            val o = JSONObject(s.data)
            val a = o.optJSONArray("candidates") ?: JSONArray()
            outcome = Identify.Outcome((0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(Candidate::fromJson) },
                o.optJSONArray("used")?.let { u -> (0 until u.length()).map { u.optString(it) } } ?: emptyList(), emptyList())
            scanId = s.id
            savedPhoto = s.photo
            PlantStore.get(this).photoFile(s.photo)?.let { shots.add(ScanPhoto(it)) }
        } catch (_: Exception) {
        }
    }

    private fun draw() {
        col.removeAllViews()
        val o = outcome
        if (o != null) {
            results(o)
            return
        }
        col.addView(Bits.note(this, getString(R.string.pl_identify_intro)))
        // the photos so far
        if (shots.isNotEmpty()) {
            col.addView(Bits.label(this, resources.getQuantityString(R.plurals.pl_photos_n, shots.size, shots.size)))
            val grid = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            shots.forEachIndexed { i, s -> grid.addView(thumb(i, s), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(this@IdentifyActivity, 6) }) }
            repeat(5 - shots.size) { grid.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f)) }
            col.addView(grid)
        }
        if (shots.size < 5) col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_take_photo), shots.isEmpty(), org.fossify.commons.R.drawable.ic_camera_vector) { photos.take() },
            Bits.button(this, getString(R.string.pl_pick_photo), false, R.drawable.pl_ic_photo) { photos.pick() },
        ))
        if (shots.isNotEmpty()) {
            col.addView(View(this), LinearLayout.LayoutParams(1, Bits.dp(this, 8)))
            if (running) col.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER
                setPadding(0, Bits.dp(context, 16), 0, Bits.dp(context, 16))
                addView(ProgressBar(context), LinearLayout.LayoutParams(Bits.dp(context, 36), Bits.dp(context, 36)))
                addView(PlentyUi.text(context, getString(R.string.pl_identifying), 1f, bold = true).apply { setPadding(Bits.dp(context, 12), 0, 0, 0) })
            }) else col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_identify), true, R.drawable.pl_ic_identify) { run() }))
        }
        col.addView(Bits.label(this, getString(R.string.pl_tips_for_photos)))
        col.addView(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, getString(R.string.pl_photo_tips), 0.9f).apply { setLineSpacing(Bits.dp(context, 4).toFloat(), 1f) })
        })
        sourcesNote()
    }

    private fun thumb(i: Int, s: ScanPhoto): View = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL
        val img = ImageView(context).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 12)
            clipToOutline = true
            contentDescription = getString(R.string.pl_photo_n, i + 1)
        }
        addView(img, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 64)))
        ensureBackgroundThread {
            val b = PlantStore.loadUpright(s.file, 200)
            runOnUiThread { if (b != null) img.setImageBitmap(b) }
        }
        addView(PlentyUi.text(context, organName(s.organ), 0.75f, color = Bits.accentText(context), bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = Bits.dp(context, 40)
            contentDescription = getString(R.string.pl_organ_of_photo, organName(s.organ), i + 1)
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        Bits.clickable(this) { photoMenu(i) }
    }

    private fun photoMenu(i: Int) {
        PlentyDialogs.choose(this, getString(R.string.pl_photo_n, i + 1), getString(R.string.pl_organ_info), ORGANS.map { o ->
            PlentyChoice(organName(o)) {
                shots[i] = ScanPhoto(shots[i].file, o)
                draw()
            }
        } + PlentyChoice(getString(R.string.pl_remove_photo), danger = true) {
            shots.removeAt(i)
            draw()
        }, picked = ORGANS.indexOf(shots[i].organ))
    }

    private fun organName(o: String) = getString(when (o) {
        "leaf" -> R.string.pl_organ_leaf
        "flower" -> R.string.pl_organ_flower
        "fruit" -> R.string.pl_organ_fruit
        "bark" -> R.string.pl_organ_bark
        "habit" -> R.string.pl_organ_habit
        else -> R.string.pl_organ_auto
    })

    private fun sourcesNote() {
        val on = Sources.active(this, Sources.IDENTIFY)
        val joined = org.plentysoftware.connect.Connect.client(this).isJoined
        val names = on.filter {
            it.id != Sources.ID_INAT && it.kind != Sources.KIND_LINK && !(it.id == Sources.ID_PLANTNET && Sources.plantNetKey(this).isEmpty()) &&
                !(it.id == Sources.ID_SERVER && !joined) && !(it.id == Sources.ID_PHONE && !OnPhone.available(this))
        }.map { it.name }
        col.addView(Bits.note(this, if (names.isEmpty()) getString(R.string.pl_no_id_sources) else getString(R.string.pl_id_uses, names.joinToString(", "))))
        // online sources start off: say where to turn one on, once there's nothing but this phone's identifier
        if (on.none { it.id != Sources.ID_PHONE }) col.addView(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_sources, Bits.soft(context, PlentyTheme.buttonColor(context)), Bits.accentText(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_more_sources_title), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_more_sources_body), 0.85f).apply { alpha = 0.85f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = getString(R.string.pl_more_sources_title)
            Bits.clickable(this) {
                org.plentysoftware.settings.PlentySettingsScreen.open(this@IdentifyActivity, PlantsSettingsActivity::class.java, PlantsSettingsActivity.AREA + Sources.IDENTIFY)
            }
        })
        if (Sources.isOn(this, Sources.ID_PLANTNET) && Sources.plantNetKey(this).isEmpty()) col.addView(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_sources, Bits.soft(context, PlentyTheme.buttonColor(context)), Bits.accentText(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_plantnet_key_title), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_plantnet_key_body), 0.85f).apply { alpha = 0.85f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            Bits.clickable(this) { SourcesUi.plantNetKey(this@IdentifyActivity) { draw() } }
        })
    }

    private fun run() {
        if (running || shots.isEmpty()) return
        running = true
        draw()
        val list = shots.toList()
        ensureBackgroundThread {
            val o = try {
                Identify.run(this, list)
            } catch (e: Exception) {
                Identify.Outcome(emptyList(), emptyList(), listOf(e.message ?: e.javaClass.simpleName))
            }
            // kept for Recent scans (the first photo goes with it)
            val store = PlantStore.get(this)
            val best = o.candidates.firstOrNull()
            if (best != null) {
                savedPhoto = store.savePhoto(list.first().file).orEmpty()
                val s = Scan(kind = Scan.IDENTIFY, title = best.common.ifEmpty { best.scientific },
                    detail = getString(R.string.pl_scan_detail, (best.best * 100).toInt(), best.scientific), photo = savedPhoto,
                    data = JSONObject().put("candidates", JSONArray(o.candidates.map { it.toJson() })).put("used", JSONArray(o.used)).toString())
                store.addScan(s)
                scanId = s.id
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                running = false
                outcome = o
                picked = 0
                draw()
            }
        }
    }

    private fun results(o: Identify.Outcome) {
        if (shots.isNotEmpty()) {
            val img = ImageView(this).apply {
                scaleType = ImageView.ScaleType.CENTER_CROP
                background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 20)
                clipToOutline = true
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }
            col.addView(img, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(this, if (PlentyUi.isShort(this)) 120 else 180)))
            ensureBackgroundThread {
                val b = PlantStore.loadUpright(shots.first().file, 900)
                runOnUiThread { if (b != null) img.setImageBitmap(b) }
            }
        }
        if (o.candidates.isEmpty()) {
            col.addView(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, getString(R.string.pl_no_match_title), 1.1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_no_match_body), 0.9f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
                o.problems.forEach { addView(PlentyUi.text(context, it, 0.8f).apply { alpha = 0.75f; setPadding(0, Bits.dp(context, 6), 0, 0) }) }
            })
            col.addView(Bits.button(this, getString(R.string.pl_try_again), true) { outcome = null; draw() })
            inatButton()
            return
        }
        col.addView(Bits.label(this, getString(R.string.pl_best_matches)))
        o.candidates.forEachIndexed { i, cand ->
            col.addView(Bits.card(this) {
                if (i == picked) background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 18).apply { setStroke(Bits.dp(context, 2), PlentyTheme.barColor(context)) }
                val e = Library.find(context, cand.scientific)
                addView(Bits.tile(context, R.drawable.pl_ic_plants, Bits.soft(context, 0xFF2D6A45.toInt()), Bits.green(context), 52))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(Bits.dp(context, 12), 0, Bits.dp(context, 8), 0)
                    addView(PlentyUi.text(context, cand.common.ifEmpty { cand.scientific }, 1f, bold = true))
                    if (cand.common.isNotEmpty()) addView(PlentyUi.text(context, cand.scientific, 0.85f).apply { setTypeface(typeface, android.graphics.Typeface.ITALIC); alpha = 0.85f })
                    addView(PlentyUi.text(context, cand.scores.entries.joinToString(" · ") { (k, v) -> k + " " + (v * 100).toInt() + "%" }, 0.78f).apply { alpha = 0.75f })
                    if (e?.isToxic == true) addView(PlentyUi.text(context, getString(R.string.pl_toxic_badge), 0.78f, color = Bits.danger(context), bold = true))
                    if (e?.isWeed == true || Weeds.find(context, cand.scientific) != null) addView(PlentyUi.text(context, getString(R.string.pl_weed_badge), 0.78f, color = Bits.danger(context), bold = true))
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                addView(PlentyUi.text(context, (cand.best * 100).toInt().toString() + "%", 1.05f, color = if (i == 0) Bits.green(context) else context.getColor(android.R.color.darker_gray), bold = true))
                contentDescription = (cand.common.ifEmpty { cand.scientific }) + ", " + (cand.best * 100).toInt() + "%"
                Bits.clickable(this) { picked = i; draw() }
            })
        }
        val cand = o.candidates.getOrNull(picked) ?: return
        val e = Library.find(this, cand.scientific)
        val weed = Weeds.find(this, cand.scientific)
        if (weed != null || e?.isWeed == true) col.addView(Bits.card(this, vertical = true) {
            background = PlentyUi.rounded(context, Bits.soft(context, 0xFF9A3412.toInt()), 18)
            addView(Bits.iconLine(context, R.drawable.pl_ic_weed, getString(if (weed?.restricted != false) R.string.pl_weed_restricted else R.string.pl_weed_other), Bits.danger(context), bold = true))
            addView(PlentyUi.text(context, weed?.let { it.why + " " + it.remove } ?: e?.about.orEmpty(), 0.9f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
            Bits.clickable(this) { ToolActivity.open(this@IdentifyActivity, ToolActivity.WEEDS) }
        })
        col.addView(Bits.label(this, getString(R.string.pl_what_now)))
        col.addView(Bits.button(this, getString(R.string.pl_add_to_plants), true, org.fossify.commons.R.drawable.ic_plus_vector) {
            AddPlantActivity.create(this, cand.common.ifEmpty { cand.scientific }, cand.scientific, cand.family, e, shots.firstOrNull()?.file, false, scanId) { finish() }
        })
        col.addView(View(this), LinearLayout.LayoutParams(1, Bits.dp(this, 8)))
        col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_add_to_wishlist), false, R.drawable.pl_ic_wishlist) {
                AddPlantActivity.create(this, cand.common.ifEmpty { cand.scientific }, cand.scientific, cand.family, e, shots.firstOrNull()?.file, true, scanId) { finish() }
            },
            Bits.button(this, getString(R.string.pl_just_looking), false) { finish() },
        ))
        if (e != null) col.addView(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, e.about, 0.92f))
            addView(PlentyUi.text(context, getString(R.string.pl_quick_care, Bits.everyWords(context, e.waterWarm).lowercase(), Bits.lightName(context, e.light).lowercase()), 0.88f, bold = true).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
        })
        inatButton()
        // web pages added as Identify sources: look the match up there
        for (src in Sources.active(this, Sources.IDENTIFY).filter { it.kind == Sources.KIND_LINK && it.url.isNotEmpty() }) {
            col.addView(PlentyUi.text(this, getString(R.string.pl_look_up_on, src.name), 0.95f, color = Bits.accentText(this), bold = true).apply {
                gravity = Gravity.CENTER
                minHeight = Bits.dp(context, 48)
                Bits.clickable(this) { Photos.openUrl(this@IdentifyActivity, SourcesUi.link(src.url, cand.common.ifEmpty { cand.scientific }, cand.scientific)) }
            })
        }
        if (o.problems.isNotEmpty()) col.addView(Bits.note(this, getString(R.string.pl_some_sources_failed) + "\n" + o.problems.joinToString("\n")))
        col.addView(Bits.note(this, getString(R.string.pl_id_used, o.used.joinToString(", "))))
    }

    private fun inatButton() {
        if (!Sources.isOn(this, Sources.ID_INAT)) return
        col.addView(PlentyUi.text(this, getString(R.string.pl_ask_inat), 0.95f, color = Bits.accentText(this), bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = Bits.dp(context, 48)
            Bits.clickable(this) { Photos.openUrl(this@IdentifyActivity, "https://www.inaturalist.org/observations/upload") }
        })
    }

    companion object {
        const val EXTRA_PICK = "pick"
        const val EXTRA_SCAN = "scan"
        val ORGANS = listOf("auto", "leaf", "flower", "fruit", "bark", "habit")
    }
}

/** Small pieces of the Sources settings that other screens use too. */
object SourcesUi {
    fun plantNetKey(a: android.app.Activity, then: () -> Unit) {
        PlentyDialogs.choose(a, "Pl@ntNet", a.getString(R.string.pl_plantnet_key_how), listOf(
            PlentyChoice(a.getString(R.string.pl_plantnet_get_key), "my.plantnet.org") { Photos.openUrl(a, "https://my.plantnet.org/") },
            PlentyChoice(a.getString(R.string.pl_plantnet_paste_key)) {
                PlentyDialogs.ask(a, a.getString(R.string.pl_plantnet_paste_key), a.getString(R.string.pl_api_key_hint), Sources.plantNetKey(a), password = true,
                    note = a.getString(R.string.pl_key_stays)) { k ->
                    Sources.setPlantNetKey(a, k)
                    then()
                }
            },
        ))
    }

    /** A web page source's address for a plant: {name} and {scientific} filled in (with neither, the name goes on the end). */
    fun link(template: String, name: String, scientific: String): String {
        val sci = scientific.ifEmpty { name }
        if (!template.contains("{name}") && !template.contains("{scientific}")) return template + Net.enc(sci)
        return template.replace("{name}", Net.enc(name)).replace("{scientific}", Net.enc(sci))
    }
}
