package org.plentysoftware.plants

import kotlinx.serialization.json.jsonPrimitive
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.settings.PlentySettingsRules

/** 0.20.0: phone sync records, units from Format, settings that travel (and those that never do). */
class Plants020Test {
    private val hashA = "A".repeat(43)
    private val hashB = "b_-" + "x".repeat(40)

    @Test
    fun plantRecordHasNoPhoneOnlyFields() {
        val p = Plant(
            id = "local1", name = "Monstera", homeId = "h1", spotId = "s1", photos = listOf("one.jpg", "two.jpg", "gone.jpg"),
            log = listOf(LogEntry(kind = LogEntry.PHOTO, photo = "two.jpg"), LogEntry(kind = LogEntry.WATER)),
            remote = "abc.local1", rev = 7, dirty = true, owner = "", share = "household", changed = 123,
        )
        val names = mapOf("one.jpg" to hashA, "two.jpg" to hashB)
        val r = PlantsSyncData.plant(p) { names[it] }
        for (k in listOf("id", "remote", "rev", "dirty", "owner", "share", "viewOnly")) assertFalse(k, r.containsKey(k))
        assertEquals("h1", r["homeId"]!!.jsonPrimitive.content)
        val o = JSONObject(r.toString())
        // a photo that isn't here is left out; journal photos are named by hash too
        assertEquals(2, o.getJSONArray("photos").length())
        assertEquals(hashA, o.getJSONArray("photos").getString(0))
        assertEquals(hashB, o.getJSONArray("log").getJSONObject(0).getString("photo"))
        assertEquals(listOf(hashA, hashB), PlantsSyncData.photoHashes(o))
        assertEquals(123L, o.getLong("changed"))
    }

    @Test
    fun plantFromOtherPhoneKeepsWhatOnlyThisPhoneKnows() {
        val o = JSONObject(PlantsSyncData.plant(Plant(name = "Fern", photos = listOf("x.jpg"), changed = 55)) { hashA }.toString())
        o.getJSONArray("photos").put("../../evil")
        val old = Plant(id = "here", name = "Old", remote = "dev.here", rev = 3, share = "private")
        val p = PlantsSyncData.plantFrom(o, "here", old) { h -> "local-$h.jpg" }
        assertEquals("here", p.id)
        assertEquals("Fern", p.name)
        assertEquals(listOf("local-$hashA.jpg"), p.photos) // not a hash: never a file name
        assertEquals("dev.here", p.remote)
        assertEquals(3L, p.rev)
        assertTrue(p.dirty) // on Plenty Connect: goes up too
        assertEquals("private", p.share)
        assertEquals(55L, p.changed)
        val fresh = PlantsSyncData.plantFrom(o, "new", null) { it }
        assertEquals("", fresh.remote)
        assertFalse(fresh.dirty)
    }

    @Test
    fun recordReadsBackTheSame() {
        // what's written from the other phone and read back here is the same record (no endless echo)
        val names = HashMap<String, String>()
        val p = Plant(name = "Pothos", photos = listOf("p.jpg"), homeId = "h", changed = 9)
        val first = PlantsSyncData.plant(p) { hashA }
        val written = PlantsSyncData.plantFrom(JSONObject(first.toString()), "id2", null) { h -> PhotoNames.waiting(h).also { names[it] = h } }
        val again = PlantsSyncData.plant(written) { PhotoNames.hashIn(it) }
        assertEquals(first, again)
        val h = Home(name = "Home", spots = listOf(Spot(name = "Lounge")), created = 1, changed = 2)
        val hr = PlantsSyncData.home(h)
        assertEquals(hr, PlantsSyncData.home(PlantsSyncData.homeFrom(JSONObject(hr.toString()), "other", null)))
    }

    @Test
    fun homeKeepsChanged() {
        val h = Home(name = "Desk", created = 10, changed = 20)
        assertEquals(20L, Home.fromJson(h.toJson()).changed)
        // an older home without "changed" takes when it was made
        val old = h.toJson().apply { remove("changed") }
        assertEquals(10L, Home.fromJson(old).changed)
    }

