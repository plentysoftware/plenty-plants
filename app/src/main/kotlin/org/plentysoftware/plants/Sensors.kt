package org.plentysoftware.plants

import android.content.Context
import org.json.JSONObject
import org.plentysoftware.connect.Connect

/**
 * Soil moisture sensors from Home Assistant, through your Plenty Connect server (it holds Home Assistant's address and
 * token for the whole household, as it does for Plenty To Do). Readings are kept for 15 minutes.
 */
object Sensors {
    class Sensor(val entity: String, val name: String, val value: Int, val at: Long)

    private const val FRESH = 15 * 60_000L
    private fun prefs(c: Context) = c.getSharedPreferences("plenty_plants_sensors", Context.MODE_PRIVATE)

    /** Why there are no sensors (not joined, the server has no Home Assistant, the server needs an update), or null. */
    @Volatile
    var problem: String? = null
        private set

    fun cached(c: Context): List<Sensor> = try {
        val o = JSONObject(prefs(c).getString("last", "{}") ?: "{}")
        val a = o.optJSONArray("sensors")
        (0 until (a?.length() ?: 0)).mapNotNull { i ->
            a!!.optJSONObject(i)?.let { Sensor(it.optString("entity"), it.optString("name"), it.optInt("value"), it.optLong("at")) }
        }
    } catch (_: Exception) {
        emptyList()
    }

    /** The household's soil moisture sensors, fresh if the last look is over 15 minutes old. Background only. */
    fun all(c: Context, force: Boolean = false): List<Sensor> {
        val client = Connect.client(c)
        if (!client.isJoined) {
            problem = c.getString(R.string.pl_sensors_not_joined)
            return emptyList()
        }
        val last = prefs(c).getLong("at", 0)
        if (!force && System.currentTimeMillis() - last < FRESH) return cached(c)
        return try {
            val o = JSONObject(client.call("GET", "/api/v1/plants/sensors", null).toString())
            val a = o.optJSONArray("sensors")
            val now = System.currentTimeMillis()
            val list = (0 until (a?.length() ?: 0)).mapNotNull { i ->
                a!!.optJSONObject(i)?.let { Sensor(it.optString("entity"), it.optString("name").ifEmpty { it.optString("entity") }, it.optDouble("value", 0.0).toInt(), now) }
            }
            prefs(c).edit().putString("last", o.toString()).putLong("at", now).apply()
            problem = if (list.isEmpty()) c.getString(R.string.pl_sensors_none) else null
            list
        } catch (e: Exception) {
            val ce = e as? org.plentysoftware.connect.ConnectClient.ConnectException
            problem = when {
                ce != null && ServerWords.notThere(ce) -> c.getString(R.string.pl_sensors_server_update)
                ce?.code == "ha-access" || ce?.status == 403 -> c.getString(R.string.pl_sensors_ha_access)
                ce != null && ce.code != "unreachable" -> ServerWords.problem(c, ce)
                else -> c.getString(R.string.pl_sensors_cant_reach)
            }
            cached(c)
        }
    }

    /** Readings by sensor, for the care schedule (only sensors some plant uses). */
    fun readings(c: Context, plants: List<Plant>): Map<String, Int> {
        if (plants.none { it.sensor.isNotEmpty() }) return emptyMap()
        return all(c).associate { it.entity to it.value }
    }
}
