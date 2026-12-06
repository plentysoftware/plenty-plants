package org.plentysoftware.plants

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID
import java.util.concurrent.CopyOnWriteArrayList

/**
 * Everything Plenty Plants keeps, on the phone: homes and their spots, plants (each with its care log), supplies and
 * recent scans, in one JSON file in the app's private storage, written atomically. Photos are files next to it.
 */
class PlantStore private constructor(context: Context) {
    private val app = context.applicationContext
    private val file = File(app.filesDir, "plants.json")
    private val photoDir = File(app.filesDir, "photos").apply { mkdirs() }
    private val lock = Any()
    private val hashLock = Any()

    private var homes = ArrayList<Home>()
    private var plants = ArrayList<Plant>()
    private var supplies = ArrayList<Supply>()
    private var scans = ArrayList<Scan>()

    init {
        load()
    }

    private fun load() {
        val o = try {
            if (file.exists()) JSONObject(file.readText()) else JSONObject()
        } catch (_: Exception) {
            // a broken file is kept aside, never thrown away
            try {
                file.copyTo(File(app.filesDir, "plants-broken-${System.currentTimeMillis()}.json"), overwrite = true)
            } catch (_: Exception) {
            }
            JSONObject()
        }
        fun <T> list(name: String, read: (JSONObject) -> T): ArrayList<T> {
            val a = o.optJSONArray(name) ?: return ArrayList()
            return ArrayList((0 until a.length()).mapNotNull { i -> a.optJSONObject(i)?.let { try { read(it) } catch (_: Exception) { null } } })
        }
        homes = list("homes", Home::fromJson)
        plants = list("plants", Plant::fromJson)
        supplies = list("supplies", Supply::fromJson)
        scans = list("scans", Scan::fromJson)
    }

    private fun write() {
        val o = JSONObject()
            .put("app", "Plenty Plants").put("version", 1)
            .put("homes", JSONArray(homes.map { it.toJson() }))
            .put("plants", JSONArray(plants.map { it.toJson() }))
            .put("supplies", JSONArray(supplies.map { it.toJson() }))
            .put("scans", JSONArray(scans.map { it.toJson() }))
        val tmp = File(file.parentFile, file.name + ".tmp")
        tmp.writeText(o.toString())
        if (!tmp.renameTo(file)) {
            file.delete()
            tmp.renameTo(file)
        }
    }

    private fun changed() {
        write()
        listeners.forEach { try { it() } catch (_: Exception) { } }
    }

    // ------------------------------------------------------------------------------------------------ homes

    fun homes(): List<Home> = synchronized(lock) { homes.toList() }
    fun home(id: String?): Home? = synchronized(lock) { homes.firstOrNull { it.id == id } }

    fun saveHome(h: Home, touch: Boolean = true) = synchronized(lock) {
        val i = homes.indexOfFirst { it.id == h.id }
        val x = if (touch) h.copy(changed = System.currentTimeMillis(), dirty = h.remote.isNotEmpty() || h.dirty) else h
        if (i >= 0) homes[i] = x else homes.add(x)
        changed()
    }

    fun saveHomes(list: List<Home>) = synchronized(lock) {
        homes = ArrayList(list)
        changed()
    }

    /** Takes a home off the phone (its plants stay, with no home). */
    fun forgetHome(id: String) = synchronized(lock) {
        homes.removeAll { it.id == id }
        changed()
    }

    /**
     * Deletes a home: it goes to the recycle bin for 30 days, with which plants were in it (they stay, with no home,
     * and go back into it if it's put back).
     */
    fun deleteHome(h: Home) {
        val inIt = synchronized(lock) { plants.filter { it.homeId == h.id } }
        val data = JSONObject().put("home", h.toJson()).put("plants", JSONArray(inIt.map { JSONObject().put("id", it.id).put("spot", it.spotId) }))
        org.plentysoftware.bin.PlentyBin.put(app, HOME_BIN_KIND, h.name, h.place, data.toString())
        saveAll(inIt.map { it.copy(homeId = "", spotId = "", dirty = it.remote.isNotEmpty() || it.dirty, changed = System.currentTimeMillis()) })
        forgetHome(h.id)
    }

