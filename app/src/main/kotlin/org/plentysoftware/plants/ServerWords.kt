package org.plentysoftware.plants

import android.content.Context
import org.plentysoftware.connect.ConnectClient

/** What the Plenty Connect server's answers for Plants mean, in plain words (server 0.20.0's new ones too). */
object ServerWords {
    /** Not on this server: an older server, or nothing set up there for it (left out quietly where that's fine). */
    fun notThere(e: ConnectClient.ConnectException) = e.status == 404 || e.code == "not-found" || e.code == "not-set-up"

    fun problem(c: Context, e: ConnectClient.ConnectException): String = when (e.code) {
        // 0.20.0: everyone gets their fair share of the household's identifications and AI
        "slow" -> c.getString(R.string.pl_server_slow)
        "plantnet-limit" -> c.getString(R.string.pl_server_plantnet_limit)
        "plantnet-key", "plantnet" -> c.getString(R.string.pl_server_plantnet)
        "ha-access" -> c.getString(R.string.pl_sensors_ha_access)
        "ai" -> c.getString(R.string.pl_server_ai_failed)
        "unreachable" -> c.getString(R.string.pl_server_unreachable)
        "update-app" -> c.getString(R.string.pl_server_update_app)
        "box" -> c.getString(R.string.pl_server_rejoin)
        else -> e.message?.takeIf { it.isNotBlank() } ?: c.getString(R.string.pl_server_unreachable)
    }
}
