package org.plentysoftware.plants

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.text.Editable
import android.text.TextWatcher
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi

/** Add a plant by its name: pick it from the care library (its schedule and safety come with it), or add any name. */
class AddPlantActivity : PlantsBaseActivity() {
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private lateinit var field: EditText
    private var wishlist = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        wishlist = intent.getBooleanExtra(EXTRA_WISHLIST, false)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(if (wishlist) R.string.pl_add_wishlist else R.string.pl_add_by_name))
        root.addView(top)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        field = EditText(this).apply {
            hint = getString(R.string.pl_plant_name_search)
            contentDescription = hint
            isSingleLine = true
            imeOptions = EditorInfo.IME_ACTION_DONE
            setTextColor(getProperTextColor())
            setHintTextColor(PlentyTheme.mix(getProperTextColor(), getProperBackgroundColor(), 0.4f))
            minHeight = Bits.dp(context, 52)
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 16, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.7f))
            setPadding(Bits.dp(context, 16), 0, Bits.dp(context, 16), 0)
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                override fun afterTextChanged(s: Editable?) = draw()
            })
        }
        box.addView(field)
        col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        box.addView(col)
        root.addView(ScrollView(this).apply { addView(Wide.centred(box, 720)) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        draw()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
    }

    private fun draw() {
        col.removeAllViews()
        val q = field.text.toString().trim()
        if (q.isNotEmpty()) col.addView(Bits.card(this) {
            addView(Bits.tile(context, org.fossify.commons.R.drawable.ic_plus_vector, Bits.soft(context, PlentyTheme.buttonColor(context)), Bits.accentText(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, getString(R.string.pl_add_as_typed, q), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_add_as_typed_info), 0.85f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            Bits.clickable(this) { create(this@AddPlantActivity, q, "", "", Library.find(this@AddPlantActivity, "", q), null, wishlist) }
        })
        val found = Library.search(this, q)
        col.addView(Bits.label(this, if (q.isEmpty()) getString(R.string.pl_care_library) else getString(R.string.pl_in_library)))
        if (found.isEmpty()) col.addView(Bits.note(this, getString(R.string.pl_library_no_match)))
        for (e in found) col.addView(Bits.card(this) {
            addView(Bits.tile(context, R.drawable.pl_ic_plants, Bits.soft(context, 0xFF2D6A45.toInt()), Bits.green(context)))
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(Bits.dp(context, 12), 0, 0, 0)
                addView(PlentyUi.text(context, e.name, 1f, bold = true))
                addView(PlentyUi.text(context, e.sci + (if (e.aka.isNotEmpty()) " · " + e.aka.joinToString(", ") else ""), 0.82f).apply { alpha = 0.8f })
                if (e.isToxic) addView(PlentyUi.text(context, getString(R.string.pl_toxic_badge), 0.78f, color = Bits.danger(context), bold = true))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            contentDescription = e.name + ", " + e.sci
            Bits.clickable(this) { create(this@AddPlantActivity, e.name, e.sci, "", e, null, wishlist) }
        })
    }

    companion object {
        const val EXTRA_WISHLIST = "wishlist"

        /**
         * Makes a new plant (asking where it lives first, unless it's for the wishlist), with its care from the
         * library entry, and opens it. Its schedule starts today.
         */
        fun create(a: Activity, name: String, scientific: String, family: String, entry: Library.Entry?, photo: java.io.File?, wishlist: Boolean, scanId: String = "", done: (() -> Unit)? = null) {
            fun make(homeId: String, spotId: String) {
                ensureBackgroundThread {
                    val store = PlantStore.get(a)
                    val now = System.currentTimeMillis()
                    val photoName = photo?.let { store.savePhoto(it) }
                    var p = Plant(name = name, scientific = scientific, family = family, homeId = homeId, spotId = spotId,
                        status = if (wishlist) Plant.WISHLIST else Plant.GROWING,
                        every = mapOf(Task.WATER.key to 7), last = Task.entries.associate { it.key to now },
                        photos = listOfNotNull(photoName), share = PlantsPrefs(a).whoSees,
                        log = listOf(LogEntry(kind = if (scanId.isNotEmpty()) LogEntry.IDENTIFY else LogEntry.ADDED, by = PlantsSync.myName(a), photo = photoName.orEmpty())))
                    if (entry != null) p = Library.applyTo(p, entry)
                    store.save(p, touch = false)
                    if (scanId.isNotEmpty()) store.scans().firstOrNull { it.id == scanId }?.let { s -> store.deleteScan(s.id); store.addScan(s.copy(plantId = p.id)) }
                    PlantsSync.soon(a)
                    a.runOnUiThread {
                        a.startActivity(Intent(a, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id))
                        done?.invoke()
                        if (a is AddPlantActivity) a.finish()
                    }
                }
            }
            if (wishlist) make(PlantsPrefs(a).home, "") else PlacePicker.pick(a, PlantsPrefs(a).home, "") { h, s -> make(h, s) }
        }
    }
}
