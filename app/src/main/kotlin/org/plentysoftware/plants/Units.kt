package org.plentysoftware.plants

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import kotlin.math.roundToInt

/**
 * Units as Settings › Format says (every Plenty app the same): °C or °F, millimetres or inches of rain, lux or
 * foot-candles of light, pots in cm or inches, water in ml or fluid ounces. Plants keeps everything in metric; this only changes what's shown.
 */
object Units {
    /** A temperature in °C, as the number to show (°C or °F). */
    fun deg(c: Context, celsius: Double): Int = deg(celsius, PlentyRegion.fahrenheit(c))

    fun deg(celsius: Double, fahrenheit: Boolean): Int = if (fahrenheit) (celsius * 9.0 / 5.0 + 32.0).roundToInt() else celsius.roundToInt()

    /** Rain in mm, in words ("6 mm" or "0.2 in"). */
    fun rain(c: Context, mm: Double): String = if (PlentyRegion.metric(c)) c.getString(R.string.pl_rain_mm, mm.roundToInt())
    else c.getString(R.string.pl_rain_in, inches(mm))

    fun inches(mm: Double): String = String.format(java.util.Locale.US, "%.1f", mm / 25.4)

    /** A pot's width (kept in cm) as the number to show: cm, or whole inches when Format isn't metric. */
    fun potNumber(cm: Int, metric: Boolean): Int = if (metric) cm else (cm / 2.54).roundToInt().coerceAtLeast(1)

    /** A pot width someone typed (cm, or inches when Format isn't metric), in cm as Plants keeps it. */
    fun potCm(typed: Int, metric: Boolean): Int = if (metric) typed else (typed * 2.54).roundToInt()

    /** A pot's width in words ("18 cm" or "7 in"). */
    fun pot(c: Context, cm: Int): String = PlentyRegion.metric(c).let { m ->
        c.getString(if (m) R.string.pl_cm else R.string.pl_pot_in, potNumber(cm, m).toString())
    }

    /** Water for one watering (kept in ml) as the number to show: ml, or US fluid ounces when Format isn't metric. */
    fun waterNumber(ml: Int, metric: Boolean): Int = if (metric) ml else (ml / 29.5735).roundToInt().coerceAtLeast(1)

    /** "About 250 ml each time" or "About 8 fl oz each time". */
    fun water(c: Context, ml: Int): String = PlentyRegion.metric(c).let { m ->
        c.getString(if (m) R.string.pl_water_amount else R.string.pl_water_amount_oz, waterNumber(ml, m).toString())
    }

    /** A date as Settings › Format writes dates. */
    fun date(c: Context, ms: Long): String = try {
        java.text.SimpleDateFormat(PlentyRegion.dateFormat(c), java.util.Locale.getDefault()).format(java.util.Date(ms))
    } catch (_: Exception) {
        java.text.DateFormat.getDateInstance(java.text.DateFormat.MEDIUM).format(java.util.Date(ms))
    }

    /** A time of day, 12- or 24-hour as Settings › Format says. */
    fun time(c: Context, ms: Long): String =
        java.text.SimpleDateFormat(if (PlentyRegion.use24Hour(c)) "HH:mm" else "h:mm a", java.util.Locale.getDefault()).format(java.util.Date(ms))

    /** Light in foot-candles (imperial) rather than lux. */
    fun footCandles(c: Context) = !PlentyRegion.metric(c)
}
