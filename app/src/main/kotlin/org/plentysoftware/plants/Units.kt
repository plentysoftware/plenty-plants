package org.plentysoftware.plants

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import kotlin.math.roundToInt

/**
 * Units as Settings › Format says (every Plenty app the same): °C or °F, millimetres or inches of rain, lux or
 * foot-candles of light. Plants keeps everything in metric; this only changes what's shown.
 */
object Units {
    /** A temperature in °C, as the number to show (°C or °F). */
    fun deg(c: Context, celsius: Double): Int = deg(celsius, PlentyRegion.fahrenheit(c))

    fun deg(celsius: Double, fahrenheit: Boolean): Int = if (fahrenheit) (celsius * 9.0 / 5.0 + 32.0).roundToInt() else celsius.roundToInt()

    /** Rain in mm, in words ("6 mm" or "0.2 in"). */
    fun rain(c: Context, mm: Double): String = if (PlentyRegion.metric(c)) c.getString(R.string.pl_rain_mm, mm.roundToInt())
    else c.getString(R.string.pl_rain_in, inches(mm))

    fun inches(mm: Double): String = String.format(java.util.Locale.US, "%.1f", mm / 25.4)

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
