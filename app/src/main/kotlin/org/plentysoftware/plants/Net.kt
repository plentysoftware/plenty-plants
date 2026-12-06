package org.plentysoftware.plants

import org.plentysoftware.PlentyNet
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.util.UUID

/**
 * The few web requests Plenty Plants makes, only to the sources you have switched on (all off to start with): https
 * everywhere, or plain http to an address on your own network (a self-hosted server). Nothing about you is sent, only
 * what each request needs. Call from a background thread (an address's name may be looked up first).
 */
object Net {
    private const val TIMEOUT = 25_000
    private const val MAX = 8 * 1024 * 1024
    private const val MAX_REDIRECTS = 5
    private const val AGENT = "PlentyPlants (+https://github.com/plentysoftware/plenty-plants)"

    class HttpError(val code: Int, message: String) : IOException(message)

    fun enc(s: String): String = URLEncoder.encode(s, "UTF-8")

    /**
     * A connection to [url], checked first: https, or plain http only to an address on your own network (a name is
     * looked up, and every address it has must be at home). Redirects are followed here, each one checked the same
     * way, so a server at home can't send the request (and a key) on to the internet in plain http. Only GETs are
     * redirected; a POST that's redirected is an error.
     */
    private fun open(url: String, method: String, headers: Map<String, String>): HttpURLConnection {
        var at = url
        repeat(MAX_REDIRECTS + 1) {
            if (!PlentyNet.safeToConnect(at)) throw IOException("Only https addresses (or ones on your own network) can be used")
            val c = URL(at).openConnection() as HttpURLConnection
            c.requestMethod = method
            c.connectTimeout = TIMEOUT
            c.readTimeout = 60_000
            c.instanceFollowRedirects = false
            c.setRequestProperty("User-Agent", AGENT)
            c.setRequestProperty("Accept", "application/json")
            headers.forEach { (k, v) -> c.setRequestProperty(k, v) }
            if (method != "GET") return c
            val code = c.responseCode
            if (code !in 300..399 || code == 304) return c
            val next = c.getHeaderField("Location")
            c.disconnect()
            if (next.isNullOrBlank()) throw IOException("HTTP $code")
            at = URL(URL(at), next).toString()
        }
        throw IOException("Too many redirects")
    }

    private fun read(c: HttpURLConnection): String {
        val code = c.responseCode
        val stream = if (code in 200..299) c.inputStream else c.errorStream
        val out = ByteArrayOutputStream()
        stream?.use { s ->
            val buf = ByteArray(16 * 1024)
            while (true) {
                val n = s.read(buf)
                if (n < 0) break
                out.write(buf, 0, n)
                if (out.size() > MAX) throw IOException("The answer was too big")
            }
        }
        val text = out.toString("UTF-8")
        if (code !in 200..299) throw HttpError(code, "HTTP $code" + text.take(200).let { if (it.isBlank()) "" else ": $it" })
        return text
    }

    fun get(url: String, headers: Map<String, String> = emptyMap()): String {
        val c = open(url, "GET", headers)
        try {
            return read(c)
        } finally {
            c.disconnect()
        }
    }

    fun postJson(url: String, body: String, headers: Map<String, String> = emptyMap()): String {
        val c = open(url, "POST", headers + ("Content-Type" to "application/json"))
        c.doOutput = true
        try {
            c.outputStream.use { it.write(body.toByteArray()) }
            return read(c)
        } finally {
            c.disconnect()
        }
    }

    /** A form with fields and files (Pl@ntNet's images and organs). */
    fun postMultipart(url: String, fields: List<Pair<String, String>>, files: List<Pair<String, File>>, headers: Map<String, String> = emptyMap()): String {
        val boundary = "----plenty" + UUID.randomUUID().toString().replace("-", "")
        val c = open(url, "POST", headers + ("Content-Type" to "multipart/form-data; boundary=$boundary"))
        c.doOutput = true
        try {
            c.outputStream.use { out ->
                for ((k, v) in fields) {
                    out.write("--$boundary\r\nContent-Disposition: form-data; name=\"$k\"\r\n\r\n$v\r\n".toByteArray())
                }
                for ((k, f) in files) {
                    out.write("--$boundary\r\nContent-Disposition: form-data; name=\"$k\"; filename=\"${f.name}\"\r\nContent-Type: image/jpeg\r\n\r\n".toByteArray())
                    f.inputStream().use { it.copyTo(out) }
                    out.write("\r\n".toByteArray())
                }
                out.write("--$boundary--\r\n".toByteArray())
            }
            return read(c)
        } finally {
            c.disconnect()
        }
    }

    /** A file from the web (a model download), written to [dest] only once it has all arrived. */
    fun download(url: String, dest: File, onProgress: (Long, Long) -> Unit = { _, _ -> }) {
        val c = open(url, "GET", emptyMap())
        try {
            val code = c.responseCode
            if (code !in 200..299) throw HttpError(code, "HTTP $code")
            val total = c.contentLengthLong
            val part = File(dest.parentFile, dest.name + ".part")
            part.outputStream().use { out ->
                c.inputStream.use { s ->
                    val buf = ByteArray(64 * 1024)
                    var got = 0L
                    while (true) {
                        val n = s.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        got += n
                        onProgress(got, total)
                    }
                }
            }
            if (!part.renameTo(dest)) {
                dest.delete()
                part.renameTo(dest)
            }
        } finally {
            c.disconnect()
        }
    }
}
