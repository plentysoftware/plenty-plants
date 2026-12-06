package org.plentysoftware.plants

import android.content.Context
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectPush
import org.plentysoftware.connect.ConnectRestore
import org.plentysoftware.share.Sharing
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Homes, plants and the care log, and Plenty Connect.
 *
 * Your homes and plants go up (only what changed), each to the household or kept private (Settings > Plants and
 * care > Who sees new plants). The household's come down as ordinary homes and plants, marked with whose they are, so
 * anyone can water a shared plant and everyone's Today moves on. Photos go up as files, once each.
 *
 * The server needs the "planthomes" and "plants" collections (docs/server.md). Until it has them, Plants says so in
 * Settings and keeps everything on the phone.
 */
object PlantsSync {
    const val HOMES = "planthomes"
    const val PLANTS = "plants"
    private const val EVERY = 10 * 60 * 1000L
    private const val PULL = "plants-v1"
    private val running = AtomicBoolean(false)
    private val again = AtomicBoolean(false)

    /** Why the server can't take plants yet (it needs an update), or null. */
    @Volatile
    var serverTooOld = false
        private set

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            if (force) again.set(true)
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                sync(app)
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
            if (again.getAndSet(false) && problem == null) maybeSync(app, force = true)
        }
    }

    private fun sync(app: Context): String? {
        val client = Connect.client(app)
        val store = PlantStore.get(app)
        val homesOn = Connect.sends(app, HOMES)
        val plantsOn = Connect.sends(app, PLANTS)
        val kinds = listOfNotNull(HOMES.takeIf { homesOn }, PLANTS.takeIf { plantsOn })
        if (kinds.isEmpty()) return null
        // an older server doesn't keep plants: say so once, and keep everything on the phone
        val known = (client.hello()["collections"] as? JsonArray)?.mapNotNull { it.jsonPrimitive.contentOrNull }
        if (known != null && !(HOMES in known && PLANTS in known)) {
            serverTooOld = true
            return app.getString(R.string.pl_sync_server_update)
        }
        serverTooOld = false
        ConnectRestore.run(app, client, Restore(app, store, kinds))
        // homes before plants, so a plant finds its home
        pull(app, store, kinds)
        // each home or plant the server turned down: its name and why, in plain words
        val refused = ArrayList<Pair<String, String>>()
        if (homesOn) refused += pushEdits(app, store, HOMES)
        if (plantsOn) refused += pushEdits(app, store, PLANTS)
        var failed = 0
        if (homesOn) pushHomes(app, store).let { r -> failed += r.failed; refused += named(app, store, HOMES, r.problems) }
        if (plantsOn) pushPlants(app, store).let { r -> failed += r.failed; refused += named(app, store, PLANTS, r.problems) }
        pushDeletes(app)
        Connect.setLastSync(app, System.currentTimeMillis())
        // the rest went; what the server turned down stays here and goes again next time
        return summary(app, refused) ?: if (failed > 0) app.getString(R.string.pl_sync_some) else null
    }

    /**
     * What to show for the homes and plants the server didn't keep: the first by name with the server's reason (its
     * own words when it gave some, see [org.plentysoftware.connect.ConnectProblem]), and how many more there were.
     */
    internal fun summary(context: Context, refused: List<Pair<String, String>>): String? {
        val (name, why) = refused.firstOrNull() ?: return null
        val first = context.getString(if (name.isBlank()) R.string.pl_sync_unnamed else R.string.pl_sync_named, name.trim(), why)
        val more = refused.size - 1
        return if (more == 0) first else first + " " + context.resources.getQuantityString(R.plurals.pl_sync_more, more, more)
    }

    /** The server's words for a problem, or Plants' own for the codes it knows. */
    private fun words(context: Context, p: org.plentysoftware.connect.ConnectProblem?, code: String): String =
        p?.message?.takeIf { it.isNotBlank() } ?: refusal(context, p?.code ?: code)

    /** New homes or plants the server didn't keep, by name. */
    private fun named(context: Context, store: PlantStore, kind: String, problems: List<org.plentysoftware.connect.ConnectProblem>) =
        problems.map { p ->
            val name = if (kind == HOMES) store.home(p.localId)?.name else store.get(p.localId)?.name
            name.orEmpty() to words(context, p, p.code)
        }

    /** What the server's answer for a home or plant it didn't take means, in plain words (server 0.20.0's errors too). */
    fun refusal(context: Context, error: String): String = context.getString(when (error) {
        "full" -> R.string.pl_sync_full
        "too-big" -> R.string.pl_sync_too_big
        "private-only" -> R.string.pl_sync_private_only
        else -> R.string.pl_sync_refused
    })

    /**
     * Soon after a change (watered, a new plant): sends it within a few seconds, not at the next interval, to Plenty
     * Connect and to your other phone or sync folder (each only when it's set up).
     */
    fun soon(context: Context) {
        if (Connect.client(context).isJoined) org.plentysoftware.connect.ConnectSync.soon(context)
        org.plentysoftware.sync.PlentySync.soon(context)
    }

    /** Your name in the care log: your Plenty Connect name, or the one set in Settings, or "". */
    fun myName(context: Context): String {
        val client = Connect.client(context)
        return (if (client.isJoined) client.personName else null)?.takeIf { it.isNotBlank() } ?: PlantsPrefs(context).myName
    }

    /** After leaving a server: what came from it goes, what's yours stays as this phone's. */
    fun forget(context: Context) {
        val store = PlantStore.get(context)
        store.all().filter { it.remote.isNotEmpty() && !it.isMine }.forEach { store.forget(it.id) }
        store.saveAll(store.all().filter { it.remote.isNotEmpty() }.map { it.copy(remote = "", rev = 0, dirty = false) })
        val homes = store.homes()
        store.saveHomes(homes.filter { it.remote.isEmpty() || it.isMine }.map { if (it.remote.isNotEmpty()) it.copy(remote = "", rev = 0, dirty = false) else it })
        photoHashes(context).delete()
        synchronized(this) { pendingFile(context).delete() }
        ConnectPull(context, Connect.client(context), PULL).reset()
        serverTooOld = false
    }

    // -------------------------------------------------------------------------------------------- photos

    private fun photoHashes(context: Context) = File(context.filesDir, "plants_photo_hashes.json")

    private fun loadHashes(context: Context): MutableMap<String, String> = try {
        val o = JSONObject(photoHashes(context).readText())
        o.keys().asSequence().associateWith { o.getString(it) }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    private fun saveHashes(context: Context, m: Map<String, String>) {
        val f = photoHashes(context)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JSONObject(m).toString())
        tmp.renameTo(f)
    }

    private fun upload(context: Context, store: PlantStore, name: String, hashes: MutableMap<String, String>): String? {
        if (name.isEmpty()) return null
        hashes[name]?.let { return it }
        val f = store.photoFile(name) ?: return null
        return try {
            val answer = Connect.client(context).upload("/api/v1/files", f.readBytes(), "image/jpeg").jsonObject
            answer["hash"]?.jsonPrimitive?.contentOrNull?.also { hashes[name] = it }
        } catch (_: Exception) {
            null
        }
    }

    private fun download(context: Context, store: PlantStore, hash: String, hashes: MutableMap<String, String>): String? {
        // the hash comes from a record others in the household can write, and goes in the address: only a real hash
        if (hash.isEmpty() || !org.plentysoftware.sync.FileRef.HASH.matches(hash)) return null
        hashes.entries.firstOrNull { it.value == hash && store.photoFile(it.key) != null }?.let { return it.key }
        // already here (from your other phone)
        store.photoNamed(hash)?.let { hashes[it] = hash; return it }
        return try {
            val tmp = java.io.File(context.cacheDir, "photo-down-" + System.nanoTime())
            try {
                // checked against its hash on the way in
                Connect.client(context).downloadFile(hash, tmp)
                if (tmp.length() > 30L * 1024 * 1024) null else store.savePhoto(tmp.readBytes())?.also { hashes[it] = hash }
            } finally {
                tmp.delete()
                java.io.File(tmp.path + ".part").delete()
            }
        } catch (_: Exception) {
            null
        }
    }

    // -------------------------------------------------------------------------------------------- up

    private fun toKx(v: Any?): JsonElement = when (v) {
        is JSONArray -> JsonArray((0 until v.length()).map { toKx(v.get(it)) })
        is JSONObject -> JsonObject(v.keys().asSequence().associateWith { toKx(v.get(it)) })
        is Boolean -> JsonPrimitive(v)
        is Number -> JsonPrimitive(v)
        null, JSONObject.NULL -> JsonNull
        else -> JsonPrimitive(v.toString())
    }

    private val LOCAL = listOf("remote", "rev", "dirty", "owner", "share", "viewOnly")

    /** What the server keeps of a home. */
    private fun homeData(h: Home): JsonObject {
        val o = h.toJson()
        LOCAL.forEach { o.remove(it) }
        o.remove("id")
        return toKx(o).jsonObject
    }

    /** A home as the server knows it: its record id. */
    private fun homeRef(context: Context, store: PlantStore, id: String): String {
        val h = store.home(id) ?: return ""
        return h.remote.ifEmpty { (Connect.client(context).prefix ?: "") + h.id }
    }

    /** What the server keeps of a plant: photos as files, its home by record id. */
    private fun plantData(context: Context, store: PlantStore, p: Plant, hashes: MutableMap<String, String>): JsonObject {
        val o = p.toJson()
        LOCAL.forEach { o.remove(it) }
        o.remove("id")
        o.put("homeId", homeRef(context, store, p.homeId))
        o.put("photos", JSONArray(p.photos.mapNotNull { upload(context, store, it, hashes) }))
        val log = o.optJSONArray("log") ?: JSONArray()
        for (i in 0 until log.length()) {
            val e = log.optJSONObject(i) ?: continue
            val photo = e.optString("photo")
            if (photo.isNotEmpty()) e.put("photo", upload(context, store, photo, hashes).orEmpty())
        }
        if (p.parentId.isNotEmpty()) o.put("parentId", store.get(p.parentId)?.let { it.remote.ifEmpty { (Connect.client(context).prefix ?: "") + it.id } }.orEmpty())
        o.put("name", p.name)
        return toKx(o).jsonObject
    }

    private fun shareOf(context: Context, share: String): String =
        if (Sharing.isShared(share)) share else if (share == Sharing.PRIVATE) Sharing.PRIVATE
        else if (PlantsPrefs(context).whoSees == "private") Sharing.PRIVATE else "household"

    private fun pushHomes(context: Context, store: PlantStore): ConnectPush.Result {
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        for (h in store.homes().filter { it.remote.isEmpty() }) {
            records[h.id] = homeData(h)
            shares[h.id] = shareOf(context, h.share)
        }
        return ConnectPush(context, Connect.client(context)).push(HOMES, records) { shares[it] ?: "household" }
    }

    private fun pushPlants(context: Context, store: PlantStore): ConnectPush.Result {
        val hashes = loadHashes(context)
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        for (p in store.all().filter { it.remote.isEmpty() }) {
            records[p.id] = plantData(context, store, p, hashes)
            // a plant follows its home's sharing unless it's set on its own
            val home = store.home(p.homeId)
            shares[p.id] = shareOf(context, p.share.ifEmpty { home?.share.orEmpty() })
        }
        val result = ConnectPush(context, Connect.client(context)).push(PLANTS, records) { shares[it] ?: "household" }
        saveHashes(context, hashes)
        return result
    }

    private class Edit(val remote: String, val rev: Long, val share: String?, val data: () -> JsonObject)

    /**
     * Changes to things that came from the server (yours from another phone, or the household's). The last change wins.
     * Your own carry who they're shared with too (Share with someone); someone else's only their data. Returns each
     * one the server turned down, by name with the reason (they stay changed, and go again next time).
     */
    private fun pushEdits(context: Context, store: PlantStore, kind: String): List<Pair<String, String>> {
        val client = Connect.client(context)
        val hashes = loadHashes(context)
        val refused = ArrayList<Pair<String, String>>()
        val dirty: List<Edit> = when (kind) {
            HOMES -> store.homes().filter { it.remote.isNotEmpty() && it.dirty }.map { h -> Edit(h.remote, h.rev, h.share.takeIf { h.isMine && it.isNotEmpty() }) { homeData(h) } }
            else -> store.all().filter { it.remote.isNotEmpty() && it.dirty && !it.viewOnly }.map { p -> Edit(p.remote, p.rev, p.share.takeIf { p.isMine && it.isNotEmpty() }) { plantData(context, store, p, hashes) } }
        }
        for (e in dirty) {
            val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
                put("lastWins", true)
                put("changes", buildJsonArray {
                    add(buildJsonObject {
                        put("c", kind)
                        put("id", e.remote)
                        put("base", e.rev)
                        if (e.share != null) put("share", e.share)
                        put("deleted", false)
                        put("data", e.data())
                    })
                })
            }).jsonObject
            val result = (answer["results"] as? JsonArray)?.firstOrNull()?.jsonObject
            val newRev = result?.get("rev")?.jsonPrimitive?.longOrNull
            if (result?.get("ok")?.jsonPrimitive?.booleanOrNull == true && newRev != null) {
                when (kind) {
                    HOMES -> store.homes().firstOrNull { it.remote == e.remote }?.let { store.saveHome(it.copy(rev = newRev, dirty = false), touch = false) }
                    else -> store.all().firstOrNull { it.remote == e.remote }?.let { store.save(it.copy(rev = newRev, dirty = false), touch = false) }
                }
            } else result?.get("error")?.jsonPrimitive?.contentOrNull?.let { code ->
                val name = if (kind == HOMES) store.homes().firstOrNull { it.remote == e.remote }?.name
                else store.all().firstOrNull { it.remote == e.remote }?.name
                refused.add(name.orEmpty() to words(context, result?.let { r -> org.plentysoftware.connect.ConnectProblem.of(r, e.remote, kind, "") }, code))
            }
        }
        saveHashes(context, hashes)
        return refused
    }

    // -------------------------------------------------------------------------------------------- down

    /** This phone's id for a home or plant that came from the server (the same each time). */
    internal fun localId(serverId: String) = "s" + ConnectProtocol.b64u(ConnectProtocol.sha256(serverId.toByteArray())).take(22)

    /** A home or plant reference from the server, as this phone's id. */
    private fun localRef(myPrefix: String, ref: String, find: (String) -> String?): String = when {
        ref.isEmpty() -> ""
        ref.startsWith(myPrefix) -> ref.removePrefix(myPrefix)
        else -> find(ref) ?: localId(ref)
    }

    private fun pull(context: Context, store: PlantStore, kinds: List<String>) {
        val client = Connect.client(context)
        val me = client.personId
        val myPrefix = (client.deviceId ?: return).take(12) + "."
        val names = client.people.toMap()
        val hashes = loadHashes(context)
        ConnectPull(context, client, PULL).pull(kinds) { changes ->
            // homes first in each page
            for (ch in changes.sortedBy { if (it.collection == HOMES) 0 else 1 }) {
                if (ch.id.startsWith(myPrefix)) {
                    // one of this phone's own, changed by someone else (watered by the household, or from your other
                    // phone): taken when it's newer than the copy here. This phone's own sends come back the same.
                    ownBack(context, store, ch, myPrefix, hashes)
                    continue
                }
                when (ch.collection) {
                    HOMES -> homeDown(context, store, ch, me, names)
                    PLANTS -> plantDown(context, store, ch, me, names, myPrefix, hashes)
                }
            }
        }
        saveHashes(context, hashes)
    }

    private fun ownBack(context: Context, store: PlantStore, ch: ConnectPull.Change, myPrefix: String, hashes: MutableMap<String, String>) {
        if (ch.deleted || ch.data == null) return
        val id = ch.id.removePrefix(myPrefix)
        val o = JSONObject(ch.data.toString())
        when (ch.collection) {
            HOMES -> {
                val mine = store.home(id)?.takeIf { it.remote.isEmpty() } ?: return
                val theirs = Home.fromJson(o)
                if (theirs.changed <= mine.changed) return
                store.saveHome(theirs.copy(id = id, created = mine.created, remote = "", rev = 0, dirty = false, owner = mine.owner, share = mine.share), touch = false)
            }
            PLANTS -> {
                val mine = store.get(id)?.takeIf { it.remote.isEmpty() } ?: return
                if (o.optLong("changed", 0) <= mine.changed) return
                val theirs = withPhotos(context, store, o, hashes)
                val homeId = localRef(myPrefix, o.optString("homeId")) { ref -> store.homes().firstOrNull { it.remote == ref }?.id }
                val parentId = localRef(myPrefix, o.optString("parentId")) { ref -> store.all().firstOrNull { it.remote == ref }?.id }
                store.save(theirs.copy(id = id, homeId = homeId, parentId = parentId, remote = "", rev = 0, dirty = false, owner = mine.owner,
                    share = mine.share, viewOnly = false), touch = false)
            }
        }
    }

    /** A plant from the server, its photos (file hashes there) fetched and named as this phone's photo files. */
    private fun withPhotos(context: Context, store: PlantStore, o: JSONObject, hashes: MutableMap<String, String>): Plant {
        // photos: downloaded once each (the same file isn't fetched twice)
        val photos = o.optJSONArray("photos")?.let { a -> (0 until a.length()).mapNotNull { download(context, store, a.optString(it), hashes) } } ?: emptyList()
        o.put("photos", JSONArray(photos))
        val log = o.optJSONArray("log")
        if (log != null) for (i in 0 until log.length()) {
            val e = log.optJSONObject(i) ?: continue
            val h = e.optString("photo")
            if (h.isNotEmpty()) e.put("photo", download(context, store, h, hashes).orEmpty())
        }
        return Plant.fromJson(o)
    }

    private fun ownerName(context: Context, owner: String, me: String?, names: Map<String, String>) = when (owner) {
        me -> ""
        "household" -> context.getString(R.string.pl_household)
        else -> names[owner] ?: context.getString(R.string.pl_someone)
    }

    /**
     * Your own home or plant from your other phone that's already here as this phone's own (it came by phone sync before
     * both phones were on the server), and not sent up from here: taken as that one, so it isn't two.
     */
    private fun twin(context: Context, collection: String, localId: String, created: Long, name: String): Boolean {
        val prefix = Connect.client(context).prefix ?: return false
        return prefix + localId !in ConnectPush.sentIds(context, collection) && created > 0 && name.isNotEmpty()
    }

    private fun homeDown(context: Context, store: PlantStore, ch: ConnectPull.Change, me: String?, names: Map<String, String>) {
        var id = localId(ch.id)
        var known = store.home(id)?.takeIf { it.remote == ch.id } ?: store.homes().firstOrNull { it.remote == ch.id }
        if (known == null && ch.owner == me && !ch.deleted && ch.data != null) {
            val o = JSONObject(ch.data.toString())
            known = store.homes().firstOrNull { h ->
                h.isMine && h.remote.isEmpty() && h.created == o.optLong("created") && h.name == o.optString("name") && twin(context, HOMES, h.id, h.created, h.name)
            }
        }
        if (known != null) id = known.id
        if (ch.deleted || ch.data == null) {
            if (known != null) store.forgetHome(id)
            return
        }
        if (known != null && known.dirty) return
        val theirs = Home.fromJson(JSONObject(ch.data.toString()))
        store.saveHome(theirs.copy(id = id, remote = ch.id, rev = ch.rev, dirty = false, owner = ownerName(context, ch.owner, me, names), share = ch.share,
            created = known?.created ?: theirs.created), touch = false)
    }

    private fun plantDown(context: Context, store: PlantStore, ch: ConnectPull.Change, me: String?, names: Map<String, String>, myPrefix: String, hashes: MutableMap<String, String>) {
        var id = localId(ch.id)
        var known = store.get(id)?.takeIf { it.remote == ch.id } ?: store.all().firstOrNull { it.remote == ch.id }
        if (known == null && ch.owner == me && !ch.deleted && ch.data != null) {
            val o = JSONObject(ch.data.toString())
            known = store.all().firstOrNull { p ->
                p.isMine && p.remote.isEmpty() && p.created == o.optLong("created") && p.name == o.optString("name") && twin(context, PLANTS, p.id, p.created, p.name)
            }
        }
        if (known != null) id = known.id
        if (ch.deleted || ch.data == null) {
            if (known != null) store.forget(id)
            return
        }
        if (known != null && known.dirty) return
        val o = JSONObject(ch.data.toString())
        val theirs = withPhotos(context, store, o, hashes)
        val homeId = localRef(myPrefix, o.optString("homeId")) { ref -> store.homes().firstOrNull { it.remote == ref }?.id }
        val parentId = localRef(myPrefix, o.optString("parentId")) { ref -> store.all().firstOrNull { it.remote == ref }?.id }
        store.save(theirs.copy(
            id = id, homeId = homeId, parentId = parentId, remote = ch.id, rev = ch.rev, dirty = false,
            owner = ownerName(context, ch.owner, me, names), share = ch.share,
            viewOnly = ch.owner != me && !Sharing.canEdit(ch.share, ch.owner, me),
        ), touch = false)
    }

    // -------------------------------------------------------------------------------------------- taking your things back

    /** Your homes and plants from an old install or an old phone, made again here as this phone's own (see ConnectRestore). */
    internal class Restore(private val context: Context, private val store: PlantStore, kinds: List<String>) : ConnectRestore.App {
        override val collections = listOf(HOMES, PLANTS).filter { it in kinds }
        private val client = Connect.client(context)
        private val hashes = loadHashes(context)
        private val made = HashSet<String>()
        private val byOldId = HashMap<String, String>() // a plant's record id on the old phone -> its id here

        override fun isHere(change: ConnectPull.Change, localId: String) = when (change.collection) {
            HOMES -> store.home(localId) != null
            else -> store.get(localId) != null
        }

        override fun restore(change: ConnectPull.Change): String? = try {
            val data = change.data
            if (data == null) null else {
                val o = JSONObject(data.toString())
                when (change.collection) {
                    HOMES -> {
                        val h = Home.fromJson(o)
                        val same = store.homes().firstOrNull { it.isMine && it.remote.isEmpty() && it.name.equals(h.name, true) }
                        if (same != null) same.id else {
                            val x = h.copy(id = java.util.UUID.randomUUID().toString(), remote = "", rev = 0, dirty = false, owner = "", share = change.share)
                            store.saveHome(x, touch = false)
                            made.add(x.id)
                            x.id
                        }
                    }
                    PLANTS -> {
                        val photos = o.optJSONArray("photos")?.let { a -> (0 until a.length()).mapNotNull { download(context, store, a.optString(it), hashes) } } ?: emptyList()
                        o.put("photos", JSONArray(photos))
                        val log = o.optJSONArray("log")
                        if (log != null) for (i in 0 until log.length()) log.optJSONObject(i)?.let { e ->
                            val h = e.optString("photo")
                            if (h.isNotEmpty()) e.put("photo", download(context, store, h, hashes).orEmpty())
                        }
                        val p = Plant.fromJson(o)
                        val homeRef = o.optString("homeId")
                        val homeId = if (homeRef.isEmpty()) "" else ConnectRestore.localIdOf(client, homeRef) ?: store.homes().firstOrNull { it.remote == homeRef }?.id ?: ""
                        // the plant a cutting came from: moved already (named with this phone's prefix), made earlier in this
                        // restore, or one that came down from the server
                        val parentRef = o.optString("parentId")
                        val parentId = if (parentRef.isEmpty()) "" else ConnectRestore.localIdOf(client, parentRef)
                            ?: byOldId[parentRef] ?: store.all().firstOrNull { it.remote == parentRef }?.id ?: ""
                        val same = store.all().firstOrNull { it.isMine && it.remote.isEmpty() && it.name.equals(p.name, true) && it.scientific == p.scientific && it.created == p.created }
                        if (same != null) same.id.also { byOldId[change.id] = it } else {
                            val x = p.copy(id = java.util.UUID.randomUUID().toString(), homeId = homeId, parentId = parentId, remote = "", rev = 0, dirty = false,
                                owner = "", share = change.share, viewOnly = false)
                            store.save(x, touch = false)
                            made.add(x.id)
                            byOldId[change.id] = x.id
                            x.id
                        }
                    }
                    else -> null
                }
            }
        } finally {
            saveHashes(context, hashes)
        }

        override fun discard(change: ConnectPull.Change, localId: String) {
            if (localId !in made) return
            when (change.collection) {
                HOMES -> store.forgetHome(localId)
                PLANTS -> store.forget(localId)
            }
        }
    }

    // -------------------------------------------------------------------------------------------- deletes

    private fun pendingFile(context: Context) = File(context.filesDir, "plants_remote_deletes.txt")

    /** Something that came from the server and was deleted here: deleted on the server at the next sync. */
    fun deleteRemote(context: Context, collection: String, serverId: String) {
        if (serverId.isEmpty()) return
        synchronized(this) { pendingFile(context).appendText("$collection $serverId\n") }
        maybeSync(context, force = true)
        org.plentysoftware.sync.PlentySync.soon(context)
    }

    private fun pushDeletes(context: Context) {
        val f = pendingFile(context)
        val lines = synchronized(this) { if (f.exists()) f.readLines().filter { it.isNotBlank() }.distinct() else emptyList() }
        if (lines.isEmpty()) return
        Connect.client(context).call("POST", "/api/v1/sync", buildJsonObject {
            put("lastWins", true)
            put("changes", buildJsonArray {
                for (l in lines) add(buildJsonObject {
                    put("c", l.substringBefore(' '))
                    put("id", l.substringAfter(' '))
                    put("base", 0)
                    put("deleted", true)
                })
            })
        })
        synchronized(this) {
            val now = if (f.exists()) f.readLines().filter { it.isNotBlank() && it !in lines } else emptyList()
            if (now.isEmpty()) f.delete() else f.writeText(now.joinToString("\n", postfix = "\n"))
        }
    }
}