    fun restoreHome(data: String): Boolean = try {
        val o = JSONObject(data)
        val h = Home.fromJson(o.getJSONObject("home"))
        // put back as this phone's own: if it was on the server it goes up again as new
        saveHome(h.copy(remote = "", rev = 0, dirty = false, owner = "", changed = System.currentTimeMillis()), touch = false)
        val a = o.optJSONArray("plants") ?: JSONArray()
        val back = (0 until a.length()).mapNotNull { a.optJSONObject(it) }.mapNotNull { e ->
            get(e.optString("id"))?.takeIf { it.homeId.isEmpty() }?.let { p ->
                p.copy(homeId = h.id, spotId = e.optString("spot").takeIf { s -> h.spot(s) != null }.orEmpty(), dirty = p.remote.isNotEmpty() || p.dirty, changed = System.currentTimeMillis())
            }
        }
        if (back.isNotEmpty()) saveAll(back)
        true
    } catch (_: Exception) {
        false
    }

    // ------------------------------------------------------------------------------------------------ plants

    fun all(): List<Plant> = synchronized(lock) { plants.toList() }
    fun get(id: String?): Plant? = synchronized(lock) { plants.firstOrNull { it.id == id } }

    fun save(p: Plant, touch: Boolean = true) = synchronized(lock) {
        val i = plants.indexOfFirst { it.id == p.id }
        val x = if (touch) p.copy(changed = System.currentTimeMillis(), dirty = p.remote.isNotEmpty() || p.dirty) else p
        if (i >= 0) plants[i] = x else plants.add(x)
        changed()
    }

    fun saveAll(list: List<Plant>) = synchronized(lock) {
        for (p in list) {
            val i = plants.indexOfFirst { it.id == p.id }
            if (i >= 0) plants[i] = p else plants.add(p)
        }
        changed()
    }

    fun forget(id: String) = synchronized(lock) {
        plants.removeAll { it.id == id }
        changed()
    }

    /** Adds to a plant's log (newest last), and moves on its schedule when the entry is a kind of care. */
    fun logCare(id: String, task: Task?, entry: LogEntry): Plant? = synchronized(lock) {
        val p = plants.firstOrNull { it.id == id } ?: return null
        var x = p.copy(log = (p.log + entry).takeLast(MAX_LOG))
        if (task != null) x = x.copy(last = x.last + (task.key to entry.at), snoozed = x.snoozed - task.key)
        if (task == Task.CHECK) x = x.copy(checkAt = 0, checkWhy = "")
        save(x)
        x
    }

    // ------------------------------------------------------------------------------------------------ supplies, scans

    fun supplies(): List<Supply> = synchronized(lock) { supplies.toList() }

    fun saveSupply(s: Supply) = synchronized(lock) {
        val i = supplies.indexOfFirst { it.id == s.id }
        if (i >= 0) supplies[i] = s else supplies.add(s)
        changed()
    }

    fun deleteSupply(id: String) = synchronized(lock) {
        supplies.removeAll { it.id == id }
        changed()
    }

    fun scans(): List<Scan> = synchronized(lock) { scans.sortedByDescending { it.at } }

    fun addScan(s: Scan) = synchronized(lock) {
        scans.add(s)
        // the newest 40 are kept
        if (scans.size > 40) scans = ArrayList(scans.sortedByDescending { it.at }.take(40))
        changed()
    }

    fun deleteScan(id: String) = synchronized(lock) {
        scans.removeAll { it.id == id }
        changed()
    }

    // ------------------------------------------------------------------------------------------------ photos

    fun photoFile(name: String): File? {
        if (name.isEmpty() || name.contains('/') || name.contains("..")) return null
        return File(photoDir, name).takeIf { it.exists() }
    }

