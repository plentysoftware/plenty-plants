package org.plentysoftware.plants

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelTest {
    @Test
    fun lightBands() {
        assertEquals(Light.LOW, Light.ofLux(0))
        assertEquals(Light.LOW, Light.ofLux(799))
        assertEquals(Light.MEDIUM, Light.ofLux(800))
        assertEquals(Light.BRIGHT, Light.ofLux(2500))
        assertEquals(Light.SUN, Light.ofLux(10_000))
        assertEquals(Light.SUN, Light.ofLux(100_000))
        assertEquals(null, Light.of("nonsense"))
    }

    @Test
    fun climateGuess() {
        assertEquals(Climate.TROPICAL, Climate.guess(-19.3)) // Townsville
        assertEquals(Climate.SUBTROPICAL, Climate.guess(-27.5)) // Brisbane
        assertEquals(Climate.TEMPERATE, Climate.guess(-37.8)) // Melbourne
        assertEquals(Climate.COOL, Climate.guess(-42.9)) // Hobart
        assertEquals(Climate.TEMPERATE, Climate.of("nonsense"))
    }

    @Test
    fun plantRoundTrip() {
        val p = Plant(
            name = "Monstera", scientific = "Monstera deliciosa", homeId = "h", spotId = "s",
            every = mapOf(Task.WATER.key to 7, Task.FERTILISE.key to 28), last = mapOf(Task.WATER.key to 1234L),
            toxicity = Plant.TOXIC, photos = listOf("a.jpg", "b.jpg"),
            log = listOf(LogEntry(kind = LogEntry.WATER, at = 99, by = "Declan")), sensor = "sensor.x", dryBelow = 30,
        )
        val back = Plant.fromJson(JSONObject(p.toJson().toString()))
        assertEquals(p.name, back.name)
        assertEquals(7, back.every(Task.WATER))
        assertEquals(28, back.every(Task.FERTILISE))
        assertEquals(1234L, back.last(Task.WATER))
        assertEquals(listOf("a.jpg", "b.jpg"), back.photos)
        assertEquals("b.jpg", back.photo)
        assertEquals(1, back.log.size)
        assertEquals("Declan", back.log[0].by)
        assertEquals(30, back.dryBelow)
        assertTrue(back.isToxic)
        assertTrue(back.isGrowing)
    }

    @Test
    fun homeRoundTrip() {
        val h = Home(name = "Home", place = "Bohle Plains", lat = -19.3, lon = 146.7, climate = Climate.TROPICAL.key,
            spots = listOf(Spot(name = "Lounge", lux = 1800), Spot(name = "Outside", light = Light.SUN.key, outdoors = true)))
        val back = Home.fromJson(JSONObject(h.toJson().toString()))
        assertTrue(back.hasPlace)
        assertEquals(2, back.spots.size)
        assertEquals(1800, back.spots[0].lux)
        assertTrue(back.spots[1].outdoors)
        assertEquals(back.spots[1], back.spot(back.spots[1].id))
        assertFalse(Home(name = "x").hasPlace)
    }

    @Test
    fun libraryNames() {
        assertEquals("monstera x deliciosa", Library.clean("  Monstera ×  Deliciosa "))
    }

    @Test
    fun linkTemplates() {
        assertEquals("https://x.org/s?q=Monstera+deliciosa", SourcesUi.link("https://x.org/s?q={scientific}", "Monstera", "Monstera deliciosa"))
        assertEquals("https://x.org/s?q=Monstera", SourcesUi.link("https://x.org/s?q={name}", "Monstera", ""))
        assertEquals("https://x.org/s?q=Monstera+deliciosa", SourcesUi.link("https://x.org/s?q=", "Monstera", "Monstera deliciosa"))
    }

    @Test
    fun days() {
        val day = 86_400_000L
        val a = Care.startOfDay(System.currentTimeMillis())
        assertEquals(0, Care.days(a, a + 3_600_000L))
        assertEquals(3, Care.days(a, a + 3 * day))
    }
}
