package org.plentysoftware.plants

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.recyclerview.widget.RecyclerView
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi

/** Plenty Plants' application (Fossify's, which sets up the shared code). */
class PlantsApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // an install from before 0.20.0 keeps the sources it had on; a new one starts with the online ones off
        Sources.keepOldDefaults(this, java.io.File(filesDir, "plants.json").exists())
        settings()
        // deleted plants and homes go to the shared recycle bin and come back from it
        org.plentysoftware.bin.PlentyBin.restorers[PlantStore.BIN_KIND] = { c, e -> PlantStore.get(c).restore(e.data) }
        org.plentysoftware.bin.PlentyBin.restorers[PlantStore.HOME_BIN_KIND] = { c, e -> PlantStore.get(c).restoreHome(e.data) }
        // Settings > Your data
        org.plentysoftware.share.PlentyData.app = PlantsData
        // scheduled backups (Settings › Backups): the same export as Your data's
        org.plentysoftware.share.PlentyBackups.schedule(this)
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> PlantsSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> PlantsSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(
            PlantsSync.HOMES to getString(R.string.pl_sync_homes),
            PlantsSync.PLANTS to getString(R.string.pl_sync_plants),
        )
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.pl_privacy_note_title) to getString(R.string.pl_privacy_note)
        // Other ways to sync: your other phone (QR-paired, over Wi-Fi) and a folder; homes, plants, journals and photos
        org.plentysoftware.sync.PlentySync.register(this, PlantsSyncSource)
        Reminders.channels(this)
        Reminders.schedule(this)
        ensureBackgroundThread {
            try {
                PlantStore.get(this).sweepPhotos()
            } catch (_: Exception) {
            }
        }
    }
}

/**
 * Plants' own settings files, with every setting's default, so they go in settings files, Move to a new phone, Export
 * everything and phone sync, and reach a fresh phone. Sources you add and every key stay in a file of their own that's
 * never registered (this phone only). Settings that keep you private can only be made more private by a file: who
 * sees new plants, AI and each online source.
 */
private fun PlantsApp.settings() {
    val file = org.plentysoftware.settings.PlentySettingsFile
    file.addFile(PlantsPrefs.FILE, PlantsPrefs.DEFAULTS)
    file.addFile(Sources.FILE, Sources.defaults())
    // the home this phone is showing is this phone's own
    file.phoneOnly(PlantsPrefs.FILE, "home")
    file.protect(PlantsPrefs.FILE, "who_sees", safeValue = "private")
    file.protect(Sources.FILE, "ai_on", safeValue = false)
    Sources.ONLINE.forEach { file.protect(Sources.FILE, "on_$it", safeValue = false) }
    org.plentysoftware.settings.PlentySettingsRules.appTextRules = PlantsPrefs.TEXT_RULES + Sources.TEXT_RULES
    // what Plants asks Android for, in its own words (Settings > Permissions)
    org.plentysoftware.settings.PlentyPermissions.why = mapOf(
        org.plentysoftware.settings.PlentyPermissions.CAMERA to getString(R.string.pl_perm_camera_why),
        org.plentysoftware.settings.PlentyPermissions.NOTIFICATIONS to getString(R.string.pl_perm_notifications_why),
    )
}

/** Every Plenty Plants screen: Fossify's base screen with Plenty Plants' name and icon. */
abstract class PlantsBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null

    /** The family's colours on the bars and the page, every time the screen comes back. */
    fun paint(top: PlentyTopBar?, bottomIsBar: Boolean = false) {
        top?.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(if (bottomIsBar) PlentyTheme.shownBarColor(this) else getProperBackgroundColor())
    }

    override fun onResume() {
        super.onResume()
        org.plentysoftware.bin.PlentyBin.tellIfPending(this)
    }
}

/** Small pieces of screen every Plenty Plants screen uses. */
object Bits {
    fun dp(c: Context, v: Int) = PlentyUi.dp(c, v)

