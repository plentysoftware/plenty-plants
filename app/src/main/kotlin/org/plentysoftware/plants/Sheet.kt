package org.plentysoftware.plants

import android.app.Activity
import android.content.res.ColorStateList
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.appcompat.app.AlertDialog
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import org.fossify.commons.extensions.getProperTextColor
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty

/**
 * Menus and pickers in the same look as a Settings page: a list of rows (an optional icon, the name, what it's set
 * to underneath), a tick on the one that's picked, and Cancel. Used instead of a column of big filled buttons, which
 * read as "do this now" rather than "pick one", and instead of Android's dark pop-up menus.
 */
object Sheet {
    class Item(
        val label: String,
        val value: String? = null,
        val icon: Int? = null,
        val danger: Boolean = false,
        val picked: Boolean = false,
        val onPick: () -> Unit,
    )

    /** [choices] as rows; [picked] is the index of the one that's set now (it gets a tick), or -1. */
    fun choose(a: Activity, title: String, message: String?, choices: List<PlentyChoice>, picked: Int = -1): AlertDialog? =
        list(a, title, message, choices.mapIndexed { i, c -> Item(c.label, c.info, danger = c.danger, picked = i == picked, onPick = c.onPick) })

    fun list(a: Activity, title: String, message: String?, items: List<Item>): AlertDialog? {
        if (a.isFinishing || a.isDestroyed) return null
        val text = a.getProperTextColor()
        val card = PlentyUi.cardColor(a)
        val hc = PlentyTheme.highContrast(a)
        val accent = PlentyTheme.readableAccent(PlentyTheme.buttonColor(a), card, hc)
        val danger = PlentyTheme.readableAccent(0xFFC62828.toInt(), card, hc)
        val dp = { v: Int -> PlentyUi.dp(a, v) }
        var dialog: AlertDialog? = null
        val box = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(4), 0, dp(4))
        }
        if (!message.isNullOrEmpty()) box.addView(PlentyUi.text(a, message, 0.9f).apply {
            alpha = 0.85f
            setPadding(dp(24), 0, dp(24), dp(10))
        })
        items.forEachIndexed { i, it ->
            if (i > 0) box.addView(View(a).apply {
                setBackgroundColor(PlentyTheme.mix(text, card, 0.9f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1)).apply {
                    marginStart = dp(if (it.icon != null) 72 else 24)
                    marginEnd = dp(24)
                }
            })
            box.addView(row(a, it, if (it.danger) danger else text, accent) {
                dialog?.dismiss()
                it.onPick()
            })
        }
        dialog = AlertDialog.Builder(a).setTitle(title).setView(ScrollView(a).apply { addView(box) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
        return dialog
    }

    private fun row(a: Activity, item: Item, ink: Int, accent: Int, onClick: () -> Unit): View = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = Bits.dp(a, if (PlentyTheme.bigTouch(a)) 64 else 56)
        setPadding(Bits.dp(a, 24), Bits.dp(a, 8), Bits.dp(a, 20), Bits.dp(a, 8))
        item.icon?.let { icon ->
            addView(Bits.tile(a, icon, Bits.soft(a, accent), accent, 36), LinearLayout.LayoutParams(Bits.dp(a, 36), Bits.dp(a, 36)).apply { marginEnd = Bits.dp(a, 12) })
        }
        addView(LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            addView(PlentyUi.text(a, item.label, 1f, color = ink, bold = item.picked || item.danger))
            if (!item.value.isNullOrEmpty()) addView(PlentyUi.text(a, item.value, 0.85f, color = a.getProperTextColor()).apply {
                alpha = 0.75f
                setPadding(0, Bits.dp(a, 2), 0, 0)
            })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (item.picked) addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_check_vector)
            imageTintList = ColorStateList.valueOf(accent)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(Bits.dp(a, 24), Bits.dp(a, 24)).apply { marginStart = Bits.dp(a, 12) })
        contentDescription = listOfNotNull(item.label, item.value).joinToString(". ")
        ViewCompat.setAccessibilityDelegate(this, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = android.widget.Button::class.java.name
                if (item.picked) info.stateDescription = a.getString(R.string.pl_selected)
            }
        })
        Bits.clickable(this) { onClick() }
    }
}