    @Test
    fun waitingPhotoNames() {
        assertEquals("$hashA.jpg", PhotoNames.waiting(hashA))
        assertEquals(hashA, PhotoNames.hashIn("$hashA.jpg"))
        assertNull(PhotoNames.hashIn("3f2a9c1e-1111-2222-3333-444455556666.jpg"))
        assertNull(PhotoNames.hashIn(hashA))
    }

    @Test
    fun units() {
        assertEquals(33, Units.deg(33.0, false))
        assertEquals(91, Units.deg(33.0, true))
        assertEquals(50, Units.deg(10.0, true))
        assertEquals("0.2", Units.inches(6.0))
        assertEquals("1.0", Units.inches(25.4))
    }

    @Test
    fun settingsFilesHaveEveryDefault() {
        val d = PlantsPrefs.DEFAULTS
        assertEquals(true, d["remind"])
        assertEquals(420, d["remind_at"])
        assertEquals(0L, d["away_until"])
        assertFalse("this phone's own", d.containsKey("home"))
        val s = Sources.defaults()
        for (id in Sources.ONLINE) assertEquals(id, false, s["on_$id"])
        for (id in Sources.ON_PHONE) assertEquals(id, true, s["on_$id"])
        assertEquals(false, s["ai_on"])
        // keys and the sources you add never travel
        for (k in listOf("custom", "plantnet_key", "ai_key", "ai_url")) assertFalse(k, s.containsKey(k))
        assertTrue(PlentySettingsRules.isSecret("plantnet_key"))
        assertTrue(PlentySettingsRules.isSecret("ai_url"))
        assertTrue("this phone only", PlentySettingsRules.isThisPhoneOnly("was_set_020"))
    }

    @Test
    fun aFileCanOnlyMakeThingsMorePrivate() {
        PlentySettingsRules.appTextRules = PlantsPrefs.TEXT_RULES + Sources.TEXT_RULES
        val guarded = mapOf("ai_on" to false, "on_weather-openmeteo" to false, "who_sees" to "private")
        val defaults = PlantsPrefs.DEFAULTS + Sources.defaults()
        val incoming = mapOf(
            "ai_on" to PlentySettingsRules.Value.Bool(true),
            "on_weather-openmeteo" to PlentySettingsRules.Value.Bool(true),
            "who_sees" to PlentySettingsRules.Value.Text("household"),
            "sort" to PlentySettingsRules.Value.Text("name"),
            "ai_kind" to PlentySettingsRules.Value.Text("somewhere-else"),
            "order_identify" to PlentySettingsRules.Value.Text("id-phone,id-plantnet"),
        )
        val now = mapOf<String, Any?>("ai_on" to false, "on_weather-openmeteo" to false, "who_sees" to "private")
        val took = PlentySettingsRules.accept(now, incoming, defaults = defaults, guarded = guarded)
        assertFalse(took.containsKey("ai_on"))
        assertFalse(took.containsKey("on_weather-openmeteo"))
        assertFalse(took.containsKey("who_sees"))
        assertFalse(took.containsKey("ai_kind"))
        assertEquals("name", took["sort"])
        assertEquals("id-phone,id-plantnet", took["order_identify"])
        // switching off is always fine
        val off = PlentySettingsRules.accept(mapOf("ai_on" to true, "who_sees" to "household"),
            mapOf("ai_on" to PlentySettingsRules.Value.Bool(false), "who_sees" to PlentySettingsRules.Value.Text("private")), defaults = defaults, guarded = guarded)
        assertEquals(false, off["ai_on"])
        assertEquals("private", off["who_sees"])
    }

    @Test
    fun onlineSourcesStartOff() {
        assertTrue(Sources.ID_PLANTNET in Sources.ONLINE)
        assertTrue(Sources.WEATHER_OPENMETEO in Sources.ONLINE)
        assertTrue(Sources.ID_SERVER in Sources.ONLINE)
        assertTrue(Sources.ID_PHONE !in Sources.ONLINE)
        assertTrue((Sources.ONLINE.toSet() intersect Sources.ON_PHONE).isEmpty())
        assertEquals(Sources.ONLINE.size + Sources.ON_PHONE.size, 13)
    }
}
