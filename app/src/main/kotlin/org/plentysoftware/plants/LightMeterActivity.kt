package org.plentysoftware.plants

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Bundle
import android.os.SystemClock
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import kotlin.math.ln
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * The light meter: the phone's light sensor (the one that dims the screen, by the front camera), live, with what that
 * means for plants. Measure takes 20 seconds of readings and keeps the average, which can be saved to a spot so its
 * plants are checked against it. A guide, not a lab meter: phones differ by a fair bit.
 */
class LightMeterActivity : PlantsBaseActivity(), SensorEventListener {
    private val store by lazy { PlantStore.get(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private lateinit var big: TextView
    private lateinit var band: TextView
    private lateinit var bandInfo: TextView
    private lateinit var meter: Meter
    private lateinit var chart: Chart
    private lateinit var measureButton: TextView
    private lateinit var result: LinearLayout
    private var sensors: SensorManager? = null
    private var sensor: Sensor? = null
    private var lux = 0f
    private var measuring = false
    private var measureStart = 0L
    private val samples = ArrayList<Float>()
    private var average = 0
    private var homeId = ""
    private var spotId = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        homeId = intent.getStringExtra(EXTRA_HOME).orEmpty()
        spotId = intent.getStringExtra(EXTRA_SPOT).orEmpty()
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.pl_tool_light))
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 12), Bits.dp(context, 32))
        }
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)); Bits.clearNavBar(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        sensors = getSystemService(SensorManager::class.java)
        sensor = sensors?.getDefaultSensor(Sensor.TYPE_LIGHT)
        build()
    }

    override fun onResume() {
        super.onResume()
        paint(top)
        sensor?.let { sensors?.registerListener(this, it, SensorManager.SENSOR_DELAY_UI) }
        handler.removeCallbacks(ticker)
        handler.post(ticker)
    }

    override fun onPause() {
        super.onPause()
        sensors?.unregisterListener(this)
        handler.removeCallbacks(ticker)
        if (measuring) {
            measuring = false
            measureButton.text = getString(R.string.pl_measure)
            hideMeasuringNote()
        }
    }

    private fun spotName(): String? {
        val h = store.home(homeId) ?: return null
        val s = h.spot(spotId) ?: return null
        return s.name + " · " + h.name
    }

    private fun build() {
        col.removeAllViews()
        if (sensor == null) {
            col.addView(Bits.card(this, vertical = true) {
                addView(Bits.iconLine(context, R.drawable.pl_ic_sun, getString(R.string.pl_no_light_sensor), Bits.warm(context), bold = true))
                addView(PlentyUi.text(context, getString(R.string.pl_no_light_sensor_info), 0.92f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            })
            guide()
            return
        }
        spotName()?.let { col.addView(Bits.note(this, getString(R.string.pl_measuring_for, it))) }
        col.addView(Bits.card(this, vertical = true) {
            gravity = Gravity.CENTER_HORIZONTAL
            big = PlentyUi.text(context, "–", 3f, bold = true).apply { gravity = Gravity.CENTER }
            addView(big, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            band = PlentyUi.text(context, "", 1.15f, bold = true).apply { gravity = Gravity.CENTER }
            addView(band, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            meter = Meter(context).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
            addView(meter, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 44)).apply { topMargin = Bits.dp(context, 12) })
            bandInfo = PlentyUi.text(context, "", 0.9f).apply { gravity = Gravity.CENTER; setPadding(0, Bits.dp(context, 10), 0, 0) }
            addView(bandInfo, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        })
        col.addView(Bits.note(this, getString(R.string.pl_light_how)))
        chart = Chart(this).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        col.addView(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, getString(R.string.pl_light_graph), 0.85f, bold = true).apply { alpha = 0.85f })
            addView(chart, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Bits.dp(context, 88)).apply { topMargin = Bits.dp(context, 8) })
        })
        measureButton = Bits.button(this, getString(R.string.pl_measure), true, R.drawable.pl_ic_sun) { toggleMeasure() }
        col.addView(Bits.row(this, measureButton))
        result = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        col.addView(result)
        guide()
        show()
    }

    private fun guide() {
        col.addView(Bits.label(this, getString(R.string.pl_light_guide)))
        col.addView(Bits.card(this, vertical = true) {
            for (l in Light.entries) {
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(0, Bits.dp(context, 6), 0, Bits.dp(context, 6))
                    addView(PlentyUi.text(context, Bits.lightName(context, l.key) + "  ·  " + range(l), 0.95f, bold = true))
                    addView(PlentyUi.text(context, getString(when (l) {
                        Light.LOW -> R.string.pl_light_low_info
                        Light.MEDIUM -> R.string.pl_light_medium_info
                        Light.BRIGHT -> R.string.pl_light_bright_info
                        Light.SUN -> R.string.pl_light_sun_info
                    }), 0.86f).apply { alpha = 0.85f })
                })
            }
        })
    }

    private fun fc() = Units.footCandles(this)
    private fun units(v: Float) = if (fc()) getString(R.string.pl_fc_value, (v / 10.764f).roundToInt()) else getString(R.string.pl_lux_value, v.roundToInt())
    private fun range(l: Light) = if (l == Light.SUN) "${units(l.minLux.toFloat())}+" else units(l.minLux.toFloat()) + " – " + units(l.maxLux.toFloat())

    override fun onSensorChanged(event: SensorEvent) {
        lux = event.values.firstOrNull() ?: return
        if (measuring) samples.add(lux)
        chart.add(lux)
        show()
    }

    /**
     * Light sensors only report when the light changes, so in steady light there may be no new reading for a while:
     * every half second the current reading counts as a sample, the countdown moves on, and the graph keeps going.
     */
    private val ticker = object : Runnable {
        override fun run() {
            if (sensor == null) return
            chart.add(lux)
            if (measuring) {
                samples.add(lux)
                val left = 20 - ((SystemClock.elapsedRealtime() - measureStart) / 1000).toInt()
                if (left <= 0) finishMeasure() else measureButton.text = getString(R.string.pl_measuring_left, left)
            }
            handler.postDelayed(this, 500)
        }
    }
    private val handler = android.os.Handler(android.os.Looper.getMainLooper())

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {}

    private fun show() {
        if (!::big.isInitialized) return
        val l = Light.ofLux(lux.toInt())
        big.text = units(lux)
        band.text = Bits.lightName(this, l.key)
        band.setTextColor(PlentyTheme.readableAccent(0xFF8A5A00.toInt(), PlentyUi.cardColor(this), PlentyTheme.highContrast(this)))
        bandInfo.text = getString(when (l) {
            Light.LOW -> R.string.pl_light_low_suits
            Light.MEDIUM -> R.string.pl_light_medium_suits
            Light.BRIGHT -> R.string.pl_light_bright_suits
            Light.SUN -> R.string.pl_light_sun_suits
        })
        meter.lux = lux
        meter.invalidate()
        big.contentDescription = units(lux) + ", " + band.text
    }

    private fun toggleMeasure() {
        if (measuring) {
            measuring = false
            measureButton.text = getString(R.string.pl_measure)
            result.removeAllViews()
            hideMeasuringNote()
            return
        }
        samples.clear()
        measuring = true
        measureStart = SystemClock.elapsedRealtime()
        measureButton.text = getString(R.string.pl_measuring_left, 20)
        result.removeAllViews()
        // what's happening, at the top where it's seen (and said by a screen reader): not only the button's countdown
        measuringNote?.let { col.removeView(it) }
        val note = Bits.note(this, getString(R.string.pl_measuring_hold))
        measuringNote = note
        col.addView(note, 0)
        note.announceForAccessibility(getString(R.string.pl_measuring_hold))
    }

    private var measuringNote: View? = null

    private fun hideMeasuringNote() {
        measuringNote?.let { col.removeView(it) }
        measuringNote = null
    }

    private fun finishMeasure() {
        hideMeasuringNote()
        measuring = false
        measureButton.text = getString(R.string.pl_measure_again)
        if (samples.isEmpty()) return
        // a hand passing over the sensor shouldn't drag it down: the middle of the readings
        val sorted = samples.sorted()
        val mid = sorted.subList(sorted.size / 5, max(sorted.size / 5 + 1, sorted.size * 4 / 5))
        average = mid.average().roundToInt()
        val l = Light.ofLux(average)
        result.removeAllViews()
        result.addView(Bits.card(this, vertical = true) {
            addView(Bits.iconLine(context, R.drawable.pl_ic_sun, getString(R.string.pl_measured, units(average.toFloat()), Bits.lightName(context, l.key)), Bits.warm(context), bold = true))
            // which of your plants would like it here
            val homes = store.homes()
            val fits = store.all().filter { it.isGrowing && it.lightNeed.isNotEmpty() }
            val happy = fits.filter { Light.of(it.lightNeed) == l }.map { it.name }
            if (happy.isNotEmpty()) addView(PlentyUi.text(context, getString(R.string.pl_measured_suits, happy.take(6).joinToString(", ")), 0.9f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            val here = store.home(homeId)?.spot(spotId)
            if (here != null) {
                val there = store.all().filter { it.homeId == homeId && it.spotId == spotId && it.lightNeed.isNotEmpty() && Light.of(it.lightNeed) != l }
                if (there.isNotEmpty()) addView(PlentyUi.text(context, getString(R.string.pl_measured_wrong, there.joinToString(", ") { it.name }), 0.9f, color = Bits.danger(context)).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            }
            if (homes.isNotEmpty() || here != null) addView(Bits.button(context, getString(if (here != null) R.string.pl_save_to_spot_named else R.string.pl_save_to_spot, here?.name.orEmpty()), true, R.drawable.pl_ic_pot) { save() }.apply {
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 10) }
            })
        })
    }

    private fun save() {
        val doSave = { hId: String, sId: String ->
            val h = store.home(hId)
            val s = h?.spot(sId)
            if (h != null && s != null) {
                store.saveHome(h.copy(spots = h.spots.map { if (it.id == sId) it.copy(lux = average, luxAt = System.currentTimeMillis(), light = Light.ofLux(average).key) else it }))
                PlantsSync.soon(this)
                toast(getString(R.string.pl_saved_to, s.name))
                homeId = hId; spotId = sId
            }
        }
        if (store.home(homeId)?.spot(spotId) != null) doSave(homeId, spotId)
        else PlacePicker.pick(this, homeId, spotId) { h, s -> doSave(h, s) }
    }

    /** A bar from dark to full sun (log scale), with the bands marked and where the light is now. */
    private inner class Meter(c: Context) : View(c) {
        var lux = 0f
        private val p = Paint(Paint.ANTI_ALIAS_FLAG)
        private fun pos(v: Float, w: Float) = (ln(max(v, 10f) / 10f) / ln(120000f / 10f) * w).coerceIn(0f, w)

        override fun onDraw(canvas: Canvas) {
            val h = height.toFloat()
            // room for the knob at both ends (it was cut in half at 0 lux)
            val knob = h * 0.22f
            canvas.save()
            canvas.translate(knob, 0f)
            val w = width.toFloat() - 2 * knob
            val r = Bits.dp(context, 8).toFloat()
            val track = PlentyTheme.mix(PlentyUi.cardColor(context), getProperTextColor(), 0.12f)
            val sun = 0xFFE8B23A.toInt()
            p.style = Paint.Style.FILL
            p.color = track
            canvas.drawRoundRect(0f, h * 0.3f, w, h * 0.7f, r, r, p)
            p.color = sun
            canvas.drawRoundRect(0f, h * 0.3f, pos(lux, w).coerceAtLeast(r * 2), h * 0.7f, r, r, p)
            p.color = PlentyTheme.mix(PlentyUi.cardColor(context), getProperTextColor(), 0.45f)
            for (l in Light.entries.drop(1)) {
                val x = pos(l.minLux.toFloat(), w)
                canvas.drawRect(x - 1.5f, h * 0.18f, x + 1.5f, h * 0.82f, p)
            }
            p.color = getProperTextColor()
            canvas.drawCircle(pos(lux, w), h / 2, h * 0.22f, p)
            p.color = sun
            canvas.drawCircle(pos(lux, w), h / 2, h * 0.14f, p)
            canvas.restore()
        }
    }

    /** The last minute or so of readings. */
    private inner class Chart(c: Context) : View(c) {
        private val values = ArrayDeque<Float>()
        private val p = Paint(Paint.ANTI_ALIAS_FLAG)
        private val path = Path()
        private var lastAdd = 0L

        fun add(v: Float) {
            val now = SystemClock.elapsedRealtime()
            if (now - lastAdd < 250) return
            lastAdd = now
            values.addLast(v)
            while (values.size > 240) values.removeFirst()
            invalidate()
        }

        override fun onDraw(canvas: Canvas) {
            if (values.size < 2) return
            val w = width.toFloat()
            val h = height.toFloat()
            val top = max(values.max() * 1.15f, 100f)
            val step = w / 239f
            val off = w - (values.size - 1) * step
            path.reset()
            values.forEachIndexed { i, v ->
                val x = off + i * step
                val y = h - v / top * h
                if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
            }
            p.style = Paint.Style.STROKE
            p.strokeWidth = Bits.dp(context, 2).toFloat()
            p.strokeJoin = Paint.Join.ROUND
            p.color = 0xFFE8B23A.toInt()
            canvas.drawPath(path, p)
            path.lineTo(off + (values.size - 1) * step, h)
            path.lineTo(off, h)
            path.close()
            p.style = Paint.Style.FILL
            p.color = 0x33E8B23A
            canvas.drawPath(path, p)
        }
    }

    companion object {
        const val EXTRA_HOME = "home"
        const val EXTRA_SPOT = "spot"
    }
}
