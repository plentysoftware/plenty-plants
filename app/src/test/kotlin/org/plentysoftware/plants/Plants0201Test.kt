package org.plentysoftware.plants

import org.junit.Assert.assertEquals
import org.junit.Test

/** 0.20.1: pot sizes and water amounts follow Settings › Format (Plants keeps cm and ml). */
class Plants0201Test {
    @Test
    fun potsShowInCmOrWholeInches() {
        assertEquals(18, Units.potNumber(18, metric = true))
        assertEquals(7, Units.potNumber(18, metric = false))
        assertEquals(4, Units.potNumber(10, metric = false))
        assertEquals(20, Units.potNumber(50, metric = false))
        // never 0 inches for a real pot
        assertEquals(1, Units.potNumber(1, metric = false))
    }

    @Test
    fun typedInchesAreKeptAsCm() {
        assertEquals(18, Units.potCm(18, metric = true))
        assertEquals(18, Units.potCm(7, metric = false))
        assertEquals(30, Units.potCm(12, metric = false))
    }

    @Test
    fun inchesComeBackToAboutTheSamePot() {
        // a pot typed in inches, shown again in inches, is the number typed
        for (inches in 2..40) assertEquals(inches, Units.potNumber(Units.potCm(inches, metric = false), metric = false))
    }

    @Test
    fun waterShowsInMlOrFluidOunces() {
        assertEquals(250, Units.waterNumber(250, metric = true))
        assertEquals(8, Units.waterNumber(250, metric = false))
        assertEquals(1, Units.waterNumber(10, metric = false))
    }
}
