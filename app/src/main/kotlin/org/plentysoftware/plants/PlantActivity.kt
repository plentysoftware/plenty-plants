package org.plentysoftware.plants

import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import java.text.DateFormat
import java.util.Date

/** One plant: its photo, safety, care schedule, spot, journal and what the sources say about it. */
class PlantActivity : PlantsBaseActivity() {
    private val store by lazy { PlantStore.get(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private var id = ""
    private var plant: Plant? = null
    private var wiki: String? = null
    private var wikiTried = false
    private var family: String? = null
    private val changed = { runOnUiThread { if (!isDestroyed) draw() } }

    private val photos = Photos(this) got@{ files ->
        val p = plant ?: return@got
        ensureBackgroundThread {
            val names = files.mapNotNull { store.savePhoto(it) }
            if (names.isEmpty()) return@ensureBackgroundThread
            val fresh = store.get(p.id) ?: return@ensureBackgroundThread
            store.save(fresh.copy(photos = fresh.photos + names, log = (fresh.log + LogEntry(kind = LogEntry.PHOTO, by = PlantsSync.myName(this), photo = names.last())).takeLast(PlantStore.MAX_LOG)))
            PlantsSync.soon(this)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        id = intent.getStringExtra(EXTRA_ID).orEmpty()
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 760)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        PlantStore.onChange(changed)
    }

    override fun onDestroy() {
        PlantStore.removeListener(changed)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
        draw()
        store.get(intent.getStringExtra(EXTRA_ID))?.let { p -> if (p.isGrowing && !p.viewOnly && p.every.values.any { it > 0 }) Reminders.askOnce(this) }
    }

    private fun draw() {
        val p = store.get(id)
        if (p == null) {
            finish()
            return
        }
        plant = p
        val homes = store.homes()
        val home = homes.firstOrNull { it.id == p.homeId }
        top.clearActions()
        top.setTitle(p.name)
        if (!p.viewOnly) {
            top.addAction(org.fossify.commons.R.drawable.ic_edit_vector, getString(R.string.pl_edit)) { edit(p) }
            top.addAction(org.fossify.commons.R.drawable.ic_three_dots_vector, getString(R.string.pl_more)) { more(p, it) }
        }
        top.colour()
        col.removeAllViews()

        // the photo (tap to add another); no photo yet: a short tile to add one, not a big empty box
        if (p.photos.isEmpty()) {
            if (!p.viewOnly) col.addView(noPhotoTile())
        } else col.addView(photoHeader(p))
        nameBlock(p, homes)
        afterHeader(p, homes, home)
    }

    private fun noPhotoTile(): View = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER
        background = PlentyUi.rounded(context, Bits.soft(context, 0xFF2D6A45.toInt()), 20)
        minimumHeight = Bits.dp(context, 64)
        setPadding(Bits.dp(context, 16), Bits.dp(context, 12), Bits.dp(context, 16), Bits.dp(context, 12))
        addView(ImageView(context).apply {
            setImageResource(R.drawable.pl_ic_photo)
            imageTintList = ColorStateList.valueOf(Bits.green(context))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(Bits.dp(context, 24), Bits.dp(context, 24)).apply { marginEnd = Bits.dp(context, 10) })
        addView(PlentyUi.text(context, getString(R.string.pl_add_photo), 1f, color = Bits.green(context), bold = true))
        contentDescription = getString(R.string.pl_add_photo)
        Bits.clickable(this) { addPhoto() }
    }

    private fun photoHeader(p: Plant): View {
        val header = FrameLayout(this)
        val pic = Bits.photo(this, p, 220, radiusDp = 24, widthMatch = true)
        header.addView(pic, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(this, if (PlentyUi.isShort(this)) 150 else 220)))
        if (!p.viewOnly) header.addView(PlentyUi.iconButton(this, R.drawable.pl_ic_photo, getString(R.string.pl_add_photo), 0xFFFFFFFF.toInt()) { addPhoto() }.apply {
            background = PlentyUi.rounded(context, 0x66000000, 24)
        }, FrameLayout.LayoutParams(Bits.dp(this, 48), Bits.dp(this, 48), Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, Bits.dp(this@PlantActivity, 10), Bits.dp(this@PlantActivity, 10)) })
        if (p.photos.size > 1) header.addView(PlentyUi.text(this, resources.getQuantityString(R.plurals.pl_photos_n, p.photos.size, p.photos.size), 0.8f, color = 0xFFFFFFFF.toInt(), bold = true).apply {
            background = PlentyUi.rounded(context, 0x66000000, 12)
            setPadding(Bits.dp(context, 10), Bits.dp(context, 6), Bits.dp(context, 10), Bits.dp(context, 6))
            Bits.clickable(this) { timeline(p) }
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.START).apply { setMargins(Bits.dp(this@PlantActivity, 10), 0, 0, Bits.dp(this@PlantActivity, 14)) })
        pic.contentDescription = getString(R.string.pl_photo_of, p.name)
        Bits.clickable(pic) { timeline(p) }
        return header
    }