    fun accentText(c: Context) = PlentyTheme.readableAccent(PlentyTheme.buttonColor(c), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))
    fun barText(c: Context) = PlentyTheme.readableAccent(PlentyTheme.barColor(c), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))

    fun label(c: Context, text: String) = PlentyUi.text(c, text.uppercase(), 0.72f, bold = true).apply {
        alpha = 0.8f
        letterSpacing = 0.06f
        setPadding(dp(c, 6), dp(c, 16), 0, dp(c, 6))
        contentDescription = text
        ViewCompat.setAccessibilityHeading(this, true)
    }

    fun card(c: Context, vertical: Boolean = false, build: LinearLayout.() -> Unit) = LinearLayout(c).apply {
        orientation = if (vertical) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        gravity = if (vertical) Gravity.START else Gravity.CENTER_VERTICAL
        minimumHeight = dp(c, if (PlentyTheme.bigTouch(c)) 64 else 56)
        setPadding(dp(c, 14), dp(c, 10), dp(c, 14), dp(c, 10))
        PlentyUi.card(this)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, dp(c, 4), 0, dp(c, 4)) }
        build()
    }

    fun clickable(v: View, onClick: (View) -> Unit) {
        v.isClickable = true
        v.isFocusable = true
        val tv = android.util.TypedValue()
        v.context.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
        v.foreground = v.context.getDrawable(tv.resourceId)
        v.setOnClickListener { onClick(it) }
    }

    /**
     * A pill-shaped button: filled with the accent (main actions) or outlined. The icon sits right beside the words
     * and the two are centred together (not the icon pinned to the left edge with the words floating in the middle).
     */
    fun button(c: Context, text: String, filled: Boolean, icon: Int? = null, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val ink = if (filled) PlentyTheme.onColor(accent) else c.getProperTextColor()
        return PillButton(c).apply {
            accessibilityDelegate = object : View.AccessibilityDelegate() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: android.view.accessibility.AccessibilityNodeInfo) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    info.className = android.widget.Button::class.java.name
                }
            }
            this.text = text
            gravity = Gravity.CENTER
            textSize = 15f
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            setTextColor(ink)
            minHeight = dp(c, if (PlentyTheme.bigTouch(c)) 56 else 48)
            setPadding(dp(c, 16), dp(c, 8), dp(c, 16), dp(c, 8))
            background = if (filled) PlentyUi.rounded(c, accent, 16) else PlentyUi.rounded(c, PlentyUi.cardColor(c), 16, stroke = PlentyTheme.mix(ink, PlentyUi.cardColor(c), 0.75f))
            if (icon != null) {
                val d = c.getDrawable(icon)?.mutate()
                d?.setTint(ink)
                d?.setBounds(0, 0, dp(c, 20), dp(c, 20))
                setCompoundDrawablesRelative(d, null, null, null)
                compoundDrawablePadding = dp(c, 8)
            }
            clickable(this, onClick)
        }
    }

    /** A chip: picked ones are filled with the accent. */
    fun chip(c: Context, text: String, on: Boolean, toggle: Boolean = true, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val card = PlentyUi.cardColor(c)
        return TextView(c).apply {
            this.text = text
            gravity = Gravity.CENTER
            textSize = 14f
            setTextColor(if (on) PlentyTheme.onColor(accent) else c.getProperTextColor())
            if (on) setTypeface(typeface, android.graphics.Typeface.BOLD)
            minHeight = dp(c, 48)
            minWidth = dp(c, 48)
            setPadding(dp(c, 14), dp(c, 6), dp(c, 14), dp(c, 6))
            background = if (on) PlentyUi.rounded(c, accent, 22) else PlentyUi.rounded(c, card, 22, stroke = PlentyTheme.mix(c.getProperTextColor(), card, 0.8f))
            // read out as a tick box that's ticked or not (WCAG 4.1.2), not as words with "selected" stuck on
            contentDescription = text
            accessibilityDelegate = object : View.AccessibilityDelegate() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: android.view.accessibility.AccessibilityNodeInfo) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    if (toggle) {
                        info.className = android.widget.CheckBox::class.java.name
                        info.isCheckable = true
                        info.isChecked = on
                    } else info.className = android.widget.Button::class.java.name
                }
            }
            clickable(this, onClick)
        }
    }

    /**
     * A search box in a page (care library, add by name): the same pill, magnifier and colours as the search bar in
     * Settings, so every search in the app looks alike.
     */
    fun searchField(c: Context, hint: String, initial: String = "", onText: (String) -> Unit): android.widget.EditText {
        val ink = c.getProperTextColor()
        val card = PlentyUi.cardColor(c)
        val field = android.widget.EditText(c).apply {
            this.hint = hint
            contentDescription = hint
            setText(initial)
            isSingleLine = true
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH
            setTextColor(ink)
            // the hint at full readable contrast (WCAG 1.4.3), the same as every Plenty app's text boxes
            PlentyUi.readableHint(this, card)
            background = null
            setPadding(dp(c, 10), 0, dp(c, 8), 0)
        }
        field.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: android.text.Editable?) = onText(s?.toString().orEmpty())
        })
        field.setOnEditorActionListener { v, _, _ -> PlentyUi.hideKeyboard(v); true }
        return field
    }

    /** [field] in its pill, with the magnifier. */
    fun searchBox(c: Context, field: android.widget.EditText): View = LinearLayout(c).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = dp(c, 52)
        setPadding(dp(c, 16), 0, dp(c, 8), 0)
        val ink = c.getProperTextColor()
        background = PlentyUi.rounded(c, PlentyUi.cardColor(c), 26, stroke = PlentyTheme.mix(ink, PlentyUi.cardColor(c), 0.8f))
        addView(ImageView(c).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_search_vector)
            imageTintList = ColorStateList.valueOf(PlentyTheme.mix(ink, PlentyUi.cardColor(c), 0.3f))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(c, 22), dp(c, 22)))
        addView(field, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, dp(c, 4), 0, dp(c, 4)) }
    }

    /**
     * A page that scrolls: its last card clears the gesture bar or the buttons at the bottom of the screen (with
     * edge-to-edge drawing the end of the page could sit under them).
     */
    fun clearNavBar(scroll: View) {
        val base = scroll.paddingBottom
        (scroll as? ViewGroup)?.clipToPadding = false
        ViewCompat.setOnApplyWindowInsetsListener(scroll) { v, insets ->
            val bottom = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars() or androidx.core.view.WindowInsetsCompat.Type.ime()).bottom
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, base + bottom)
            insets
        }
        ViewCompat.requestApplyInsets(scroll)
    }

    /**
     * The keyboard for the text box in a dialog from PlentyDialogs.ask ([dialog]): numbers for a number, the web
     * address keyboard for an address (the shared ask() only knows plain text and passwords).
     */
    fun inputType(dialog: android.app.Dialog?, type: Int) {
        val field = dialog?.window?.decorView?.let { firstField(it) } ?: return
        field.inputType = type
        field.setSelection(field.text?.length ?: 0)
    }

    fun asAddress(dialog: android.app.Dialog?) = inputType(dialog, android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_URI)
    fun asNumber(dialog: android.app.Dialog?) = inputType(dialog, android.text.InputType.TYPE_CLASS_NUMBER)

    private fun firstField(v: View): android.widget.EditText? {
        if (v is android.widget.EditText) return v
        if (v is ViewGroup) for (i in 0 until v.childCount) firstField(v.getChildAt(i))?.let { return it }
        return null
    }

    /** Chips that wrap onto more lines. */
    fun flow(c: Context, views: List<View>, gap: Int = 8): View = FlowLayout(c, dp(c, gap)).apply { views.forEach { addView(it) } }

    /** Two or more buttons side by side, sharing the width and always the same height (even if one wraps). */
    fun row(c: Context, vararg views: View): LinearLayout = LinearLayout(c).apply {
        orientation = LinearLayout.HORIZONTAL
        setPadding(0, dp(c, 4), 0, dp(c, 4))
        views.forEachIndexed { i, v ->
            addView(v, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { if (i > 0) marginStart = dp(c, 8) })
        }
    }

    /** An icon on a coloured tile (task rows, tool tiles). */
    fun tile(c: Context, icon: Int, bg: Int, fg: Int, sizeDp: Int = 44): View = FrameLayout(c).apply {
        background = PlentyUi.rounded(c, bg, 14)
        addView(ImageView(c).apply {
            setImageResource(icon)
            imageTintList = ColorStateList.valueOf(fg)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, FrameLayout.LayoutParams(dp(c, sizeDp / 2), dp(c, sizeDp / 2), Gravity.CENTER))
        layoutParams = LinearLayout.LayoutParams(dp(c, sizeDp), dp(c, sizeDp))
    }

    /** Soft tints for tiles: green for care, warm for attention, blue-grey for rain and notes. */
    fun soft(c: Context, colour: Int) = PlentyTheme.mix(PlentyUi.cardColor(c), colour, if (PlentyTheme.isDark(c)) 0.28f else 0.16f)
    fun green(c: Context) = PlentyTheme.readableAccent(0xFF2D6A45.toInt(), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))
    fun warm(c: Context) = PlentyTheme.readableAccent(0xFF8A4A00.toInt(), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))
    fun cool(c: Context) = PlentyTheme.readableAccent(0xFF3C4C63.toInt(), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))
    fun danger(c: Context) = PlentyTheme.readableAccent(0xFF9A3412.toInt(), PlentyUi.cardColor(c), PlentyTheme.highContrast(c))

    /** A plant's photo (or a tinted tile with a sprout when it has none). */
    fun photo(c: Context, p: Plant?, sizeDp: Int, radiusDp: Int = 14, widthMatch: Boolean = false): View {
        val size = dp(c, sizeDp)
        val box = FrameLayout(c)
        box.layoutParams = LinearLayout.LayoutParams(if (widthMatch) ViewGroup.LayoutParams.MATCH_PARENT else size, size)
        box.background = PlentyUi.rounded(c, soft(c, 0xFF2D6A45.toInt()), radiusDp)
        box.clipToOutline = true
        val img = ImageView(c).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        box.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        img.setImageResource(R.drawable.pl_ic_plants)
        img.scaleType = ImageView.ScaleType.CENTER_INSIDE
        val pad = minOf(size / 4, dp(c, 28))
        img.setPadding(pad, pad, pad, pad)
        img.imageTintList = ColorStateList.valueOf(green(c))
        val name = p?.photo
        if (!name.isNullOrEmpty() && c is Activity) {
            ensureBackgroundThread {
                val b = PlantStore.get(c).thumb(name, sizeDp * 3)
                if (b != null) c.runOnUiThread { show(img, b) }
            }
        }
        return box
    }

    fun show(img: ImageView, b: Bitmap) {
        img.setPadding(0, 0, 0, 0)
        img.imageTintList = null
        img.scaleType = ImageView.ScaleType.CENTER_CROP
        img.setImageBitmap(b)
    }

    /** "Bohle Plains › Lounge" (or just the home). */
    fun where(c: Context, p: Plant, homes: List<Home>): String {
        val h = homes.firstOrNull { it.id == p.homeId } ?: return c.getString(R.string.pl_no_home)
        val s = h.spot(p.spotId)
        return if (s != null) h.name + " › " + s.name else h.name
    }

    /** "Sarah's" / "Family" for something shared, or null. */
    fun whose(c: Context, owner: String, share: String): String? = when {
        owner.isNotEmpty() -> c.getString(R.string.pl_whose, owner)
        share.startsWith("household") -> c.getString(R.string.pl_family)
        else -> null
    }

    fun lightName(c: Context, key: String?): String = c.getString(when (Light.of(key)) {
        Light.LOW -> R.string.pl_light_low
        Light.BRIGHT -> R.string.pl_light_bright
        Light.SUN -> R.string.pl_light_sun
        else -> R.string.pl_light_medium
    })

    fun climateName(c: Context, key: String?): String = c.getString(when (Climate.of(key)) {
        Climate.TROPICAL -> R.string.pl_climate_tropical
        Climate.SUBTROPICAL -> R.string.pl_climate_subtropical
        Climate.ARID -> R.string.pl_climate_arid
        Climate.COOL -> R.string.pl_climate_cool
        else -> R.string.pl_climate_temperate
    })

    fun empty(c: Context, text: String): View = PlentyUi.text(c, text, 0.95f).apply {
        alpha = 0.75f
        gravity = Gravity.CENTER
        setPadding(dp(c, 12), dp(c, 32), dp(c, 12), dp(c, 12))
    }

    fun note(c: Context, text: String): View = PlentyUi.text(c, text, 0.86f).apply {
        alpha = 0.82f
        setPadding(dp(c, 6), dp(c, 6), dp(c, 6), dp(c, 6))
    }

    /** A line of words with an icon, for cards ("Toxic to dogs and cats"). */
    fun iconLine(c: Context, icon: Int, text: CharSequence, colour: Int, bold: Boolean = false): LinearLayout = LinearLayout(c).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.TOP
        addView(ImageView(c).apply {
            setImageResource(icon)
            imageTintList = ColorStateList.valueOf(colour)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(c, 22), dp(c, 22)).apply { marginEnd = dp(c, 10); topMargin = dp(c, 1) })
        addView(PlentyUi.text(c, text, 0.95f, color = colour, bold = bold), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    }

    /** Words for "in 3 days", "today", "2 days late". */
    fun dueWords(c: Context, n: Int?): String = when {
        n == null -> c.getString(R.string.pl_due_off)
        n < 0 -> c.resources.getQuantityString(R.plurals.pl_days_late, -n, -n)
        n == 0 -> c.getString(R.string.pl_due_today)
        n == 1 -> c.getString(R.string.pl_due_tomorrow)
        else -> c.resources.getQuantityString(R.plurals.pl_due_in, n, n)
    }

    fun everyWords(c: Context, n: Int): String = if (n <= 0) c.getString(R.string.pl_due_off) else c.resources.getQuantityString(R.plurals.pl_every_days, n, n)
}

