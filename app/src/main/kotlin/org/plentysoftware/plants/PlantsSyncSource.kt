package org.plentysoftware.plants

import android.content.Context
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySyncSource
import java.io.File
import java.io.InputStream
import java.util.UUID

/**
 * Other ways to sync (Settings › Plenty Connect › Other ways to sync): your homes and spots, and your plants with their
 * care journals and photos, kept in step with your other phone (QR-paired, encrypted, over Wi-Fi) or through a folder.
 * Only your own: the household's come to each phone from Plenty Connect. Deletes go to the recycle bin.
 *
 * A phone that keeps homes (or plants) on Plenty Connect doesn't also send them this way: the server keeps every phone
 * on it in step, and the same plant arriving both ways would be two plants. A phone that isn't on a server still
 * sends its own, and takes what the other phone sends.
 */
object PlantsSyncSource : PlentySyncSource {
    override val collections = listOf(PlantsSync.HOMES, PlantsSync.PLANTS)

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        val store = PlantStore.get(context)
        return when (collection) {
            PlantsSync.HOMES -> store.homes().associate { h -> h.id to PlantsSyncData.home(h) }
            PlantsSync.PLANTS -> store.all().associate { p -> p.id to PlantsSyncData.plant(p) { store.photoHash(it) } }
            else -> emptyMap()
        }
    }

    /** Your own only (the household's, and everything while this phone keeps it on Plenty Connect, go through the server). */
    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean {
        if (onServer(context, collection)) return false
        val store = PlantStore.get(context)
        return when (collection) {
            PlantsSync.HOMES -> store.home(localId)?.isMine == true
            PlantsSync.PLANTS -> store.get(localId)?.let { it.isMine && !it.viewOnly } == true
            else -> false
        }
    }

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        val store = PlantStore.get(context)
        val o = JSONObject(data.toString())
        return when (collection) {
            PlantsSync.HOMES -> {
                val old = localId?.let { store.home(it) }
                if (old != null && !old.isMine) return null
                val h = PlantsSyncData.homeFrom(o, localId ?: UUID.randomUUID().toString(), old)
                store.saveHome(h, touch = false)
                h.id
            }
            PlantsSync.PLANTS -> {
                val old = localId?.let { store.get(it) }
                if (old != null && (!old.isMine || old.viewOnly)) return null
                val p = PlantsSyncData.plantFrom(o, localId ?: UUID.randomUUID().toString(), old) { hash -> store.photoNamed(hash) ?: PhotoNames.waiting(hash) }
                store.save(p, touch = false)
                p.id
            }
            else -> null
        }
    }

    override fun delete(context: Context, collection: String, localId: String) {
        val store = PlantStore.get(context)
        when (collection) {
            PlantsSync.HOMES -> store.home(localId)?.takeIf { it.isMine }?.let { store.deleteHome(it) }
            PlantsSync.PLANTS -> store.get(localId)?.takeIf { it.isMine }?.let { store.delete(it) }
        }
    }

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> =
        if (collection != PlantsSync.PLANTS) emptyList() else PlantsSyncData.photoHashes(JSONObject(data.toString())).map { FileRef(it, type = "image/jpeg") }

    override fun openFile(context: Context, collection: String, ref: FileRef): InputStream? {
        val store = PlantStore.get(context)
        return store.photoNamed(ref.hash)?.let { store.photoFile(it) }?.inputStream()
    }

    override fun saveFile(context: Context, collection: String, ref: FileRef, file: File): Boolean = PlantStore.get(context).keepPhoto(ref.hash, file)

    /** Whether this phone keeps [collection] on a Plenty Connect server. */
    private fun onServer(context: Context, collection: String): Boolean =
        Connect.client(context).isJoined && Connect.sends(context, collection)
}

/**
 * Homes and plants as they go to your other phone (plain, so it's tested on its own): what Plenty Connect gets, with
 * photos named by their hash, and a plant's home and parent by this phone's ids (renamed between phones by the shared
 * code). Nothing only one phone knows (its server copy, who it's shared with), so both phones read the same record.
 */
object PlantsSyncData {
    private val LOCAL = listOf("id", "remote", "rev", "dirty", "owner", "share", "viewOnly")
    private val json = Json { ignoreUnknownKeys = true }

    private fun kx(o: JSONObject): JsonObject = json.parseToJsonElement(o.toString()).jsonObject

    fun home(h: Home): JsonObject {
        val o = h.toJson()
        LOCAL.forEach { o.remove(it) }
        return kx(o)
    }

    /** [hashOf]: a photo file's hash (null: not here, left out). */
    fun plant(p: Plant, hashOf: (String) -> String?): JsonObject {
        val o = p.toJson()
        LOCAL.forEach { o.remove(it) }
        o.put("photos", JSONArray(p.photos.mapNotNull { hashOf(it) }))
        val log = o.optJSONArray("log") ?: JSONArray()
        for (i in 0 until log.length()) {
            val e = log.optJSONObject(i) ?: continue
            val photo = e.optString("photo")
            if (photo.isNotEmpty()) e.put("photo", hashOf(photo).orEmpty())
        }
        return kx(o)
    }

    /** A home from your other phone, as [id] here; what only this phone knows about it (its server copy) is kept. */
    fun homeFrom(o: JSONObject, id: String, old: Home?): Home {
        val h = Home.fromJson(o)
        return h.copy(
            id = id,
            created = old?.created ?: h.created,
            remote = old?.remote.orEmpty(),
            rev = old?.rev ?: 0,
            // a change to one that's on Plenty Connect goes up too
            dirty = old?.remote?.isNotEmpty() == true,
            owner = old?.owner.orEmpty(),
            share = old?.share.orEmpty(),
        )
    }

    /** A plant from your other phone; [nameOf]: this phone's photo file for a hash (or the name it will have). */
    fun plantFrom(o: JSONObject, id: String, old: Plant?, nameOf: (String) -> String): Plant {
        val p = Plant.fromJson(o)
        return p.copy(
            id = id,
            photos = p.photos.filter { org.plentysoftware.sync.FileRef.HASH.matches(it) }.map(nameOf),
            log = p.log.map { e -> if (e.photo.isEmpty()) e else e.copy(photo = if (org.plentysoftware.sync.FileRef.HASH.matches(e.photo)) nameOf(e.photo) else "") },
            remote = old?.remote.orEmpty(),
            rev = old?.rev ?: 0,
            dirty = old?.remote?.isNotEmpty() == true,
            owner = old?.owner.orEmpty(),
            share = old?.share.orEmpty(),
            viewOnly = false,
        )
    }

    /** Every photo hash a plant record names (its photos and its journal's). */
    fun photoHashes(o: JSONObject): List<String> {
        val out = LinkedHashSet<String>()
        o.optJSONArray("photos")?.let { a -> for (i in 0 until a.length()) a.optString(i).takeIf { it.isNotEmpty() }?.let { out.add(it) } }
        o.optJSONArray("log")?.let { a -> for (i in 0 until a.length()) a.optJSONObject(i)?.optString("photo")?.takeIf { it.isNotEmpty() }?.let { out.add(it) } }
        return out.filter { org.plentysoftware.sync.FileRef.HASH.matches(it) }
    }
}
