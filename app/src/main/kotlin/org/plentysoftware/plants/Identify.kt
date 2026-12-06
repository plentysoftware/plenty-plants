package org.plentysoftware.plants

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileInputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.MappedByteBuffer
import java.nio.channels.FileChannel

/** A photo for a scan and which part of the plant it shows ("auto", "leaf", "flower", "fruit", "bark", "habit"). */
class ScanPhoto(val file: File, val organ: String = "auto")

/** One possible plant, with what each source thought of it (0 to 1). */
class Candidate(val scientific: String, var common: String, var family: String) {
    val scores = LinkedHashMap<String, Double>()
    val best get() = scores.values.maxOrNull() ?: 0.0
    /** Sources agreeing count for more than one sure source. */
    val rank get() = best + 0.15 * (scores.size - 1)

    fun toJson(): JSONObject = JSONObject().put("scientific", scientific).put("common", common).put("family", family)
        .put("scores", JSONObject(scores as Map<*, *>))

    companion object {
        fun fromJson(o: JSONObject) = Candidate(o.optString("scientific"), o.optString("common"), o.optString("family")).apply {
            o.optJSONObject("scores")?.let { s -> s.keys().forEach { scores[it] = s.optDouble(it) } }
        }
    }
}

/**
 * Identify: asks each switched-on source in turn and merges what they say by scientific name. This phone's model
 * runs offline; online sources get only the photos (and the part of the plant), nothing else.
 */
object Identify {
    class Outcome(val candidates: List<Candidate>, val used: List<String>, val problems: List<String>)

    fun run(c: Context, photos: List<ScanPhoto>): Outcome {
        val found = LinkedHashMap<String, Candidate>()
        val used = ArrayList<String>()
        val problems = ArrayList<String>()
        fun add(source: String, sci: String, common: String, family: String, score: Double) {
            val name = sci.trim()
            if (name.isEmpty() || score <= 0.0) return
            val key = Library.clean(name)
            val cand = found.getOrPut(key) { Candidate(name, common, family) }
            if (cand.common.isEmpty()) cand.common = common
            if (cand.family.isEmpty()) cand.family = family
            cand.scores[source] = maxOf(cand.scores[source] ?: 0.0, score)
        }
        for (s in Sources.active(c, Sources.IDENTIFY)) {
            try {
                when {
                    s.id == Sources.ID_PHONE -> {
                        val got = OnPhone.identify(c, photos) ?: continue
                        used.add(s.name)
                        got.forEach { (sci, p) -> add(s.name, sci, "", "", p) }
                    }
                    s.id == Sources.ID_SERVER -> {
                        val got = server(c, photos) ?: continue
                        used.add(s.name)
                        got.forEach { add(s.name, it.scientific, it.common, it.family, it.best) }
                    }
                    s.id == Sources.ID_PLANTNET -> {
                        val key = Sources.plantNetKey(c)
                        if (key.isEmpty()) continue
                        used.add(s.name)
                        plantNet(PLANTNET, key, photos).forEach { add(s.name, it.scientific, it.common, it.family, it.best) }
                    }
                    s.kind == Sources.KIND_PLANTNET -> {
                        used.add(s.name)
                        plantNet(s.url.ifEmpty { PLANTNET }, s.key, photos).forEach { add(s.name, it.scientific, it.common, it.family, it.best) }
                    }
                    s.kind == Sources.KIND_PLANTID -> {
                        used.add(s.name)
                        plantId(s.key, photos).forEach { add(s.name, it.scientific, it.common, it.family, it.best) }
                    }
                }
            } catch (e: Exception) {
                problems.add(s.name + ": " + (e.message ?: e.javaClass.simpleName))
            }
        }
        // common names from the care library where a source didn't give one
        for (cand in found.values) {
            if (cand.common.isEmpty()) Library.find(c, cand.scientific)?.let { e ->
                if (Library.clean(e.sci) == Library.clean(cand.scientific) || Library.clean(cand.scientific).startsWith(Library.clean(e.sci))) cand.common = e.name
            }
        }
        val list = found.values.sortedByDescending { it.rank }.take(6)
        return Outcome(list, used, problems)
    }