    /** The name, scientific name and family, and chips for where it lives, its status and whose it is. */
    private fun nameBlock(p: Plant, homes: List<Home>) {
        col.addView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 6), Bits.dp(context, 14), Bits.dp(context, 6), Bits.dp(context, 4))
            addView(PlentyUi.text(context, p.name, 1.5f, bold = true).apply { androidx.core.view.ViewCompat.setAccessibilityHeading(this, true) })
            if (p.scientific.isNotEmpty()) addView(PlentyUi.text(context, p.scientific + (family?.let { " · $it" } ?: p.family.takeIf { it.isNotEmpty() }?.let { " · $it" } ?: ""), 0.95f).apply {
                setTypeface(typeface, android.graphics.Typeface.ITALIC)
                alpha = 0.85f
            })
            val chips = ArrayList<View>()
            chips.add(Bits.chip(context, Bits.where(context, p, homes), false, toggle = false) { if (!p.viewOnly) move(p) })
            when (p.status) {
                Plant.WISHLIST -> chips.add(Bits.chip(context, getString(R.string.pl_status_wishlist), true, toggle = false) { status(p) })
                Plant.PROPAGATING -> chips.add(Bits.chip(context, getString(R.string.pl_status_propagating), true, toggle = false) { status(p) })
                Plant.GONE -> chips.add(Bits.chip(context, getString(R.string.pl_status_gone), true, toggle = false) { status(p) })
            }
            Bits.whose(context, p.owner, p.share)?.let { w -> chips.add(Bits.chip(context, w + if (p.viewOnly) " · " + getString(R.string.pl_view_only) else "", false, toggle = false) {}) }
            addView(Bits.flow(context, chips).apply { setPadding(0, Bits.dp(context, 10), 0, 0) })
        })
    }

    private fun afterHeader(p: Plant, homes: List<Home>, home: Home?) {
        safetyCard(p)?.let { col.addView(it) }

        if (p.isGrowing && !p.viewOnly) col.addView(Bits.row(this,
            Bits.button(this, getString(R.string.pl_watered), true, R.drawable.pl_ic_water) {
                ensureBackgroundThread { store.logCare(p.id, Task.WATER, LogEntry(kind = LogEntry.WATER, by = PlantsSync.myName(this))) }
                PlantsSync.soon(this)
                toast(getString(R.string.pl_done_x, Care.doneName(this, LogEntry.WATER), p.name))
            },
            Bits.button(this, getString(R.string.pl_diagnose), false, R.drawable.pl_ic_diagnose) {
                startActivity(Intent(this, DiagnoseActivity::class.java).putExtra(DiagnoseActivity.EXTRA_PLANT, p.id))
            },
        ))
        if (p.status == Plant.WISHLIST && !p.viewOnly) col.addView(Bits.row(this, Bits.button(this, getString(R.string.pl_got_it_now), true, org.fossify.commons.R.drawable.ic_check_vector) {
            ensureBackgroundThread { store.save(p.copy(status = Plant.GROWING, created = System.currentTimeMillis(), last = Task.entries.associate { it.key to System.currentTimeMillis() })) }
        }))

        if (p.checkAt > 0) col.addView(Bits.card(this) {
            background = PlentyUi.rounded(context, Bits.soft(context, 0xFF8A4A00.toInt()), 18)
            addView(Bits.tile(context, R.drawable.pl_ic_diagnose, PlentyUi.cardColor(context), Bits.warm(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_check_on, DateFormat.getDateInstance(DateFormat.MEDIUM).format(Date(p.checkAt))), 1f, bold = true))
                if (p.checkWhy.isNotEmpty()) addView(PlentyUi.text(context, p.checkWhy, 0.85f).apply { alpha = 0.85f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            Bits.clickable(this) { startActivity(Intent(this@PlantActivity, DiagnoseActivity::class.java).putExtra(DiagnoseActivity.EXTRA_PLANT, p.id)) }
        })

        // care schedule
        if (p.isGrowing) {
            col.addView(Bits.label(this, getString(R.string.pl_care_schedule)))
            col.addView(Bits.card(this, vertical = true) {
                setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
                val rows = Task.entries.filter { it != Task.CHECK && it != Task.REPOT }
                rows.forEachIndexed { i, t ->
                    if (i > 0) addView(divider())
                    addView(careRow(p, t, home))
                }
                if (Weather.isWarmSeason(home).not() && PlantsPrefs(context).seasons) {
                    addView(divider())
                    addView(PlentyUi.text(context, getString(R.string.pl_cool_season_note), 0.82f).apply { alpha = 0.8f; setPadding(Bits.dp(context, 16), Bits.dp(context, 10), Bits.dp(context, 16), Bits.dp(context, 10)) })
                }
            })
        }

        // its spot
        val spot = home?.spot(p.spotId)
        col.addView(Bits.label(this, getString(R.string.pl_its_spot)))
        col.addView(Bits.card(this, vertical = true) {
            val need = Light.of(p.lightNeed)
            fun line(k: String, v: String) = LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
                addView(PlentyUi.text(context, k, 0.92f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                addView(PlentyUi.text(context, v, 0.92f, bold = true).apply { gravity = Gravity.END })
            }
            if (need != null) addView(line(getString(R.string.pl_needs), Bits.lightName(context, need.key)))
            if (spot != null) {
                addView(line(spot.name, if (spot.lux > 0) getString(R.string.pl_lux_average, spot.lux) else Bits.lightName(context, spot.light)))
                val here = if (spot.lux > 0) Light.ofLux(spot.lux) else Light.of(spot.light)
                if (need != null && here != null) {
                    val verdict = when {
                        here == need -> getString(R.string.pl_spot_good)
                        here.ordinal < need.ordinal -> getString(R.string.pl_spot_dark)
                        else -> getString(R.string.pl_spot_bright)
                    }
                    addView(PlentyUi.text(context, verdict, 0.88f, color = if (here == need) Bits.green(context) else Bits.warm(context), bold = true).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
                }
            } else addView(PlentyUi.text(context, getString(R.string.pl_no_spot), 0.9f).apply { alpha = 0.8f })
            if (!p.viewOnly) addView(Bits.row(context,
                Bits.button(context, getString(R.string.pl_measure_light), false, R.drawable.pl_ic_sun) {
                    startActivity(Intent(this@PlantActivity, LightMeterActivity::class.java).putExtra(LightMeterActivity.EXTRA_HOME, p.homeId).putExtra(LightMeterActivity.EXTRA_SPOT, p.spotId))
                },
                Bits.button(context, getString(R.string.pl_move), false, org.fossify.commons.R.drawable.ic_move_vector) { move(p) },
            ))
            if (p.sensor.isNotEmpty()) {
                val reading = Sensors.cached(context).firstOrNull { it.entity == p.sensor }
                addView(PlentyUi.text(context, getString(R.string.pl_sensor_line, reading?.name ?: p.sensor, reading?.value?.toString() ?: "?", p.dryBelow), 0.88f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            }
        })

        // journal
        col.addView(Bits.label(this, getString(R.string.pl_journal)))
        col.addView(Bits.card(this, vertical = true) {
            val entries = p.log.sortedByDescending { it.at }
            if (entries.isEmpty()) addView(PlentyUi.text(context, getString(R.string.pl_journal_empty), 0.9f).apply { alpha = 0.8f })
            entries.take(8).forEachIndexed { i, e ->
                if (i > 0) addView(divider(0))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    setPadding(0, Bits.dp(context, 8), 0, Bits.dp(context, 8))
                    addView(PlentyUi.text(context, PlentyUi.ago(context, e.at), 0.8f).apply { alpha = 0.75f }, LinearLayout.LayoutParams(Bits.dp(context, 86), ViewGroup.LayoutParams.WRAP_CONTENT))
                    val who = if (e.by.isNotEmpty()) " · " + e.by else ""
                    val text = Care.doneName(context, e.kind) + who + if (e.text.isNotEmpty() && e.kind != e.text) "\n" + e.text else ""
                    addView(PlentyUi.text(context, text, 0.9f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                })
            }
            if (!p.viewOnly) addView(Bits.row(context,
                Bits.button(context, getString(R.string.pl_add_note), false, R.drawable.pl_ic_note) { addNote(p) },
                Bits.button(context, getString(R.string.pl_add_photo), false, R.drawable.pl_ic_photo) { addPhoto() },
            ))
        })

        // about it
        aboutCard(p)
        // family: parent and cuttings
        val kids = store.all().filter { it.parentId == p.id }
        val parent = store.get(p.parentId)
        if (parent != null || kids.isNotEmpty()) {
            col.addView(Bits.label(this, getString(R.string.pl_family_tree)))
            parent?.let { x -> col.addView(miniCard(x, getString(R.string.pl_grown_from))) }
            kids.forEach { x -> col.addView(miniCard(x, getString(R.string.pl_cutting_of_this))) }
        }
    }

    private fun divider(inset: Int = 16) = View(this).apply {
        setBackgroundColor(PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.88f))
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 1)).apply { marginStart = Bits.dp(context, inset); marginEnd = Bits.dp(context, inset) }
    }

    private fun careRow(p: Plant, t: Task, home: Home?): View = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = Bits.dp(context, 64)
        setPadding(Bits.dp(context, 14), Bits.dp(context, 8), Bits.dp(context, 14), Bits.dp(context, 8))
        val every = p.every(t)
        val on = every > 0
        addView(Bits.tile(context, Care.taskIcon(t), if (on) PlentyTheme.barColor(context) else Bits.soft(context, PlentyTheme.barColor(context)),
            if (on) PlentyTheme.onColor(PlentyTheme.barColor(context)) else Bits.barText(context), 40))
        val title = if (on) Care.taskName(context, t) + " · " + Bits.everyWords(context, every).lowercase() else Care.taskName(context, t)
        val next = if (on) Care.nextIn(context, p, t, home) else null
        val last = p.last(t)
        val sub = when {
            !on -> getString(R.string.pl_task_off)
            next == null -> getString(R.string.pl_resting_now)
            else -> Bits.dueWords(context, next) + if (last > 0) " · " + getString(R.string.pl_last_x, PlentyUi.ago(context, last)) else ""
        }
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 14), 0, 0, 0)
            addView(PlentyUi.text(context, title, 1f, bold = true))
            addView(PlentyUi.text(context, sub, 0.85f, color = if (next != null && next <= 0) Bits.warm(context) else context.getProperTextColor()).apply { if (next == null || next > 0) alpha = 0.8f })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        contentDescription = "$title. $sub"
        if (!p.viewOnly) Bits.clickable(this) { taskMenu(p, t) }
    }

    private fun taskMenu(p: Plant, t: Task) {
        val choices = ArrayList<PlentyChoice>()
        if (p.every(t) > 0) choices.add(PlentyChoice(getString(R.string.pl_done_now, Care.taskName(this, t)), getString(R.string.pl_done_now_info)) {
            ensureBackgroundThread { store.logCare(p.id, t, LogEntry(kind = t.key, by = PlantsSync.myName(this))) }
            PlantsSync.soon(this)
        })
        choices.add(PlentyChoice(getString(R.string.pl_how_often), Bits.everyWords(this, p.every(t))) { howOften(p, t) })
        if (p.every(t) > 0) choices.add(PlentyChoice(getString(R.string.pl_turn_off_task), getString(R.string.pl_turn_off_task_info)) {
            ensureBackgroundThread { store.save(p.copy(every = p.every - t.key)) }
        })
        Sheet.choose(this, Care.taskName(this, t), null, choices)
    }

    private fun howOften(p: Plant, t: Task) {
        val options = when (t) {
            Task.WATER -> listOf(1, 2, 3, 4, 5, 7, 10, 14, 21, 28)
            Task.FERTILISE -> listOf(7, 14, 21, 30, 60)
            Task.MIST -> listOf(1, 2, 3, 5, 7)
            else -> listOf(7, 14, 30, 60)
        }
        Sheet.choose(this, getString(R.string.pl_how_often), getString(R.string.pl_how_often_info), options.map { n ->
            PlentyChoice(Bits.everyWords(this, n)) {
                ensureBackgroundThread { store.save(p.copy(every = p.every + (t.key to n), last = if (p.last(t) == 0L) p.last + (t.key to System.currentTimeMillis()) else p.last)) }
            }
        }, picked = options.indexOf(p.every(t)))
    }

    private fun safetyCard(p: Plant): View? {
        val prefs = PlantsPrefs(this)
        val e = Library.get(this, p.careKey)
        return when {
            p.isToxic -> Bits.card(this, vertical = true) {
                background = PlentyUi.rounded(context, Bits.soft(context, 0xFF9A3412.toInt()), 18)
                val who = if (e?.toxic == "cats-severe") getString(R.string.pl_toxic_cats) else getString(R.string.pl_toxic_pets)
                addView(Bits.iconLine(context, R.drawable.pl_ic_shield, who, Bits.danger(context), bold = true))
                if (p.toxicNote.isNotEmpty()) addView(PlentyUi.text(context, p.toxicNote, 0.9f).apply { setPadding(Bits.dp(context, 32), Bits.dp(context, 4), 0, 0) })
                val keep = if (prefs.hasPets || prefs.household.contains("kids")) getString(R.string.pl_toxic_keep_away) + " " else ""
                addView(PlentyUi.text(context, keep + getString(R.string.pl_toxic_source), 0.85f).apply { alpha = 0.85f; setPadding(Bits.dp(context, 32), Bits.dp(context, 4), 0, 0) })
            }
            p.toxicity == Plant.SAFE -> Bits.card(this) {
                addView(Bits.iconLine(context, R.drawable.pl_ic_shield, getString(R.string.pl_safe_pets), Bits.green(context)), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            }
            else -> Bits.card(this, vertical = true) {
                addView(Bits.iconLine(context, R.drawable.pl_ic_shield, getString(R.string.pl_toxic_unknown), Bits.warm(context), bold = true))
                if (p.toxicNote.isNotEmpty()) addView(PlentyUi.text(context, p.toxicNote, 0.88f).apply { setPadding(Bits.dp(context, 32), Bits.dp(context, 4), 0, 0) })
                if (Sources.isOn(context, Sources.SAFETY_ASPCA)) addView(PlentyUi.text(context, getString(R.string.pl_check_aspca), 0.88f, color = Bits.accentText(context), bold = true).apply {
                    setPadding(Bits.dp(context, 32), Bits.dp(context, 8), 0, Bits.dp(context, 4))
                    minHeight = Bits.dp(context, 44)
                    gravity = Gravity.CENTER_VERTICAL
                    Bits.clickable(this) { Photos.openUrl(this@PlantActivity, aspcaUrl(p)) }
                })
            }
        }
    }

    private fun aspcaUrl(p: Plant) = "https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants?search_api_views_fulltext=" + Net.enc(p.scientific.ifEmpty { p.name })

    private fun aboutCard(p: Plant) {
        val e = Library.get(this, p.careKey)
        val sources = Sources.active(this, Sources.INFO) + Sources.active(this, Sources.SAFETY)
        val links = sources.filter { it.kind == Sources.KIND_LINK && it.url.isNotEmpty() }
        val wikiOn = Sources.isOn(this, Sources.INFO_WIKIPEDIA)
        val libOn = Sources.isOn(this, Sources.INFO_LIBRARY)
        if ((e == null || !libOn) && !wikiOn && links.isEmpty()) return
        col.addView(Bits.label(this, getString(R.string.pl_about_plant)))
        col.addView(Bits.card(this, vertical = true) {
            if (e != null && libOn) {
                addView(PlentyUi.text(context, e.about, 0.95f))
                if (e.tips.isNotEmpty()) addView(PlentyUi.text(context, e.tips.joinToString("\n") { "•  $it" }, 0.9f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
                addView(PlentyUi.text(context, getString(R.string.pl_from_library, levelName(e.level)), 0.78f).apply { alpha = 0.75f; setPadding(0, Bits.dp(context, 8), 0, 0) })
            }
            if (wikiOn) {
                val w = wiki
                if (w != null && w.isNotEmpty()) {
                    addView(PlentyUi.text(context, w, 0.9f).apply {
                        setPadding(0, Bits.dp(context, if (e != null) 12 else 0), 0, 0)
                        maxLines = 4
                        ellipsize = android.text.TextUtils.TruncateAt.END
                        contentDescription = w
                        Bits.clickable(this) { maxLines = if (maxLines == 4) Int.MAX_VALUE else 4 }
                    })
                    addView(PlentyUi.text(context, getString(R.string.pl_from_wikipedia), 0.78f, color = Bits.accentText(context), bold = true).apply {
                        setPadding(0, Bits.dp(context, 6), 0, 0)
                        minHeight = Bits.dp(context, 40)
                        gravity = Gravity.CENTER_VERTICAL
                        Bits.clickable(this) { Photos.openUrl(this@PlantActivity, "https://en.wikipedia.org/wiki/" + Net.enc(title(p)).replace("+", "_")) }
                    })
                } else if (!wikiTried && (p.scientific.isNotEmpty() || p.name.isNotEmpty())) {
                    wikiTried = true
                    fetchWiki(p)
                }
            }
            if (links.isNotEmpty()) addView(Bits.flow(context, links.map { s ->
                Bits.chip(context, getString(R.string.pl_read_on, s.name), false, toggle = false) {
                    Photos.openUrl(this@PlantActivity, SourcesUi.link(s.url, p.name, p.scientific))
                }
            }).apply { setPadding(0, Bits.dp(context, 10), 0, 0) })
        })
    }

    private fun title(p: Plant) = p.scientific.substringBefore(" '").ifEmpty { p.name }

    private fun fetchWiki(p: Plant) {
        ensureBackgroundThread {
            val text = try {
                val o = JSONObject(Net.get("https://en.wikipedia.org/api/rest_v1/page/summary/" + Net.enc(title(p)).replace("+", "_")))
                o.optString("extract").take(700)
            } catch (_: Exception) {
                ""
            }
            val fam = if (Sources.isOn(this, Sources.INFO_GBIF) && p.family.isEmpty() && p.scientific.isNotEmpty()) try {
                JSONObject(Net.get("https://api.gbif.org/v1/species/match?name=" + Net.enc(title(p)))).optString("family").ifEmpty { null }
            } catch (_: Exception) {
                null
            } else null
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                wiki = text
                if (fam != null) {
                    family = fam
                    store.get(p.id)?.takeIf { it.isMine && !it.viewOnly }?.let { x -> ensureBackgroundThread { store.save(x.copy(family = fam), touch = false) } }
                }
                draw()
            }
        }
    }

    private fun levelName(level: String) = getString(when (level) {
        "hard" -> R.string.pl_level_hard
        "medium" -> R.string.pl_level_medium
        else -> R.string.pl_level_easy
    })

    private fun miniCard(x: Plant, what: String): View = Bits.card(this) {
        addView(Bits.photo(context, x, 44))
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), 0, 0, 0)
            addView(PlentyUi.text(context, x.name, 1f, bold = true))
            addView(PlentyUi.text(context, what, 0.85f).apply { alpha = 0.8f })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        Bits.clickable(this) { startActivity(Intent(this@PlantActivity, PlantActivity::class.java).putExtra(EXTRA_ID, x.id)) }
    }

    // ------------------------------------------------------------------------------------------------ actions

    private fun addPhoto() {
        Sheet.choose(this, getString(R.string.pl_add_photo), getString(R.string.pl_add_photo_info), listOf(
            PlentyChoice(getString(R.string.pl_take_photo)) { photos.take() },
            PlentyChoice(getString(R.string.pl_pick_photo)) { photos.pick() },
        ))
    }

    private fun addNote(p: Plant) {
        PlentyDialogs.ask(this, getString(R.string.pl_add_note), getString(R.string.pl_note_hint)) { text ->
            ensureBackgroundThread { store.logCare(p.id, null, LogEntry(kind = LogEntry.NOTE, by = PlantsSync.myName(this), text = text)) }
            PlantsSync.soon(this)
        }
    }

    private fun edit(p: Plant) {
        Sheet.choose(this, getString(R.string.pl_edit), null, listOf(
            PlentyChoice(getString(R.string.pl_edit_name), p.name) {
                PlentyDialogs.ask(this, getString(R.string.pl_edit_name), getString(R.string.pl_name_hint), p.name) { n -> ensureBackgroundThread { store.save(p.copy(name = n)) } }
            },
            PlentyChoice(getString(R.string.pl_edit_scientific), p.scientific.ifEmpty { getString(R.string.pl_not_set) }) {
                PlentyDialogs.ask(this, getString(R.string.pl_edit_scientific), getString(R.string.pl_scientific_hint), p.scientific) { n ->
                    ensureBackgroundThread {
                        val e = Library.find(this, n)
                        store.save(if (e != null && e.key != p.careKey) Library.applyTo(p.copy(scientific = n), e).copy(last = p.last) else p.copy(scientific = n))
                    }
                }
            },
            PlentyChoice(getString(R.string.pl_edit_care_from), Library.get(this, p.careKey)?.name ?: getString(R.string.pl_not_set)) { pickLibrary(p) },
            PlentyChoice(getString(R.string.pl_edit_safety), when (p.toxicity) { Plant.TOXIC -> getString(R.string.pl_toxic_badge); Plant.SAFE -> getString(R.string.pl_safe_short); else -> getString(R.string.pl_not_known) }) {
                Sheet.choose(this, getString(R.string.pl_edit_safety), getString(R.string.pl_edit_safety_info), listOf(
                    PlentyChoice(getString(R.string.pl_toxic_badge)) { ensureBackgroundThread { store.save(p.copy(toxicity = Plant.TOXIC)) } },
                    PlentyChoice(getString(R.string.pl_safe_short)) { ensureBackgroundThread { store.save(p.copy(toxicity = Plant.SAFE)) } },
                    PlentyChoice(getString(R.string.pl_not_known)) { ensureBackgroundThread { store.save(p.copy(toxicity = "")) } },
                ), picked = when (p.toxicity) { Plant.TOXIC -> 0; Plant.SAFE -> 1; else -> 2 })
            },
            PlentyChoice(getString(R.string.pl_edit_light_need), Bits.lightName(this, p.lightNeed)) {
                Sheet.choose(this, getString(R.string.pl_edit_light_need), null, Light.entries.map { l ->
                    PlentyChoice(Bits.lightName(this, l.key)) { ensureBackgroundThread { store.save(p.copy(lightNeed = l.key)) } }
                }, picked = Light.entries.indexOf(Light.of(p.lightNeed)))
            },
            PlentyChoice(getString(R.string.pl_edit_pot), if (p.potCm > 0) getString(R.string.pl_cm, p.potCm) else getString(R.string.pl_not_set)) {
                PlentyDialogs.ask(this, getString(R.string.pl_edit_pot), getString(R.string.pl_pot_hint), if (p.potCm > 0) p.potCm.toString() else "") { v ->
                    v.filter { it.isDigit() }.toIntOrNull()?.let { n -> ensureBackgroundThread { store.save(p.copy(potCm = n.coerceIn(1, 300))) } }
                }
            },
            PlentyChoice(getString(R.string.pl_edit_sensor), p.sensor.ifEmpty { getString(R.string.pl_not_set) }) { pickSensor(p) },
            PlentyChoice(getString(R.string.pl_edit_notes), p.notes.ifEmpty { getString(R.string.pl_not_set) }) {
                PlentyDialogs.ask(this, getString(R.string.pl_edit_notes), getString(R.string.pl_notes_hint), p.notes) { n -> ensureBackgroundThread { store.save(p.copy(notes = n)) } }
            },
        ))
    }

    private fun pickLibrary(p: Plant) {
        val entries = Library.all(this).sortedBy { it.name }
        Sheet.choose(this, getString(R.string.pl_edit_care_from), getString(R.string.pl_edit_care_from_info), entries.map { e ->
            PlentyChoice(e.name, e.sci) {
                ensureBackgroundThread { store.save(Library.applyTo(p, e).copy(last = p.last, scientific = p.scientific.ifEmpty { e.sci })) }
            }
        })
    }

    private fun pickSensor(p: Plant) {
        ensureBackgroundThread {
            val list = Sensors.all(this, force = true)
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (list.isEmpty()) {
                    PlentyDialogs.show(this, getString(R.string.pl_edit_sensor), Sensors.problem ?: getString(R.string.pl_sensors_none), getString(org.fossify.commons.R.string.ok), {})
                    return@runOnUiThread
                }
                Sheet.choose(this, getString(R.string.pl_edit_sensor), getString(R.string.pl_sensor_pick_info), list.map { s ->
                    PlentyChoice(s.name, getString(R.string.pl_percent, s.value)) { ensureBackgroundThread { store.save(p.copy(sensor = s.entity)) } }
                } + PlentyChoice(getString(R.string.pl_no_sensor)) { ensureBackgroundThread { store.save(p.copy(sensor = "")) } })
            }
        }
    }

    @Suppress("UNUSED_PARAMETER")
    private fun more(p: Plant, anchor: View) {
        Sheet.list(this, p.name, null, listOf(
            Sheet.Item(getString(R.string.pl_move), Bits.where(this, p, store.homes()), icon = org.fossify.commons.R.drawable.ic_move_vector) { move(p) },
            Sheet.Item(getString(R.string.pl_change_status), statusName(p.status), icon = R.drawable.pl_ic_plants) { status(p) },
            Sheet.Item(getString(R.string.pl_add_cutting), icon = R.drawable.pl_ic_cutting) { addCutting(p) },
            Sheet.Item(getString(R.string.pl_share_plant), icon = org.fossify.commons.R.drawable.ic_share_vector) { share(p) },
            Sheet.Item(getString(R.string.pl_pot_label), icon = R.drawable.pl_ic_qr) { Labels.share(this, listOf(p)) },
            Sheet.Item(getString(R.string.pl_delete), icon = org.fossify.commons.R.drawable.ic_delete_vector, danger = true) {
                PlentyDialogs.show(this, getString(R.string.pl_delete_x, p.name), getString(R.string.pl_delete_info), getString(R.string.pl_delete), {
                    ensureBackgroundThread {
                        store.delete(p)
                        if (p.remote.isNotEmpty()) PlantsSync.deleteRemote(this, PlantsSync.PLANTS, p.remote) else PlantsSync.soon(this)
                    }
                    finish()
                }, getString(org.fossify.commons.R.string.cancel))
            },
        ))
    }

    private fun statusName(s: String) = getString(when (s) {
        Plant.PROPAGATING -> R.string.pl_status_propagating
        Plant.WISHLIST -> R.string.pl_status_wishlist
        Plant.GONE -> R.string.pl_status_gone
        else -> R.string.pl_status_growing
    })

    private fun move(p: Plant) {
        PlacePicker.pick(this, p.homeId, p.spotId) { homeId, spotId ->
            ensureBackgroundThread {
                val h = store.home(homeId)
                val text = listOfNotNull(h?.name, h?.spot(spotId)?.name).joinToString(" › ")
                val moved = p.copy(homeId = homeId, spotId = spotId, log = (p.log + LogEntry(kind = LogEntry.MOVED, by = PlantsSync.myName(this), text = text)).takeLast(PlantStore.MAX_LOG))
                store.save(moved)
                PlantsSync.soon(this)
            }
        }
    }

    private fun status(p: Plant) {
        Sheet.choose(this, getString(R.string.pl_change_status), null, listOf(
            PlentyChoice(getString(R.string.pl_status_growing), getString(R.string.pl_status_growing_info)) { ensureBackgroundThread { store.save(p.copy(status = Plant.GROWING)) } },
            PlentyChoice(getString(R.string.pl_status_propagating), getString(R.string.pl_status_propagating_info)) { ensureBackgroundThread { store.save(p.copy(status = Plant.PROPAGATING)) } },
            PlentyChoice(getString(R.string.pl_status_wishlist), getString(R.string.pl_status_wishlist_info)) { ensureBackgroundThread { store.save(p.copy(status = Plant.WISHLIST)) } },
            PlentyChoice(getString(R.string.pl_status_gone), getString(R.string.pl_status_gone_info)) { ensureBackgroundThread { store.save(p.copy(status = Plant.GONE)) } },
        ), picked = listOf(Plant.GROWING, Plant.PROPAGATING, Plant.WISHLIST, Plant.GONE).indexOf(p.status))
    }

    private fun addCutting(p: Plant) = addCutting(this, p)

    private fun share(p: Plant) {
        val text = buildString {
            append(p.name)
            if (p.scientific.isNotEmpty()) append(" (").append(p.scientific).append(")")
            append("\n")
            Task.entries.filter { p.every(it) > 0 }.forEach { t -> append(Care.taskName(this@PlantActivity, t)).append(": ").append(Bits.everyWords(this@PlantActivity, p.every(t)).lowercase()).append("\n") }
            if (p.isToxic) append(getString(R.string.pl_toxic_pets)).append("\n")
            if (p.notes.isNotEmpty()) append(p.notes).append("\n")
            append("\n").append(getString(R.string.pl_shared_from))
        }
        try {
            startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text).putExtra(Intent.EXTRA_SUBJECT, p.name), p.name))
        } catch (_: Exception) {
            toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    /** The plant's photos, newest first, with the date each was taken (a growth timeline). */
    private fun timeline(p: Plant) {
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 16), Bits.dp(context, 8), Bits.dp(context, 16), Bits.dp(context, 8))
        }
        val dates = p.log.filter { it.photo.isNotEmpty() }.associate { it.photo to it.at }
        for (name in p.photos.reversed()) {
            val img = ImageView(this).apply {
                adjustViewBounds = true
                scaleType = ImageView.ScaleType.FIT_CENTER
                contentDescription = getString(R.string.pl_photo_of, p.name)
            }
            box.addView(img, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            dates[name]?.let { at -> box.addView(PlentyUi.text(this, DateFormat.getDateInstance(DateFormat.MEDIUM).format(Date(at)), 0.85f).apply { setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 12)) }) }
            ensureBackgroundThread {
                val b = store.thumb(name, 1000)
                runOnUiThread { if (b != null) img.setImageBitmap(b) }
            }
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(getString(R.string.pl_timeline))
            .setView(ScrollView(this).apply { addView(box) })
            .setPositiveButton(org.fossify.commons.R.string.ok, null)
            .create().also { d ->
                d.setOnShowListener { PlentyDialogs.style(this, d) }
                d.show()
            }
    }

    companion object {
        const val EXTRA_ID = "plant_id"

        /** A cutting or pup of [p]: a new plant, propagating, with [p] as its parent. Opens it. */
        fun addCutting(a: android.app.Activity, p: Plant) {
            ensureBackgroundThread {
                val kid = p.copy(id = java.util.UUID.randomUUID().toString(), name = a.getString(R.string.pl_cutting_name, p.name), status = Plant.PROPAGATING,
                    parentId = p.id, photos = emptyList(), log = listOf(LogEntry(kind = LogEntry.ADDED, by = PlantsSync.myName(a), text = a.getString(R.string.pl_cutting_from, p.name))),
                    created = System.currentTimeMillis(), last = Task.entries.associate { it.key to System.currentTimeMillis() }, remote = "", rev = 0, dirty = false,
                    owner = "", share = "", viewOnly = false, checkAt = 0, checkWhy = "", every = mapOf(Task.WATER.key to 2, Task.MIST.key to 2))
                PlantStore.get(a).save(kid, touch = false)
                PlantsSync.soon(a)
                a.runOnUiThread { a.startActivity(Intent(a, PlantActivity::class.java).putExtra(EXTRA_ID, kid.id)) }
            }
        }
    }
}