/** [Bits.button]'s view: keeps its icon and words together in the middle, however wide the button is. */
class PillButton(context: Context) : androidx.appcompat.widget.AppCompatTextView(context) {
    private val edge = PlentyUi.dp(context, 16)

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        val icon = compoundDrawablesRelative[0] ?: return
        val l = layout ?: return
        var words = 0f
        for (i in 0 until l.lineCount) words = maxOf(words, l.getLineWidth(i))
        val content = icon.bounds.width() + compoundDrawablePadding + kotlin.math.ceil(words).toInt()
        val side = maxOf(edge, (width - content) / 2)
        if (side != paddingStart) post { setPaddingRelative(side, paddingTop, side, paddingBottom) }
    }

    override fun setText(text: CharSequence?, type: BufferType?) {
        // new words: measure again from the usual padding
        if (compoundDrawablesRelative.getOrNull(0) != null) setPaddingRelative(edge, paddingTop, edge, paddingBottom)
        super.setText(text, type)
    }
}

/** Lays children out in rows, wrapping to the next line when a row is full (chips). */
class FlowLayout(context: Context, private val gap: Int) : ViewGroup(context) {
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val maxW = MeasureSpec.getSize(widthMeasureSpec) - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            measureChild(ch, MeasureSpec.makeMeasureSpec(maxW, MeasureSpec.AT_MOST), heightMeasureSpec)
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), y + rowH + paddingTop + paddingBottom)
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val maxW = r - l - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        val rtl = layoutDirection == LAYOUT_DIRECTION_RTL
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            val left = if (rtl) r - l - paddingRight - x - ch.measuredWidth else paddingLeft + x
            ch.layout(left, paddingTop + y, left + ch.measuredWidth, paddingTop + y + ch.measuredHeight)
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
    }
}