    const val PLANTNET = "https://my-api.plantnet.org"

    /** Pl@ntNet's identify (or a server that answers the same way). */
    fun plantNet(base: String, key: String, photos: List<ScanPhoto>): List<Candidate> {
        if (photos.isEmpty()) return emptyList()
        val url = base.trimEnd('/') + "/v2/identify/all?lang=en&nb-results=6&include-related-images=false" + (if (key.isNotEmpty()) "&api-key=" + Net.enc(key) else "")
        val fields = photos.take(5).map { "organs" to it.organ }
        val files = photos.take(5).map { "images" to it.file }
        val o = JSONObject(Net.postMultipart(url, fields, files))
        val a = o.optJSONArray("results") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val r = a.optJSONObject(i) ?: return@mapNotNull null
            val sp = r.optJSONObject("species") ?: return@mapNotNull null
            val common = sp.optJSONArray("commonNames")?.optString(0).orEmpty()
            Candidate(sp.optString("scientificNameWithoutAuthor"), common, sp.optJSONObject("family")?.optString("scientificNameWithoutAuthor").orEmpty())
                .apply { scores["x"] = r.optDouble("score", 0.0) }
        }
    }

    /** Plant.id by Kindwise (needs your own key). */
    fun plantId(key: String, photos: List<ScanPhoto>): List<Candidate> {
        val body = JSONObject().put("images", JSONArray(photos.take(5).map { base64(it.file) })).put("similar_images", false)
        val o = JSONObject(Net.postJson("https://plant.id/api/v3/identification?details=common_names,taxonomy", body.toString(), mapOf("Api-Key" to key)))
        val a = o.optJSONObject("result")?.optJSONObject("classification")?.optJSONArray("suggestions") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val s = a.optJSONObject(i) ?: return@mapNotNull null
            val d = s.optJSONObject("details")
            Candidate(s.optString("name"), d?.optJSONArray("common_names")?.optString(0).orEmpty(), d?.optJSONObject("taxonomy")?.optString("family").orEmpty())
                .apply { scores["x"] = s.optDouble("probability", 0.0) }
        }
    }

    /** Your Plenty Connect server's identifier, when it has one (a bigger model, still at home). Null when it hasn't. */
    private fun server(c: Context, photos: List<ScanPhoto>): List<Candidate>? {
        val client = Connect.client(c)
        if (!client.isJoined) return null
        val body = kotlinx.serialization.json.buildJsonObject {
            put("images", kotlinx.serialization.json.JsonArray(photos.take(5).map { kotlinx.serialization.json.JsonPrimitive(base64(it.file)) }))
            put("organs", kotlinx.serialization.json.JsonArray(photos.take(5).map { kotlinx.serialization.json.JsonPrimitive(it.organ) }))
        }
        val answer = try {
            client.call("POST", "/api/v1/plants/identify", body)
        } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
            // not set up there (or an older server): quietly left out. Anything else is said in plain words
            if (ServerWords.notThere(e)) return null
            throw java.io.IOException(ServerWords.problem(c, e))
        } catch (_: Exception) {
            return null
        }
        val o = JSONObject(answer.toString())
        val a = o.optJSONArray("results") ?: return null
        return (0 until a.length()).mapNotNull { i ->
            val r = a.optJSONObject(i) ?: return@mapNotNull null
            Candidate(r.optString("scientific"), r.optString("common"), r.optString("family")).apply { scores["x"] = r.optDouble("score", 0.0) }
        }
    }

    fun base64(f: File): String {
        val bmp = PlantStore.loadUpright(f, 1280) ?: return ""
        val out = ByteArrayOutputStream()
        bmp.compress(Bitmap.CompressFormat.JPEG, 85, out)
        return Base64.encodeToString(out.toByteArray(), Base64.NO_WRAP)
    }

    /** A photo made smaller for sending (online sources don't need 12 megapixels). */
    fun forSending(c: Context, f: File): File {
        val bmp = PlantStore.loadUpright(f, 1280) ?: return f
        val out = File(c.cacheDir, "send-" + f.name.substringBeforeLast('.') + ".jpg")
        out.outputStream().use { bmp.compress(Bitmap.CompressFormat.JPEG, 85, it) }
        return out
    }
}