    // Photos by their hash (SHA-256, base64url: the name Plenty Connect gives a file), for your other phone. A photo's
    // file never changes once written (each has its own random name), so each hash is worked out once and kept.
    private val hashFile = File(app.filesDir, "plants_photo_sha.json")
    private var hashes: MutableMap<String, String>? = null

    private fun hashMap(): MutableMap<String, String> = hashes ?: try {
        val o = JSONObject(hashFile.readText())
        o.keys().asSequence().associateWith { o.getString(it) }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }.also { hashes = it }

    private fun saveHashMap() {
        val m = hashes ?: return
        try {
            val tmp = File(hashFile.parentFile, hashFile.name + ".tmp")
            tmp.writeText(JSONObject(m as Map<*, *>).toString())
            if (!tmp.renameTo(hashFile)) {
                hashFile.delete()
                tmp.renameTo(hashFile)
            }
        } catch (_: Exception) {
        }
    }

    /**
     * A photo's hash, or null if there's no such photo. A photo from your other phone that hasn't arrived yet is named
     * after its hash ([PhotoNames.waiting]), so it has one already.
     */
    fun photoHash(name: String): String? {
        PhotoNames.hashIn(name)?.let { return it }
        synchronized(hashLock) {
            hashMap()[name]?.let { return it }
            val f = photoFile(name) ?: return null
            val h = try {
                org.plentysoftware.sync.FileRef.hashOf(f)
            } catch (_: Exception) {
                return null
            }
            hashMap()[name] = h
            saveHashMap()
            return h
        }
    }

    /** The photo here with this hash (its file name), or null. */
    fun photoNamed(hash: String): String? = synchronized(hashLock) {
        hashMap().entries.firstOrNull { it.value == hash && photoFile(it.key) != null }?.key
            ?: PhotoNames.waiting(hash).takeIf { photoFile(it) != null }
    }

    /** A photo that came whole from your other phone (already checked against [hash]): kept under its waiting name. */
    fun keepPhoto(hash: String, file: File): Boolean {
        if (!org.plentysoftware.sync.FileRef.HASH.matches(hash)) return false
        synchronized(hashLock) {
            if (photoNamed(hash) != null) return true
            val dest = File(photoDir, PhotoNames.waiting(hash))
            val part = File(photoDir, dest.name + ".part")
            return try {
                file.inputStream().use { input -> part.outputStream().use { input.copyTo(it) } }
                part.renameTo(dest)
            } catch (_: Exception) {
                part.delete()
                false
            }
        }
    }

    /** Saves a photo (any size: it's turned upright and made no bigger than 1600 px), and returns its file name. */
    fun savePhoto(source: File): String? = try {
        val bmp = loadUpright(source, 1600) ?: return null
        savePhoto(bmp)
    } catch (_: Exception) {
        null
    }

    fun savePhoto(bmp: Bitmap): String? = try {
        val name = UUID.randomUUID().toString() + ".jpg"
        File(photoDir, name).outputStream().use { bmp.compress(Bitmap.CompressFormat.JPEG, 88, it) }
        name
    } catch (_: Exception) {
        null
    }

    fun savePhoto(bytes: ByteArray): String? = try {
        val name = UUID.randomUUID().toString() + ".jpg"
        File(photoDir, name).writeBytes(bytes)
        name
    } catch (_: Exception) {
        null
    }

    fun thumb(name: String, size: Int): Bitmap? {
        val f = photoFile(name) ?: return null
        return try {
            loadUpright(f, size)
        } catch (_: Exception) {
            null
        }
    }

