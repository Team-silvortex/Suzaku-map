package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Test

class SuzakuInputLanguageTest {
    @Test
    fun languageCycleRoundTripsAndDefaultsToEnglish() {
        val first = SuzakuInputLanguage.fromCode(null)
        assertEquals(SuzakuInputLanguage.ENGLISH, first)
        assertEquals(first, SuzakuInputLanguage.fromCode("unsupported"))
        val cycle = generateSequence(first) { it.next() }.take(4).toList()
        assertEquals(listOf("en", "zh", "ja", "en"), cycle.map { it.code })
        cycle.forEach { assertEquals(it, SuzakuInputLanguage.fromCode(it.code)) }
    }
}