/**
 * The identifier that runs on this phone: Iris 9 by Bruno Paiva (CC BY 4.0), a MobileNetV3 model trained on
 * 1,569 species from GBIF, iNaturalist and Wikimedia Commons photos, including plants in pots indoors. No network.
 */
object OnPhone {
    private const val SIZE = 320
    private const val LOAD = 366
    private const val SOURCE = 448

    @Volatile
    private var interpreter: org.tensorflow.lite.Interpreter? = null
    private var labels: List<String> = emptyList()
    private var names: Map<String, String> = emptyMap()
    private val lock = Any()

    fun available(c: Context) = try {
        c.assets.openFd("iris/plants.tflite").use { true }
    } catch (_: Exception) {
        false
    }

    private fun load(c: Context): org.tensorflow.lite.Interpreter? {
        interpreter?.let { return it }
        synchronized(lock) {
            interpreter?.let { return it }
            val fd = c.assets.openFd("iris/plants.tflite")
            val model: MappedByteBuffer = FileInputStream(fd.fileDescriptor).channel.map(FileChannel.MapMode.READ_ONLY, fd.startOffset, fd.declaredLength)
            labels = c.assets.open("iris/labels.txt").bufferedReader().readLines().map { it.trim() }.filter { it.isNotEmpty() }
            names = try {
                val sp = JSONObject(c.assets.open("iris/model.json").bufferedReader().use { it.readText() }).optJSONObject("species")
                sp?.keys()?.asSequence()?.associateWith { sp.optString(it) } ?: emptyMap()
            } catch (_: Exception) {
                emptyMap()
            }
            val i = org.tensorflow.lite.Interpreter(model, org.tensorflow.lite.Interpreter.Options().setNumThreads(4))
            interpreter = i
            return i
        }
    }

    /** The likeliest species for the photos (averaged over them), best first, or null if the model isn't here. */
    fun identify(c: Context, photos: List<ScanPhoto>): List<Pair<String, Double>>? {
        if (!available(c) || photos.isEmpty()) return null
        val net = load(c) ?: return null
        val sums = DoubleArray(labels.size)
        var n = 0
        for (p in photos.take(5)) {
            val bmp = PlantStore.loadUpright(p.file, 1600) ?: continue
            val input = prepare(bmp)
            val out = Array(1) { FloatArray(labels.size) }
            synchronized(lock) { net.run(input, out) }
            for (i in labels.indices) sums[i] += out[0][i].toDouble()
            n++
        }
        if (n == 0) return emptyList()
        return labels.indices.sortedByDescending { sums[it] }.take(5).map { i ->
            val id = labels[i]
            (names[id] ?: id.replace('-', ' ').replaceFirstChar { it.uppercase() }) to sums[i] / n
        }.filter { it.second >= 0.03 }
    }

    /** The model's recipe: centre square, down to 448 if bigger, 366 across, then the middle 320. Values 0–255. */
    private fun prepare(src: Bitmap): ByteBuffer {
        val side = minOf(src.width, src.height)
        var sq = Bitmap.createBitmap(src, (src.width - side) / 2, (src.height - side) / 2, side, side)
        if (sq.width > SOURCE) sq = scale(sq, SOURCE)
        val loaded = scale(sq, LOAD)
        val off = (LOAD - SIZE) / 2
        val crop = Bitmap.createBitmap(loaded, off, off, SIZE, SIZE)
        val buf = ByteBuffer.allocateDirect(4 * SIZE * SIZE * 3).order(ByteOrder.nativeOrder())
        val px = IntArray(SIZE * SIZE)
        crop.getPixels(px, 0, SIZE, 0, 0, SIZE, SIZE)
        for (v in px) {
            buf.putFloat(((v shr 16) and 0xFF).toFloat())
            buf.putFloat(((v shr 8) and 0xFF).toFloat())
            buf.putFloat((v and 0xFF).toFloat())
        }
        buf.rewind()
        return buf
    }

    private fun scale(b: Bitmap, size: Int): Bitmap {
        val out = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        Canvas(out).drawBitmap(b, Rect(0, 0, b.width, b.height), Rect(0, 0, size, size), Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG))
        return out
    }
}