/** Wide screens (tablets, phones sideways): tiles side by side and text no wider than it can be read. */
object Wide {
    fun widthDp(c: Context) = c.resources.configuration.screenWidthDp
    fun columns(c: Context, tileDp: Int = 340, most: Int = 3): Int = ((widthDp(c) - 24) / tileDp).coerceIn(1, most)
    fun <T : View> tile(v: T): T = v.apply { setTag(R.id.pl_tile, true) }
    fun isTile(v: View) = v.getTag(R.id.pl_tile) == true

    fun centred(child: View, maxDp: Int): View = Centred(child.context, maxDp).apply {
        addView(child, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    private class Centred(c: Context, private val maxDp: Int) : FrameLayout(c) {
        override fun onMeasure(widthSpec: Int, heightSpec: Int) {
            val width = MeasureSpec.getSize(widthSpec)
            val max = PlentyUi.dp(context, maxDp)
            if (MeasureSpec.getMode(widthSpec) == MeasureSpec.UNSPECIFIED || width <= max || childCount == 0) {
                super.onMeasure(widthSpec, heightSpec)
                return
            }
            val child = getChildAt(0)
            child.measure(MeasureSpec.makeMeasureSpec(max, MeasureSpec.EXACTLY), getChildMeasureSpec(heightSpec, 0, child.layoutParams.height))
            val h = when (MeasureSpec.getMode(heightSpec)) {
                MeasureSpec.EXACTLY -> MeasureSpec.getSize(heightSpec)
                MeasureSpec.AT_MOST -> minOf(child.measuredHeight, MeasureSpec.getSize(heightSpec))
                else -> child.measuredHeight
            }
            setMeasuredDimension(width, maxOf(h, suggestedMinimumHeight))
        }

        override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
            if (childCount == 0) return
            val child = getChildAt(0)
            val x = ((right - left) - child.measuredWidth) / 2
            child.layout(x, 0, x + child.measuredWidth, child.measuredHeight)
        }
    }
}

/** A list of ready-made views (cards, labels), for screens drawn as a column of pieces. */
class ViewsAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
    private var views = listOf<View>()

    @SuppressLint("NotifyDataSetChanged")
    fun submit(list: List<View>) {
        views = list
        notifyDataSetChanged()
    }

    fun isTile(position: Int) = views.getOrNull(position)?.let { Wide.isTile(it) } == true

    override fun getItemCount() = views.size
    override fun getItemViewType(position: Int) = position
    override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
        val holder = FrameLayout(parent.context).apply { layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT) }
        return object : RecyclerView.ViewHolder(holder) {}
    }

    override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
        val box = holder.itemView as FrameLayout
        box.removeAllViews()
        val v = views[position]
        (v.parent as? ViewGroup)?.removeView(v)
        val gap = if (Wide.isTile(v) && Wide.columns(box.context) > 1) Bits.dp(box.context, 4) else 0
        box.setPadding(gap, 0, gap, 0)
        box.addView(v)
    }
}
