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