    /** Photos no plant, scan or log entry uses any more (after a delete has left the bin). */
    fun sweepPhotos() = synchronized(lock) {
        val used = HashSet<String>()
        plants.forEach { p -> used.addAll(p.photos); p.log.forEach { if (it.photo.isNotEmpty()) used.add(it.photo) } }
        scans.forEach { if (it.photo.isNotEmpty()) used.add(it.photo) }
        val binned = try {
            org.plentysoftware.bin.PlentyBin.all(app).joinToString(" ") { it.data }
        } catch (_: Exception) {
            ""
        }
        val dayAgo = System.currentTimeMillis() - 24 * 3600_000L
        photoDir.listFiles()?.forEach { f ->
            if (f.name !in used && !binned.contains(f.name) && f.lastModified() < dayAgo) f.delete()
        }
        synchronized(hashLock) {
            if (hashMap().keys.removeAll { photoFile(it) == null }) saveHashMap()
        }
    }

    // ------------------------------------------------------------------------------------------------ the bin

    /** Deletes a plant: it goes to the recycle bin for 30 days first. */
    fun delete(p: Plant) {
        org.plentysoftware.bin.PlentyBin.put(app, BIN_KIND, p.name, p.scientific.ifEmpty { p.status }, p.toJson().toString())
        forget(p.id)
    }

    fun restore(data: String): Boolean = try {
        val p = Plant.fromJson(JSONObject(data))
        // put back as this phone's own: if it was on the server it goes up again as new
        save(p.copy(remote = "", rev = 0, dirty = false, owner = "", viewOnly = false), touch = false)
        true
    } catch (_: Exception) {
        false
    }

    /** Wipes everything (Reset, or a fresh import that replaces it). */
    fun clear() = synchronized(lock) {
        homes.clear(); plants.clear(); supplies.clear(); scans.clear()
        changed()
    }

    companion object {
        const val BIN_KIND = "plant"
        const val HOME_BIN_KIND = "plant_home"
        const val MAX_LOG = 300

        @Volatile
        private var instance: PlantStore? = null
        private val listeners = CopyOnWriteArrayList<() -> Unit>()

        fun get(context: Context): PlantStore = instance ?: synchronized(this) {
            instance ?: PlantStore(context).also { instance = it }
        }

        fun onChange(l: () -> Unit) = listeners.add(l)
        fun removeListener(l: () -> Unit) = listeners.remove(l)

        /** A photo, turned the right way up (EXIF), no bigger than [max] px on its long side. */
        fun loadUpright(f: File, max: Int): Bitmap? {
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(f.path, bounds)
            if (bounds.outWidth <= 0) return null
            var sample = 1
            while (bounds.outWidth / (sample * 2) >= max || bounds.outHeight / (sample * 2) >= max) sample *= 2
            val bmp = BitmapFactory.decodeFile(f.path, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return null
            val rotation = try {
                when (androidx.exifinterface.media.ExifInterface(f.path).getAttributeInt(
                    androidx.exifinterface.media.ExifInterface.TAG_ORIENTATION, androidx.exifinterface.media.ExifInterface.ORIENTATION_NORMAL)) {
                    androidx.exifinterface.media.ExifInterface.ORIENTATION_ROTATE_90 -> 90f
                    androidx.exifinterface.media.ExifInterface.ORIENTATION_ROTATE_180 -> 180f
                    androidx.exifinterface.media.ExifInterface.ORIENTATION_ROTATE_270 -> 270f
                    else -> 0f
                }
            } catch (_: Exception) {
                0f
            }
            val turned = if (rotation != 0f) Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, Matrix().apply { postRotate(rotation) }, true) else bmp
            val long = maxOf(turned.width, turned.height)
            return if (long > max) {
                val k = max.toFloat() / long
                Bitmap.createScaledBitmap(turned, (turned.width * k).toInt().coerceAtLeast(1), (turned.height * k).toInt().coerceAtLeast(1), true)
            } else turned
        }
    }
}

/** Names of photos that came from your other phone before their file did: "<hash>.jpg". */
object PhotoNames {
    fun waiting(hash: String) = "$hash.jpg"

    /** The hash in a waiting photo's name, or null for an ordinary photo (a random name). */
    fun hashIn(name: String): String? = name.removeSuffix(".jpg").takeIf { name.endsWith(".jpg") && org.plentysoftware.sync.FileRef.HASH.matches(it) }
}
