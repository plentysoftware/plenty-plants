package org.plentysoftware.plants

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.SendOnce
import java.io.File

/**
 * Pot labels: a QR code with the plant's name, printed as an A4 sheet (a PDF) and stuck on the pot. Scanning one with
 * Scan a pot label opens that plant, on this phone or on anyone's in the household who has it.
 */
object Labels {
    private const val SCHEME = "plentyplants:plant"

    /** What a label's QR code holds: this phone's id and the plant's id on Plenty Connect (so other phones find it). */
    fun content(c: Context, p: Plant): String {
        val prefix = Connect.client(c).prefix
        val r = p.remote.ifEmpty { if (prefix != null) prefix + p.id else "" }
        return "$SCHEME?id=" + Uri.encode(p.id) + if (r.isNotEmpty()) "&r=" + Uri.encode(r) else ""
    }

    /** The plant a scanned label is for, or null. */
    fun find(c: Context, text: String): Plant? {
        if (!text.startsWith(SCHEME)) return null
        val uri = Uri.parse(text.replaceFirst(SCHEME, "plentyplants://plant"))
        val id = uri.getQueryParameter("id").orEmpty()
        val r = uri.getQueryParameter("r").orEmpty()
        val store = PlantStore.get(c)
        val prefix = Connect.client(c).prefix
        return store.get(id)
            ?: store.all().firstOrNull { r.isNotEmpty() && it.remote == r }
            ?: if (prefix != null && r.startsWith(prefix)) store.get(r.removePrefix(prefix)) else null
    }

    /** Makes a sheet of labels for [plants] (A4, 3 across) and shares it, to print or save. */
    fun share(a: Activity, plants: List<Plant>) {
        if (plants.isEmpty()) return
        Toast.makeText(a, R.string.pl_labels_making, Toast.LENGTH_SHORT).show()
        ensureBackgroundThread {
            val file = try {
                sheet(a, plants)
            } catch (_: Exception) {
                null
            }
            a.runOnUiThread {
                if (file == null) {
                    Toast.makeText(a, R.string.pl_labels_failed, Toast.LENGTH_LONG).show()
                    return@runOnUiThread
                }
                val uri = FileProvider.getUriForFile(a, a.packageName + ".provider", file)
                val send = Intent(Intent.ACTION_SEND).setType("application/pdf").putExtra(Intent.EXTRA_STREAM, uri)
                    .putExtra(Intent.EXTRA_SUBJECT, a.getString(R.string.pl_labels_title)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                a.startActivity(Intent.createChooser(send, a.getString(R.string.pl_labels_title)))
            }
        }
    }

    private fun sheet(c: Context, plants: List<Plant>): File {
        // A4 in points; 3 x 5 labels a page
        val w = 595
        val h = 842
        val cols = 3
        val rows = 5
        val margin = 28f
        val cw = (w - margin * 2) / cols
        val ch = (h - margin * 2) / rows
        val doc = PdfDocument()
        val name = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.BLACK; textSize = 12f; typeface = Typeface.DEFAULT_BOLD; textAlign = Paint.Align.CENTER }
        val small = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.DKGRAY; textSize = 9f; typeface = Typeface.create(Typeface.DEFAULT, Typeface.ITALIC); textAlign = Paint.Align.CENTER }
        val line = Paint().apply { color = Color.LTGRAY; style = Paint.Style.STROKE; strokeWidth = 0.5f; pathEffect = android.graphics.DashPathEffect(floatArrayOf(3f, 3f), 0f) }
        plants.chunked(cols * rows).forEachIndexed { pageNo, page ->
            val pg = doc.startPage(PdfDocument.PageInfo.Builder(w, h, pageNo + 1).create())
            val cv: Canvas = pg.canvas
            page.forEachIndexed { i, p ->
                val x = margin + (i % cols) * cw
                val y = margin + (i / cols) * ch
                cv.drawRect(x + 4, y + 4, x + cw - 4, y + ch - 4, line)
                val size = (ch - 50).toInt().coerceAtMost((cw - 20).toInt())
                val qr: Bitmap? = SendOnce.qr(content(c, p), size * 2)
                if (qr != null) cv.drawBitmap(qr, null, android.graphics.RectF(x + (cw - size) / 2, y + 10, x + (cw + size) / 2, y + 10 + size), null)
                cv.drawText(fit(p.name, name, cw - 16), x + cw / 2, y + size + 26, name)
                if (p.scientific.isNotEmpty()) cv.drawText(fit(p.scientific, small, cw - 16), x + cw / 2, y + size + 39, small)
            }
            doc.finishPage(pg)
        }
        val dir = File(c.cacheDir, "labels").apply { mkdirs() }
        dir.listFiles()?.forEach { it.delete() }
        val f = File(dir, "plant-labels.pdf")
        f.outputStream().use { doc.writeTo(it) }
        doc.close()
        return f
    }

    private fun fit(s: String, p: Paint, max: Float): String {
        if (p.measureText(s) <= max) return s
        var t = s
        while (t.length > 1 && p.measureText("$t…") > max) t = t.dropLast(1)
        return "$t…"
    }
}

/** Scan a pot label: the camera (asked for only now), then that plant. */
class LabelScan : AppCompatActivity() {
    private val scan = registerForActivityResult(ScanContract()) { result ->
        val text = result.contents
        if (text != null) {
            val p = Labels.find(this, text)
            if (p != null) startActivity(Intent(this, PlantActivity::class.java).putExtra(PlantActivity.EXTRA_ID, p.id))
            else Toast.makeText(this, if (text.startsWith("plentyplants:")) R.string.pl_label_not_here else R.string.pl_label_not_plants, Toast.LENGTH_LONG).show()
        }
        finish()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) scan.launch(
            ScanOptions().setDesiredBarcodeFormats(ScanOptions.QR_CODE).setPrompt(getString(R.string.pl_scan_label_prompt))
                .setBeepEnabled(false).setOrientationLocked(false)
        )
    }

    companion object {
        fun start(a: Activity) = a.startActivity(Intent(a, LabelScan::class.java))
    }
}
