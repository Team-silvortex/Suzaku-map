package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SmartChoiceLayoutTest {
    @Test fun reviewContinuationsEvenWhenShortOrWhenTheFirstModelReplyIsTheOnlyOne() {
        val zh = SmartDraft(1, "zh", "nihoa")
        val ja = SmartDraft(1, "ja", "arigatou")
        val en = SmartDraft(1, "en", "he")
        val short = SmartChoices(zh, listOf("你好", "你好，明天见。", "你 好"))
        assertTrue(SmartChoiceLayout.isConversion(short, 0))
        assertFalse(SmartChoiceLayout.isConversion(short, 1))
        assertFalse(SmartChoiceLayout.isConversion(short, 2))
        assertFalse(SmartChoiceLayout.isConversion(short, 3))
        assertTrue(SmartChoiceLayout.isConversion(SmartChoices(ja, listOf("ありがとう")), 0))
        assertFalse(SmartChoiceLayout.isConversion(SmartChoices(ja, listOf("ありがとうございます")), 0))
        assertFalse(SmartChoiceLayout.isConversion(SmartChoices(en, listOf("hello")), 0))
        assertFalse(SmartChoiceLayout.isConversion(SmartChoices(zh, listOf("你好呀"), continuedFrom = 2), 0))
        assertFalse(SmartChoiceLayout.isConversion(SmartChoices(
            SmartDraft(1, "zh", "你", preservePrefix = true), listOf("你好")
        ), 0))
    }

    @Test fun onlyTheVisibleOrderedPrefixIsDirectAndThereIsAlwaysRoomForReview() {
        fun fit(width: Int, vararg sizes: Int) = SmartChoiceLayout.directWidths(width, sizes.toList(), 2, 48)
        assertEquals(listOf(150), fit(150, 48))
        assertEquals(listOf(70, 60, 60), fit(194, 50, 50, 50))
        assertEquals(listOf(98), fit(148, 98, 0, 48))
        assertTrue(fit(147, 98, 0, 48).isEmpty())
        assertTrue(fit(200, 0, 48, 48).isEmpty())
        assertTrue(fit(0, 48).isEmpty())
        for (width in 0..400) {
            for (labels in listOf(listOf(50, 60, 70), listOf(50, 0, 50), listOf(100, 90), listOf(95))) {
                val sizes = SmartChoiceLayout.directWidths(width, labels, 2, 48)
                if (sizes.isEmpty()) continue
                assertTrue(sizes.indices.all { labels[it] > 0 && sizes[it] >= labels[it] })
                val reserve = if (sizes.size < labels.size) 50 else 0
                assertEquals(width, sizes.sum() + (sizes.size - 1) * 2 + reserve)
            }
        }
    }
}
