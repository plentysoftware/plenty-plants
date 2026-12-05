package org.plentysoftware.plants

import android.content.Intent
import android.net.Uri
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.FileProvider
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.util.UUID

/**
 * Taking a photo (with the phone's camera app) or picking one (Android's photo picker: the app sees only the photos
 * you pick, and needs no permission for either). Every photo is copied into the app's cache, turned upright and made
 * no bigger than 1600 px before anything else sees it. Create it as a field of the screen (it registers for results).
 */
class Photos(private val activity: AppCompatActivity, private val got: (List<File>) -> Unit) {
    private var pending: File? = null

    private val camera = activity.registerForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        val f = pending
        pending = null
        if (ok && f != null && f.length() > 0) prepare(listOf(f)) else f?.delete()
    }

    private val picker = activity.registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(5)) { uris ->
        if (uris.isNotEmpty()) copyIn(uris)
    }

    private val pickerOne = activity.registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri != null) copyIn(listOf(uri))
    }

    fun take() {
        val dir = File(activity.cacheDir, "camera").apply { mkdirs() }
        val f = File(dir, "photo-" + UUID.randomUUID().toString().take(8) + ".jpg")
        pending = f
        val uri = FileProvider.getUriForFile(activity, activity.packageName + ".provider", f)
        try {
            camera.launch(uri)
        } catch (_: Exception) {
            pending = null
            activity.toast(R.string.pl_no_camera)
        }
    }

    fun pick(many: Boolean = true) {
        try {
            val req = PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)
            if (many) picker.launch(req) else pickerOne.launch(req)
        } catch (_: Exception) {
            activity.toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    private fun copyIn(uris: List<Uri>) {
        ensureBackgroundThread {
            val dir = File(activity.cacheDir, "camera").apply { mkdirs() }
            val files = uris.take(5).mapNotNull { uri ->
                try {
                    val f = File(dir, "picked-" + UUID.randomUUID().toString().take(8) + ".jpg")
                    activity.contentResolver.openInputStream(uri)?.use { input -> f.outputStream().use { input.copyTo(it) } }
                    f.takeIf { it.length() > 0 }
                } catch (_: Exception) {
                    null
                }
            }
            prepare(files)
        }
    }

    /** Upright and no bigger than 1600 px (EXIF read once here, so nothing later needs it). */
    private fun prepare(files: List<File>) {
        ensureBackgroundThread {
            val out = files.mapNotNull { f ->
                try {
                    val bmp = PlantStore.loadUpright(f, 1600) ?: return@mapNotNull null
                    val dest = File(f.parentFile, "ready-" + f.name)
                    dest.outputStream().use { bmp.compress(android.graphics.Bitmap.CompressFormat.JPEG, 90, it) }
                    f.delete()
                    dest
                } catch (_: Exception) {
                    null
                }
            }
            activity.runOnUiThread {
                if (out.isEmpty()) activity.toast(R.string.pl_photo_failed) else got(out)
            }
        }
    }

    companion object {
        /** Clears old camera copies (a day old). */
        fun sweep(c: android.content.Context) {
            val dayAgo = System.currentTimeMillis() - 24 * 3600_000L
            File(c.cacheDir, "camera").listFiles()?.forEach { if (it.lastModified() < dayAgo) it.delete() }
        }

        fun openUrl(a: android.app.Activity, url: String) {
            try {
                a.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
            } catch (_: Exception) {
                a.toast(org.fossify.commons.R.string.no_app_found)
            }
        }
    }
}
