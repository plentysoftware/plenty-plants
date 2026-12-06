package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import java.io.File

/**
 * AI write-ups, off to start with. When switched on they use what you set up: an OpenAI-style API (OpenAI, Gemini,
 * OpenRouter, or Ollama and LM Studio on your own computer), Anthropic's API, or your Plenty Connect server. Only the
 * facts of the diagnosis and one photo are sent, and only when you open a diagnosis with write-ups on.
 */
object Ai {
    /** An answer in plain words, or null (not set up, or it failed: the rest of the app doesn't need it). */
    fun ask(c: Context, prompt: String, photo: File?): String? = try {
        when (Sources.Ai.kind(c)) {
            Sources.Ai.OPENAI -> openAi(c, prompt, photo)
            Sources.Ai.ANTHROPIC -> anthropic(c, prompt, photo)
            Sources.Ai.SERVER -> server(c, prompt, photo)
            else -> null
        }?.trim()?.takeIf { it.isNotEmpty() }
    } catch (_: Exception) {
        null
    }

    /** Tries the set-up with a tiny question: null if it worked, or what went wrong. */
    fun test(c: Context): String? = try {
        val answer = when (Sources.Ai.kind(c)) {
            Sources.Ai.OPENAI -> openAi(c, "Reply with the single word: ready", null)
            Sources.Ai.ANTHROPIC -> anthropic(c, "Reply with the single word: ready", null)
            Sources.Ai.SERVER -> server(c, "Reply with the single word: ready", null)
            else -> null
        }
        if (answer.isNullOrBlank()) c.getString(R.string.pl_ai_no_answer) else null
    } catch (e: Exception) {
        e.message ?: e.javaClass.simpleName
    }

    private fun openAi(c: Context, prompt: String, photo: File?): String? {
        val base = Sources.Ai.url(c).ifEmpty { "https://api.openai.com/v1" }.trimEnd('/')
        val url = if (base.endsWith("/chat/completions")) base else "$base/chat/completions"
        val content = JSONArray().put(JSONObject().put("type", "text").put("text", prompt))
        if (photo != null) content.put(JSONObject().put("type", "image_url").put("image_url", JSONObject().put("url", "data:image/jpeg;base64," + Identify.base64(photo))))
        val body = JSONObject().put("model", Sources.Ai.model(c)).put("max_tokens", 500)
            .put("messages", JSONArray().put(JSONObject().put("role", "user").put("content", content)))
        val key = Sources.Ai.key(c)
        val o = JSONObject(Net.postJson(url, body.toString(), if (key.isNotEmpty()) mapOf("Authorization" to "Bearer $key") else emptyMap()))
        return o.optJSONArray("choices")?.optJSONObject(0)?.optJSONObject("message")?.optString("content")
    }

    private fun anthropic(c: Context, prompt: String, photo: File?): String? {
        val content = JSONArray()
        if (photo != null) content.put(JSONObject().put("type", "image").put("source",
            JSONObject().put("type", "base64").put("media_type", "image/jpeg").put("data", Identify.base64(photo))))
        content.put(JSONObject().put("type", "text").put("text", prompt))
        val body = JSONObject().put("model", Sources.Ai.model(c)).put("max_tokens", 500)
            .put("messages", JSONArray().put(JSONObject().put("role", "user").put("content", content)))
        val base = Sources.Ai.url(c).ifEmpty { "https://api.anthropic.com" }.trimEnd('/')
        val o = JSONObject(Net.postJson("$base/v1/messages", body.toString(),
            mapOf("x-api-key" to Sources.Ai.key(c), "anthropic-version" to "2023-06-01")))
        val a = o.optJSONArray("content") ?: return null
        return (0 until a.length()).mapNotNull { a.optJSONObject(it) }.filter { it.optString("type") == "text" }.joinToString("\n") { it.optString("text") }
    }

    /** Your Plenty Connect server's AI (when the server has one set up). */
    private fun server(c: Context, prompt: String, photo: File?): String? {
        val client = Connect.client(c)
        if (!client.isJoined) throw IllegalStateException(c.getString(R.string.pl_ai_not_joined))
        val body = kotlinx.serialization.json.buildJsonObject {
            put("prompt", kotlinx.serialization.json.JsonPrimitive(prompt))
            if (photo != null) put("image", kotlinx.serialization.json.JsonPrimitive(Identify.base64(photo)))
        }
        val o = try {
            JSONObject(client.call("POST", "/api/v1/plants/ai", body).toString())
        } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
            throw java.io.IOException(if (ServerWords.notThere(e)) c.getString(R.string.pl_server_no_ai) else ServerWords.problem(c, e))
        }
        return o.optString("text")
    }
}
