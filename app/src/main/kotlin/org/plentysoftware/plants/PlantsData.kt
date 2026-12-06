package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.plentysoftware.share.PlentyFiles
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/**
 * Settings > Your data: everything in one .zip (plants.json with homes, plants, their care logs and supplies, and every
 * photo), and back again. Importing adds what isn't here yet and never writes over a plant you already have.
 */
object PlantsData : PlentyDataSource {
    override val appName = "Plenty Plants"
    override val kind = "plants"

    override fun export(context: Context): PlentyExport {
        val store = PlantStore.get(context)
        val homes = store.homes().filter { it.isMine }
        val plants = store.all().filter { it.isMine }
        val json = JSONObject()
            .put("app", "plenty-plants")
            .put("version", 1)
            .put("homes", JSONArray(homes.map { it.toJson() }))
            .put("plants", JSONArray(plants.map { it.toJson() }))
            .put("supplies", JSONArray(store.supplies().map { it.toJson() }))
        val names = (plants.flatMap { it.photos } + plants.flatMap { p -> p.log.map { it.photo } }).filter { it.isNotEmpty() }.toSet()
        val out = PlentyFiles.temp(context, ".zip")
        ZipOutputStream(out.outputStream()).use { zip ->
            zip.putNextEntry(ZipEntry("plants.json"))
            zip.write(json.toString(1).toByteArray())
            zip.closeEntry()
            for (n in names) {
                val f = store.photoFile(n) ?: continue
                zip.putNextEntry(ZipEntry("photos/$n"))
                f.inputStream().use { it.copyTo(zip) }
                zip.closeEntry()
            }
        }
        return PlentyExport("plenty-plants-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip", "application/zip", out)
    }

    /** What a plant or home sent to someone with Send once starts with (the rest is the .zip, base64). */
    const val SEND_PREFIX = "PLENTYPLANTS1:"

    /** Most photo bytes sent with a plant or home to a phone nearby: past it, the rest go without photos. */
    const val SEND_PHOTOS_MAX = 30L * 1024 * 1024

    /**
     * A plant (or a home and the plants in it) for someone else's Plenty Plants: their care journals, notes and photos.
     * Not who it was shared with on your server, nor a plant's home and spot when it's sent on its own (they don't
     * have your homes), nor parents that aren't sent with it. Returns the text, and whether every photo went.
     */
    fun sendText(context: Context, plants: List<Plant>, home: Home?): Pair<String, Boolean> {
        val store = PlantStore.get(context)
        val ids = plants.map { it.id }.toSet()
        val clean = plants.map { p ->
            p.copy(
                homeId = if (home != null) home.id else "", spotId = if (home != null) p.spotId else "",
                parentId = p.parentId.takeIf { it in ids }.orEmpty(),
                remote = "", rev = 0, dirty = false, owner = "", share = "", viewOnly = false, sensor = "",
            )
        }
        var room = SEND_PHOTOS_MAX
        var all = true
        val photos = LinkedHashMap<String, File>()
        for (n in clean.flatMap { p -> p.photos.reversed() + p.log.map { it.photo } }.filter { it.isNotEmpty() }.distinct()) {
            val f = store.photoFile(n) ?: continue
            if (f.length() > room) { all = false; continue }
            room -= f.length()
            photos[n] = f
        }
        val json = JSONObject()
            .put("app", "plenty-plants")
            .put("version", 1)
            .put("homes", JSONArray(listOfNotNull(home?.copy(remote = "", rev = 0, dirty = false, owner = "", share = "")?.toJson())))
            .put("plants", JSONArray(clean.map { it.toJson() }))
        val out = java.io.ByteArrayOutputStream()
        ZipOutputStream(out).use { zip ->
            zip.putNextEntry(ZipEntry("plants.json"))
            zip.write(json.toString().toByteArray())
            zip.closeEntry()
            for ((n, f) in photos) {
                zip.putNextEntry(ZipEntry("photos/$n"))
                f.inputStream().use { it.copyTo(zip) }
                zip.closeEntry()
            }
        }
        return SEND_PREFIX + android.util.Base64.encodeToString(out.toByteArray(), android.util.Base64.NO_WRAP) to all
    }

    /** A plant or home sent from someone's phone (Send once, received on Move to a new phone › Receive): added as yours. */
    override fun importText(context: Context, text: String): String? {
        val t = text.trim()
        if (!t.startsWith(SEND_PREFIX)) return null
        val bytes = try {
            android.util.Base64.decode(t.removePrefix(SEND_PREFIX), android.util.Base64.NO_WRAP)
        } catch (_: Exception) {
            return null
        }
        if (bytes.size > PlentyFiles.MAX_BYTES) return null
        return import(context, bytes, "sent.zip")
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String? {
        val tmp = PlentyFiles.temp(context, ".zip")
        try {
            tmp.writeBytes(bytes)
            return importFile(context, tmp, name)
        } finally {
            tmp.delete()
        }
    }

    override fun importFile(context: Context, file: File, name: String?): String? {
        val store = PlantStore.get(context)
        var json: JSONObject? = null
        val photoMap = HashMap<String, String>()
        ZipInputStream(file.inputStream().buffered()).use { zip ->
            while (true) {
                val e = zip.nextEntry ?: break
                when {
                    e.isDirectory -> Unit
                    e.name == "plants.json" -> json = JSONObject(String(PlentyFiles.readLimited(zip, 50L * 1024 * 1024)))
                    e.name.startsWith("photos/") -> {
                        val old = e.name.removePrefix("photos/").substringAfterLast('/')
                        if (old.isNotEmpty() && !old.contains("..")) {
                            store.savePhoto(PlentyFiles.readLimited(zip, 30L * 1024 * 1024))?.let { photoMap[old] = it }
                        }
                    }
                }
            }
        }
        val o = json ?: throw IllegalArgumentException(context.getString(R.string.pl_import_not_plants))
        if (o.optString("app") != "plenty-plants") throw IllegalArgumentException(context.getString(R.string.pl_import_not_plants))
        var homes = 0
        var plants = 0
        o.optJSONArray("homes")?.let { a ->
            for (i in 0 until a.length()) {
                val h = Home.fromJson(a.getJSONObject(i))
                if (store.home(h.id) != null) continue
                store.saveHome(h.copy(remote = "", rev = 0, dirty = false, owner = "", share = ""), touch = false)
                homes++
            }
        }
        o.optJSONArray("plants")?.let { a ->
            for (i in 0 until a.length()) {
                val p = Plant.fromJson(a.getJSONObject(i))
                if (store.get(p.id) != null) continue
                store.save(p.copy(
                    photos = p.photos.mapNotNull { photoMap[it] },
                    log = p.log.map { if (it.photo.isNotEmpty()) it.copy(photo = photoMap[it.photo].orEmpty()) else it },
                    remote = "", rev = 0, dirty = false, owner = "", share = "", viewOnly = false,
                ), touch = false)
                plants++
            }
        }
        o.optJSONArray("supplies")?.let { a ->
            val have = store.supplies().map { it.id }.toSet()
            for (i in 0 until a.length()) Supply.fromJson(a.getJSONObject(i)).takeIf { it.id !in have }?.let { store.saveSupply(it) }
        }
        PlantsSync.soon(context)
        return context.resources.getQuantityString(R.plurals.pl_imported, plants, plants, homes)
    }
}
