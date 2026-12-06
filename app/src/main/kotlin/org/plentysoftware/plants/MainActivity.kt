package org.plentysoftware.plants

import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import androidx.recyclerview.widget.GridLayoutManager
import androidx.recyclerview.widget.RecyclerView
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.views.MyFloatingActionButton
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.list
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import java.text.DateFormat
import java.util.Date

/**
 * Plenty Plants' main screen, as designed: Today, Plants, Scan and Tools along the bottom. The top bar shows the home
 * you're looking at (tap the house to change it), and on Today and Plants the home's spots as chips.
 */
class MainActivity : PlantsBaseActivity() {
    private val store by lazy { PlantStore.get(this) }
    private val prefs by lazy { PlantsPrefs(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var bottom: PlentyBottomBar
    private lateinit var list: RecyclerView
    private lateinit var fab: MyFloatingActionButton
    private val adapter = ViewsAdapter()
    private var tab = TODAY

    private var homes = listOf<Home>()
    private var plants = listOf<Plant>()
    private var weather = mapOf<String, Weather.Report>()
    private var soil = mapOf<String, Int>()

    // Today and Plants: the spot picked ("" for all), Plants' filter and search
    private var spot = ""
    private var filter = ALL
    private var query = ""

    private val changed = { runOnUiThread { if (!isDestroyed) load(false) } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
        val root = FrameLayout(this)
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        column.addView(top)
        list = RecyclerView(this).apply {
            clipToPadding = false
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 96))
            adapter = this@MainActivity.adapter
        }
        column.addView(list, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        bottom = PlentyBottomBar(this)
        column.addView(bottom)
        root.addView(column)
        fab = MyFloatingActionButton(this).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_plus_vector)
            contentDescription = getString(R.string.pl_add_plant)
            setOnClickListener { addPlant() }
        }
        root.addView(fab, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.END))
        setContentView(root)
        top.enableSearch(getString(R.string.pl_search)) {
            query = it
            if (it.isNotEmpty() && tab != PLANTS) switchTo(PLANTS) else draw()
        }
        bottom.setTabs(listOf(
            PlentyBottomBar.Tab(TODAY, R.drawable.pl_ic_today, getString(R.string.pl_tab_today)),
            PlentyBottomBar.Tab(PLANTS, R.drawable.pl_ic_plants, getString(R.string.pl_tab_plants)),
            PlentyBottomBar.Tab(SCAN, R.drawable.pl_ic_scan, getString(R.string.pl_tab_scan)),
            PlentyBottomBar.Tab(TOOLS, R.drawable.pl_ic_tools, getString(R.string.pl_tab_tools)),
        ), TODAY)
        bottom.onSelect = { switchTo(it) }
        bottom.onReselect = { list.smoothScrollToPosition(0) }
        PlentyUi.placeFab(fab, bottom)
        PlantStore.onChange(changed)
        layout()
        if (savedInstanceState != null) {
            spot = savedInstanceState.getString(STATE_SPOT) ?: ""
            filter = savedInstanceState.getString(STATE_FILTER) ?: ALL
            savedInstanceState.getString(STATE_TAB)?.let { tab = it; bottom.select(it) }
        }
        handle(intent)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(STATE_TAB, tab)
        outState.putString(STATE_SPOT, spot)
        outState.putString(STATE_FILTER, filter)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handle(intent)
    }

    private fun handle(i: Intent?) {
        i?.getStringExtra(EXTRA_TAB)?.let { switchTo(it) }
    }

    override fun onDestroy() {
        PlantStore.removeListener(changed)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        bottom.colour()
        paint(top, bottomIsBar = true)
        fab.backgroundTintList = ColorStateList.valueOf(PlentyTheme.buttonColor(this))
        fab.imageTintList = ColorStateList.valueOf(PlentyTheme.onColor(PlentyTheme.buttonColor(this)))
        load(true)
        PlantsSync.maybeSync(this) { runOnUiThread { if (!isDestroyed) load(false) } }
    }

    override fun onBackPressedCompat(): Boolean = when {
        top.isSearching -> {
            top.clearSearch()
            true
        }
        tab != TODAY -> {
            switchTo(TODAY)
            true
        }
        else -> false
    }

    private fun switchTo(t: String) {
        tab = t
        if (bottom.selected != t) bottom.select(t)
        layout()
        draw()
        list.scrollToPosition(0)
    }

    /** Plants as tiles two (or more) across; everything else one column (more on a tablet). */
    private fun layout() {
        val columns = if (tab == PLANTS) maxOf(2, Wide.columns(this, 180, 6)) else Wide.columns(this)
        list.layoutManager = GridLayoutManager(this, columns).apply {
            spanSizeLookup = object : GridLayoutManager.SpanSizeLookup() {
                override fun getSpanSize(position: Int) = if (adapter.isTile(position)) 1 else columns
            }
        }
    }

    /** Reads everything, then (in the background) the weather and soil sensors, and draws again with them. */
    private fun load(fetch: Boolean) {
        ensureBackgroundThread {
            val h = store.homes()
            val p = store.all()
            val cachedWx = h.mapNotNull { home -> Weather.cached(this, home)?.let { home.id to it } }.toMap()
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                homes = h
                plants = p
                if (weather.isEmpty()) weather = cachedWx
                if (prefs.home.isNotEmpty() && homes.none { it.id == prefs.home }) prefs.home = ""
                if (spot.isNotEmpty() && currentHome()?.spot(spot) == null) spot = ""
                draw()
            }
            if (!fetch) return@ensureBackgroundThread
            val wx = h.mapNotNull { home -> Weather.report(this, home)?.let { home.id to it } }.toMap()
            val s = try {
                Sensors.readings(this, p)
            } catch (_: Exception) {
                emptyMap()
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                weather = wx
                soil = s
                draw()
            }
        }
    }

    private fun currentHome(): Home? = homes.firstOrNull { it.id == prefs.home } ?: homes.singleOrNull()

    /** Plants in the home (and spot) being looked at. */
    private fun shown(): List<Plant> {
        val home = homes.firstOrNull { it.id == prefs.home }
        return plants.filter { p -> (home == null || p.homeId == home.id) && (spot.isEmpty() || p.spotId == spot) }
    }

    // ------------------------------------------------------------------------------------------------ drawing

    private fun draw() {
        top.clearActions()
        val home = homes.firstOrNull { it.id == prefs.home }
        top.setTitle(when (tab) {
            SCAN -> getString(R.string.pl_tab_scan)
            TOOLS -> getString(R.string.pl_tab_tools)
            else -> home?.name ?: if (homes.size == 1) homes[0].name else if (homes.isEmpty()) getString(R.string.app_launcher_name) else getString(R.string.pl_all_homes)
        })
        if (tab == TODAY || tab == PLANTS) top.addAction(R.drawable.pl_ic_home, getString(R.string.pl_change_home)) { pickHome() }
        if (tab == PLANTS) top.addAction(org.fossify.commons.R.drawable.ic_sort_vector, getString(R.string.pl_sort)) { sortMenu(it) }
        top.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.pl_settings)) {
            startActivity(Intent(this, PlantsSettingsActivity::class.java))
        }
        val spots = currentHome()?.takeIf { prefs.home.isNotEmpty() || homes.size == 1 }?.spots ?: emptyList()
        when {
            tab == PLANTS && !top.isSearching -> top.setChips(listOf(
                ALL to getString(R.string.pl_filter_all, plants.count { it.status != Plant.GONE && it.status != Plant.WISHLIST }),
                NEEDS to getString(R.string.pl_filter_needs),
                SAFE to getString(R.string.pl_filter_safe),
                TOXIC to getString(R.string.pl_filter_toxic),
                PROPAGATING to getString(R.string.pl_filter_propagating),
                WISHLIST to getString(R.string.pl_filter_wishlist),
            ) + spots.map { SPOT + it.id to it.name }, if (spot.isNotEmpty()) SPOT + spot else filter) { picked ->
                if (picked.startsWith(SPOT)) {
                    spot = if (spot == picked.removePrefix(SPOT)) "" else picked.removePrefix(SPOT)
                } else {
                    filter = picked
                    spot = ""
                }
                draw()
            }
            tab == TODAY && spots.size > 1 -> top.setChips(listOf(ALL to getString(R.string.pl_all_spots)) + spots.map { it.id to it.name }, spot.ifEmpty { ALL }) {
                spot = if (it == ALL) "" else it
                draw()
            }
            else -> top.slot.removeAllViews()
        }
        (top.searchField?.parent as? View)?.visibility = if (tab == TODAY || tab == PLANTS) View.VISIBLE else View.GONE
        top.colour()
        fab.visibility = if (tab == PLANTS && plants.isNotEmpty()) View.VISIBLE else View.GONE
        adapter.submit(when (tab) {
            PLANTS -> plantViews()
            SCAN -> scanViews()
            TOOLS -> toolViews()
            else -> todayViews()
        })
    }

    // ------------------------------------------------------------------------------------------------ Today

    private fun todayViews(): List<View> {
        val out = ArrayList<View>()
        if (prefs.awayUntil > System.currentTimeMillis()) out.add(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_away, Bits.soft(context, 0xFF3C4C63.toInt()), Bits.cool(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_away_on, Units.date(context, prefs.awayUntil)), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_away_on_info), 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            Bits.clickable(this) { ToolActivity.open(this@MainActivity, ToolActivity.AWAY) }
        })
        if (homes.isEmpty()) {
            out.add(welcomeCard())
            return out
        }
        weatherCard()?.let { out.add(it) }
        val mine = shown()
        if (mine.none { it.isGrowing }) {
            out.add(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, getString(R.string.pl_no_plants_title), 1.1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_no_plants_body), 0.9f).apply { setPadding(0, Bits.dp(context, 6), 0, Bits.dp(context, 12)) })
                addView(Bits.row(context,
                    Bits.button(context, getString(R.string.pl_identify_plant), true, R.drawable.pl_ic_identify) { startActivity(Intent(this@MainActivity, IdentifyActivity::class.java)) },
                    Bits.button(context, getString(R.string.pl_add_by_name), false) { startActivity(Intent(this@MainActivity, AddPlantActivity::class.java)) },
                ))
            })
            return out
        }
        val extra = Care.Extra(weather, soil)
        val due = Care.due(this, mine, homes, extra)
        val todo = due.filter { !it.skipped }
        val done = Care.doneToday(mine)
        out.add(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.BOTTOM
            setPadding(Bits.dp(context, 6), Bits.dp(context, 14), Bits.dp(context, 6), Bits.dp(context, 4))
            addView(PlentyUi.text(context, getString(R.string.pl_todays_care), 1.25f, bold = true).apply { androidx.core.view.ViewCompat.setAccessibilityHeading(this, true) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, getString(R.string.pl_left_done, todo.size, done.size), 0.85f, bold = true).apply { alpha = 0.8f })
        })
        if (todo.isEmpty()) out.add(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_plants, Bits.soft(context, 0xFF2D6A45.toInt()), Bits.green(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_all_done), 1f, bold = true))
                addView(PlentyUi.text(context, nextUp(mine), 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })
        for (d in todo) out.add(Wide.tile(dueCard(d)))
        val skipped = due.filter { it.skipped }
        if (skipped.isNotEmpty()) {
            out.add(Bits.label(this, getString(R.string.pl_skipped_rain)))
            for (d in skipped) out.add(Wide.tile(dueCard(d)))
        }
        if (done.isNotEmpty()) {
            out.add(Bits.label(this, getString(R.string.pl_done_today)))
            for ((p, e) in done.take(12)) out.add(Wide.tile(Bits.card(this) {
                addView(Bits.photo(context, p, 44))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(Bits.dp(context, 12), 0, 0, 0)
                    addView(PlentyUi.text(context, p.name, 1f, bold = true))
                    val who = if (e.by.isEmpty()) "" else " " + getString(R.string.pl_by_x, e.by)
                    addView(PlentyUi.text(context, Care.doneName(context, e.kind) + who + " · " + Units.time(context, e.at), 0.85f, color = Bits.green(context), bold = true))
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                alpha = 0.85f
                contentDescription = p.name + ", " + Care.doneName(context, e.kind)
                Bits.clickable(this) { openPlant(p) }
            }))
        }
        return out
    }

    private fun nextUp(mine: List<Plant>): String {
        var best: Pair<Plant, Int>? = null
        for (p in mine.filter { it.isGrowing }) {
            val home = homes.firstOrNull { it.id == p.homeId }
            val n = Care.nextIn(this, p, Task.WATER, home) ?: continue
            if (best == null || n < best.second) best = p to n
        }
        val b = best ?: return getString(R.string.pl_all_done_info)
        return getString(R.string.pl_next_up, b.first.name, Bits.dueWords(this, b.second).replaceFirstChar { it.lowercase() })
    }

    private fun dueCard(d: Care.Due): View = Bits.card(this) {
        val p = d.plant
        val warn = d.task == Task.CHECK
        addView(Bits.photo(context, p, 48))
        val spotName = homes.firstOrNull { it.id == p.homeId }?.spot(p.spotId)?.name
        val line = listOfNotNull(Care.taskName(context, d.task), spotName, d.note.ifEmpty { null },
            if (d.late > 0) resources.getQuantityString(R.plurals.pl_days_late, d.late, d.late) else null).joinToString(" · ")
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), 0, Bits.dp(context, 6), 0)
            addView(PlentyUi.text(context, p.name, 1f, bold = true).apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END })
            addView(PlentyUi.text(context, line, 0.85f, color = if (warn || d.late > 0) Bits.warm(context) else context.getProperTextColor()).apply { if (!warn && d.late == 0) alpha = 0.8f })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        contentDescription = p.name + ". " + line
        Bits.clickable(this) { openPlant(p) }
        if (d.skipped) {
            alpha = 0.75f
            addView(PlentyUi.iconButton(context, R.drawable.pl_ic_water, getString(R.string.pl_water_anyway, p.name), Bits.accentText(context)) { markDone(d) })
            return@card
        }
        if (p.viewOnly) return@card
        addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_snooze_vector, getString(R.string.pl_snooze_x, p.name), context.getProperTextColor()) { snooze(d) }.apply {
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 24, stroke = PlentyTheme.mix(context.getProperTextColor(), PlentyUi.cardColor(context), 0.7f))
        }, LinearLayout.LayoutParams(Bits.dp(context, 48), Bits.dp(context, 48)).apply { marginEnd = Bits.dp(context, 8) })
        addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_check_vector, getString(R.string.pl_mark_done_x, Care.taskName(context, d.task), p.name),
            PlentyTheme.onColor(PlentyTheme.buttonColor(context))) { markDone(d) }.apply {
            background = PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 24)
        }, LinearLayout.LayoutParams(Bits.dp(context, 48), Bits.dp(context, 48)))
    }

    private fun markDone(d: Care.Due) {
        if (d.task == Task.CHECK) {
            PlentyDialogs.choose(this, d.plant.name, d.plant.checkWhy.ifEmpty { null }, listOf(
                PlentyChoice(getString(R.string.pl_check_better), getString(R.string.pl_check_better_info)) {
                    ensureBackgroundThread { store.logCare(d.plant.id, Task.CHECK, LogEntry(kind = LogEntry.CHECK, by = PlantsSync.myName(this), text = getString(R.string.pl_check_better))) }
                    PlantsSync.soon(this)
                },
                PlentyChoice(getString(R.string.pl_check_again), getString(R.string.pl_check_again_info)) {
                    startActivity(Intent(this, DiagnoseActivity::class.java).putExtra(DiagnoseActivity.EXTRA_PLANT, d.plant.id))
                },
            ))
            return
        }
        ensureBackgroundThread {
            store.logCare(d.plant.id, d.task, LogEntry(kind = d.task.key, by = PlantsSync.myName(this)))
            PlantsSync.soon(this)
        }
        toast(getString(R.string.pl_done_x, Care.doneName(this, d.task.key), d.plant.name))
    }

    private fun snooze(d: Care.Due) {
        PlentyDialogs.choose(this, getString(R.string.pl_snooze), null, listOf(1, 2, 3, 7).map { n ->
            PlentyChoice(resources.getQuantityString(R.plurals.pl_snooze_days, n, n)) {
                val until = Care.startOfDay() + n * 86_400_000L + 3600_000L
                ensureBackgroundThread { store.save(d.plant.copy(snoozed = d.plant.snoozed + (d.task.key to until))) }
            }
        } + PlentyChoice(getString(R.string.pl_skip_this_one), getString(R.string.pl_skip_this_one_info)) {
            ensureBackgroundThread { store.logCare(d.plant.id, d.task, LogEntry(kind = LogEntry.SKIPPED, by = PlantsSync.myName(this), text = Care.taskName(this, d.task))) }
        })
    }

    private fun weatherCard(): View? {
        val home = homes.firstOrNull { it.id == prefs.home } ?: homes.firstOrNull { it.hasPlace } ?: return null
        val wx = weather[home.id]
        if (!home.hasPlace) return Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_weather, Bits.soft(context, 0xFF3C4C63.toInt()), Bits.cool(context)))
            addView(PlentyUi.text(context, getString(R.string.pl_weather_no_place), 0.92f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = Bits.dp(context, 12) })
            Bits.clickable(this) { HomesActivity.edit(this@MainActivity, home.id) }
        }
        // the weather is an online source, off until it's switched on: say so, once there's a town to ask about
        if (wx == null && prefs.weatherCare && !Sources.isOn(this, Sources.WEATHER_OPENMETEO)) return Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_weather, Bits.soft(context, 0xFF3C4C63.toInt()), Bits.cool(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_weather_off), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_weather_off_info), 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = getString(R.string.pl_weather_off) + ". " + getString(R.string.pl_weather_off_info)
            Bits.clickable(this) { HomesActivity.askWeather(this@MainActivity, { load(true) }) }
        }
        if (wx == null) return null
        val bar = PlentyTheme.shownBarColor(this)
        val on = PlentyTheme.onColor(bar)
        return LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = PlentyUi.rounded(context, bar, 20)
            setPadding(Bits.dp(context, 16), Bits.dp(context, 12), Bits.dp(context, 16), Bits.dp(context, 12))
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, Bits.dp(context, 4), 0, Bits.dp(context, 4)) }
            addView(android.widget.ImageView(context).apply {
                setImageResource(if (wx.rainToday >= 1) R.drawable.pl_ic_rain else R.drawable.pl_ic_weather)
                imageTintList = ColorStateList.valueOf(on)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(Bits.dp(context, 34), Bits.dp(context, 34)))
            val day = wx.todayDay
            val line1 = getString(R.string.pl_weather_line, Units.deg(context, wx.now), Weather.words(context, day?.code ?: wx.code), Units.deg(context, day?.max ?: wx.now))
            val outdoor = plants.any { p -> p.isGrowing && p.homeId == home.id && home.spot(p.spotId)?.outdoors == true }
            val line2 = when {
                outdoor && (wx.rainToday >= prefs.rainSkipMm || wx.rainYesterday >= prefs.rainSkipMm) -> getString(R.string.pl_weather_skip, Units.rain(context, maxOf(wx.rainToday, wx.rainYesterday)))
                outdoor && wx.maxToday >= prefs.hotDay -> getString(R.string.pl_weather_hot)
                wx.rainToday >= 1 -> getString(R.string.pl_weather_rain, Units.rain(context, wx.rainToday))
                else -> getString(R.string.pl_weather_humidity, wx.humidity)
            }
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, line1, 1f, color = on, bold = true))
                addView(PlentyUi.text(context, line2, 0.85f, color = on))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = home.name + ". " + line1 + ". " + line2
        }
    }

    private fun welcomeCard(): View = Bits.card(this, vertical = true) {
        addView(PlentyUi.text(context, getString(R.string.pl_welcome_title), 1.2f, bold = true))
        addView(PlentyUi.text(context, getString(R.string.pl_welcome_body), 0.92f).apply { setPadding(0, Bits.dp(context, 6), 0, Bits.dp(context, 12)) })
        addView(Bits.button(context, getString(R.string.pl_add_home), true, R.drawable.pl_ic_home) { HomesActivity.add(this@MainActivity) })
        addView(View(context), LinearLayout.LayoutParams(1, Bits.dp(context, 8)))
        addView(Bits.button(context, getString(R.string.pl_identify_plant), false, R.drawable.pl_ic_identify) { startActivity(Intent(this@MainActivity, IdentifyActivity::class.java)) })
    }

    // ------------------------------------------------------------------------------------------------ Plants

    private fun plantViews(): List<View> {
        val out = ArrayList<View>()
        val q = query.trim().lowercase()
        val needs = if (filter == NEEDS) Care.due(this, plants, homes, Care.Extra(weather, soil)).filter { !it.skipped }.map { it.plant.id }.toSet() else emptySet()
        var list = (if (q.isNotEmpty()) plants else shown()).filter { p ->
            when (filter) {
                NEEDS -> p.id in needs
                SAFE -> p.toxicity == Plant.SAFE && p.status != Plant.WISHLIST
                TOXIC -> p.isToxic && p.status != Plant.WISHLIST
                PROPAGATING -> p.status == Plant.PROPAGATING
                WISHLIST -> p.status == Plant.WISHLIST
                else -> p.status != Plant.WISHLIST && p.status != Plant.GONE
            }
        }.filter { q.isEmpty() || q.split(' ').filter { w -> w.isNotBlank() }.all { w -> it.searchText.contains(w) } }
        val dueIds = Care.due(this, list, homes, Care.Extra(weather, soil)).filter { !it.skipped }.map { it.plant.id }.toSet()
        list = when (prefs.sort) {
            "name" -> list.sortedBy { it.name.lowercase() }
            "recent" -> list.sortedByDescending { it.created }
            else -> list.sortedWith(compareBy<Plant> { it.id !in dueIds }.thenBy { it.name.lowercase() })
        }
        if (plants.isEmpty()) {
            out.add(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, getString(R.string.pl_no_plants_title), 1.1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_no_plants_body), 0.9f).apply { setPadding(0, Bits.dp(context, 6), 0, Bits.dp(context, 12)) })
                addView(Bits.button(context, getString(R.string.pl_add_plant), true, org.fossify.commons.R.drawable.ic_plus_vector) { addPlant() })
            })
            return out
        }
        if (list.isEmpty()) {
            out.add(Bits.empty(this, getString(if (filter == WISHLIST) R.string.pl_wishlist_empty else R.string.pl_nothing_found)))
            return out
        }
        for (p in list) out.add(Wide.tile(plantTile(p, p.id in dueIds)))
        return out
    }

    private fun plantTile(p: Plant, needsCare: Boolean): View = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        PlentyUi.card(this)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(Bits.dp(context, 4), Bits.dp(context, 4), Bits.dp(context, 4), Bits.dp(context, 4)) }
        clipToOutline = true
        val pic = Bits.photo(context, p, 110, radiusDp = 0, widthMatch = true)
        val frame = FrameLayout(context)
        frame.addView(pic, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 110)))
        if (p.isToxic && prefs.hasPets) frame.addView(PlentyUi.text(context, getString(R.string.pl_toxic_badge), 0.7f, color = 0xFFFFFFFF.toInt(), bold = true).apply {
            background = PlentyUi.rounded(context, 0xFF9A3412.toInt(), 8)
            setPadding(Bits.dp(context, 7), Bits.dp(context, 3), Bits.dp(context, 7), Bits.dp(context, 3))
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.END).apply { setMargins(0, Bits.dp(context, 8), Bits.dp(context, 8), 0) })
        addView(frame)
        val words = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 10), Bits.dp(context, 12), Bits.dp(context, 12))
        }
        words.addView(PlentyUi.text(context, p.name, 0.95f, bold = true).apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END })
        val home = homes.firstOrNull { it.id == p.homeId }
        words.addView(PlentyUi.text(context, home?.spot(p.spotId)?.name ?: home?.name ?: getString(R.string.pl_no_home), 0.8f).apply { alpha = 0.8f })
        val status = when {
            p.status == Plant.WISHLIST -> getString(R.string.pl_status_wishlist)
            p.status == Plant.PROPAGATING -> getString(R.string.pl_status_propagating)
            needsCare -> getString(R.string.pl_needs_care)
            else -> {
                val n = Care.nextIn(context, p, Task.WATER, home)
                if (n == null) getString(R.string.pl_happy) else getString(R.string.pl_next_water, Bits.dueWords(context, n).replaceFirstChar { it.lowercase() })
            }
        }
        words.addView(PlentyUi.text(context, status, 0.8f, color = if (needsCare) Bits.warm(context) else Bits.green(context), bold = true).apply { setPadding(0, Bits.dp(context, 4), 0, 0) })
        whoseLine(p)?.let { words.addView(PlentyUi.text(context, it, 0.75f).apply { alpha = 0.75f }) }
        addView(words)
        contentDescription = listOfNotNull(p.name, home?.name, status, if (p.isToxic) getString(R.string.pl_toxic_badge) else null).joinToString(". ")
        Bits.clickable(this) { openPlant(p) }
    }

    private fun whoseLine(p: Plant) = Bits.whose(this, p.owner, p.share)

    /** The sort button: the shared menu card under the bar, a tick on the order in use. */
    private fun sortMenu(anchor: View) {
        val items = listOf("care" to R.string.pl_sort_care, "name" to R.string.pl_sort_name, "recent" to R.string.pl_sort_recent).map { (key, words) ->
            PlentyListItem(getString(words), picked = prefs.sort == key) { prefs.sort = key; draw() }
        }
        if (PlentyMenu.show(anchor, items) == null) PlentyDialogs.list(this, getString(R.string.pl_sort), null, items)
    }

    // ------------------------------------------------------------------------------------------------ Scan

    private fun scanViews(): List<View> {
        val out = ArrayList<View>()
        out.add(bigChoice(R.drawable.pl_ic_identify, getString(R.string.pl_identify_plant), getString(R.string.pl_identify_plant_info), PlentyTheme.shownBarColor(this)) {
            startActivity(Intent(this, IdentifyActivity::class.java))
        })
        out.add(bigChoice(R.drawable.pl_ic_diagnose, getString(R.string.pl_diagnose_plant), getString(R.string.pl_diagnose_plant_info), PlentyTheme.buttonColor(this)) {
            startActivity(Intent(this, DiagnoseActivity::class.java))
        })
        out.add(Bits.row(this,
            Bits.button(this, getString(R.string.pl_use_a_photo), false, R.drawable.pl_ic_photo) {
                startActivity(Intent(this, IdentifyActivity::class.java).putExtra(IdentifyActivity.EXTRA_PICK, true))
            },
            Bits.button(this, getString(R.string.pl_scan_label), false, R.drawable.pl_ic_qr) { LabelScan.start(this) },
        ))
        val scans = store.scans()
        out.add(Bits.label(this, getString(R.string.pl_recent_scans)))
        if (scans.isEmpty()) out.add(Bits.note(this, getString(R.string.pl_no_scans)))
        for (s in scans.take(15)) out.add(Wide.tile(Bits.card(this) {
            val dx = s.kind == Scan.DIAGNOSE
            addView(Bits.tile(context, if (dx) R.drawable.pl_ic_diagnose else R.drawable.pl_ic_identify,
                Bits.soft(context, if (dx) 0xFF8A4A00.toInt() else 0xFF2D6A45.toInt()), if (dx) Bits.warm(context) else Bits.green(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, s.title, 1f, bold = true))
                addView(PlentyUi.text(context, PlentyUi.ago(context, s.at).toString() + " · " + s.detail, 0.85f).apply { alpha = 0.8f; maxLines = 2 })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = s.title + ". " + s.detail
            Bits.clickable(this) {
                if (dx) startActivity(Intent(this@MainActivity, DiagnoseActivity::class.java).putExtra(DiagnoseActivity.EXTRA_SCAN, s.id))
                else startActivity(Intent(this@MainActivity, IdentifyActivity::class.java).putExtra(IdentifyActivity.EXTRA_SCAN, s.id))
            }
            setOnLongClickListener {
                PlentyDialogs.show(this@MainActivity, s.title, getString(R.string.pl_delete_scan_q), getString(R.string.pl_delete), {
                    ensureBackgroundThread { store.deleteScan(s.id) }
                }, getString(org.fossify.commons.R.string.cancel))
                true
            }
        }))
        return out
    }

    private fun bigChoice(icon: Int, title: String, body: String, colour: Int, onClick: () -> Unit): View {
        val on = PlentyTheme.onColor(colour)
        return LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = PlentyUi.rounded(context, colour, 24)
            val short = PlentyUi.isShort(context)
            setPadding(Bits.dp(context, 18), Bits.dp(context, if (short) 12 else 20), Bits.dp(context, 18), Bits.dp(context, if (short) 12 else 20))
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, Bits.dp(context, 6), 0, Bits.dp(context, 6)) }
            addView(FrameLayout(context).apply {
                background = PlentyUi.rounded(context, PlentyTheme.mix(colour, on, 0.18f), 18)
                addView(android.widget.ImageView(context).apply {
                    setImageResource(icon)
                    imageTintList = ColorStateList.valueOf(on)
                    importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                }, FrameLayout.LayoutParams(Bits.dp(context, 32), Bits.dp(context, 32), Gravity.CENTER))
            }, LinearLayout.LayoutParams(Bits.dp(context, if (short) 48 else 60), Bits.dp(context, if (short) 48 else 60)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 16), 0, 0, 0)
                addView(PlentyUi.text(context, title, 1.25f, color = on, bold = true))
                addView(PlentyUi.text(context, body, 0.9f, color = on).apply { setPadding(0, Bits.dp(context, 4), 0, 0) })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = "$title. $body"
            Bits.clickable(this) { onClick() }
        }
    }

    // ------------------------------------------------------------------------------------------------ Tools

    private fun toolViews(): List<View> {
        val out = ArrayList<View>()
        fun group(label: String, tools: List<Triple<Int, String, () -> Unit>>) {
            out.add(Bits.label(this, label))
            out.add(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                tools.chunked(3).forEach { rowTools ->
                    addView(LinearLayout(context).apply {
                        orientation = LinearLayout.HORIZONTAL
                        rowTools.forEach { (icon, name, go) ->
                            addView(toolTile(icon, name, go), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply {
                                setMargins(Bits.dp(context, 4), Bits.dp(context, 4), Bits.dp(context, 4), Bits.dp(context, 4))
                            })
                        }
                        repeat(3 - rowTools.size) { addView(View(context), LinearLayout.LayoutParams(0, 1, 1f)) }
                    })
                }
            })
        }
        group(getString(R.string.pl_tools_measure), listOf(
            Triple(R.drawable.pl_ic_sun, getString(R.string.pl_tool_light)) { startActivity(Intent(this, LightMeterActivity::class.java)) },
            Triple(R.drawable.pl_ic_water, getString(R.string.pl_tool_water)) { ToolActivity.open(this, ToolActivity.WATER) },
            Triple(R.drawable.pl_ic_pot, getString(R.string.pl_tool_repot)) { ToolActivity.open(this, ToolActivity.REPOT) },
        ))
        group(getString(R.string.pl_tools_safety), listOf(
            Triple(R.drawable.pl_ic_shield, getString(R.string.pl_tool_safety)) { ToolActivity.open(this, ToolActivity.SAFETY) },
            Triple(R.drawable.pl_ic_weed, getString(R.string.pl_tool_weeds)) { ToolActivity.open(this, ToolActivity.WEEDS) },
            Triple(R.drawable.pl_ic_bug, getString(R.string.pl_tool_pests)) { ToolActivity.open(this, ToolActivity.PESTS) },
        ))
        group(getString(R.string.pl_tools_home), listOf(
            Triple(R.drawable.pl_ic_sensor, getString(R.string.pl_tool_sensors)) { ToolActivity.open(this, ToolActivity.SENSORS) },
            Triple(R.drawable.pl_ic_away, getString(R.string.pl_tool_away)) { ToolActivity.open(this, ToolActivity.AWAY) },
            Triple(R.drawable.pl_ic_qr, getString(R.string.pl_tool_labels)) { ToolActivity.open(this, ToolActivity.LABELS) },
            Triple(R.drawable.pl_ic_cutting, getString(R.string.pl_tool_propagation)) { ToolActivity.open(this, ToolActivity.PROPAGATION) },
            Triple(R.drawable.pl_ic_calendar, getString(R.string.pl_tool_veggie)) { ToolActivity.open(this, ToolActivity.VEGGIE) },
            Triple(R.drawable.pl_ic_box, getString(R.string.pl_tool_supplies)) { ToolActivity.open(this, ToolActivity.SUPPLIES) },
        ))
        group(getString(R.string.pl_tools_learn), listOf(
            Triple(R.drawable.pl_ic_note, getString(R.string.pl_tool_guides)) { ToolActivity.open(this, ToolActivity.GUIDES) },
            Triple(R.drawable.pl_ic_home, getString(R.string.pl_tool_homes)) { startActivity(Intent(this, HomesActivity::class.java)) },
            Triple(R.drawable.pl_ic_wishlist, getString(R.string.pl_tool_wishlist)) { filter = WISHLIST; spot = ""; switchTo(PLANTS) },
        ))
        return out
    }

    private fun toolTile(icon: Int, name: String, go: () -> Unit): View = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL or Gravity.TOP
        PlentyUi.card(this)
        minimumHeight = Bits.dp(context, if (PlentyUi.isShort(context)) 76 else 96)
        setPadding(Bits.dp(context, 6), Bits.dp(context, 14), Bits.dp(context, 6), Bits.dp(context, 12))
        val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        addView(Bits.tile(context, icon, Bits.soft(context, PlentyTheme.barColor(context)), Bits.barText(context), 40))
        addView(PlentyUi.text(context, name, 0.82f, bold = true).apply { gravity = Gravity.CENTER; setPadding(0, Bits.dp(context, 8), 0, 0); minLines = 2 }, lp)
        contentDescription = name
        Bits.clickable(this) { go() }
    }

    // ------------------------------------------------------------------------------------------------ actions

    private fun pickHome() {
        val choices = ArrayList<PlentyChoice>()
        if (homes.size > 1) choices.add(PlentyChoice(getString(R.string.pl_all_homes)) { prefs.home = ""; spot = ""; draw() })
        homes.forEach { h ->
            val n = plants.count { it.homeId == h.id && it.isGrowing }
            choices.add(PlentyChoice(h.name, resources.getQuantityString(R.plurals.pl_plants_n, n, n) + " · " + Bits.climateName(this, h.climate)) {
                prefs.home = h.id
                spot = ""
                draw()
                load(true)
            })
        }
        choices.add(PlentyChoice(getString(R.string.pl_homes_and_spots), getString(R.string.pl_homes_and_spots_info)) { startActivity(Intent(this, HomesActivity::class.java)) })
        val now = homes.indexOfFirst { it.id == prefs.home }
        PlentyDialogs.choose(this, getString(R.string.pl_change_home), null, choices, picked = if (now >= 0) now + (if (homes.size > 1) 1 else 0) else if (homes.size > 1) 0 else -1)
    }

    private fun addPlant() {
        PlentyDialogs.choose(this, getString(R.string.pl_add_plant), null, listOf(
            PlentyChoice(getString(R.string.pl_identify_plant), getString(R.string.pl_add_identify_info)) { startActivity(Intent(this, IdentifyActivity::class.java)) },
            PlentyChoice(getString(R.string.pl_add_by_name), getString(R.string.pl_add_by_name_info)) {
                startActivity(Intent(this, AddPlantActivity::class.java).putExtra(AddPlantActivity.EXTRA_WISHLIST, filter == WISHLIST))
            },
        ))
    }

    private fun openPlant(p: Plant) = startActivity(Intent(this, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id))

    companion object {
        const val EXTRA_TAB = "plenty_tab"
        const val TODAY = "today"
        const val PLANTS = "plants"
        const val SCAN = "scan"
        const val TOOLS = "tools"
        private const val ALL = "\u0000all"
        private const val NEEDS = "\u0000needs"
        private const val SAFE = "\u0000safe"
        private const val TOXIC = "\u0000toxic"
        private const val PROPAGATING = "\u0000prop"
        private const val WISHLIST = "\u0000wish"
        private const val SPOT = "\u0000spot:"
        private const val STATE_TAB = "tab"
        private const val STATE_SPOT = "spot"
        private const val STATE_FILTER = "filter"
    }
}
