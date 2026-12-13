package dev.suzaku.android.ime

import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuNextWordTest {
    @Test
    fun delayedChoiceAndSpaceCallbacksAreConsumedOnceEvenIfCoalesced() {
        val updates = SuzakuChoiceUpdates()
        updates.choice(3, 5)
        updates.space(5)
        assertTrue(updates.consume(3, 3, 5, 5, -1, -1))
        assertTrue(updates.consume(5, 5, 6, 6, -1, -1))
        assertFalse(updates.consume(5, 5, 6, 6, -1, -1))
        updates.choice(3, 5)
        updates.space(5)
        assertTrue(updates.consume(3, 3, 6, 6, -1, -1))
        assertFalse(updates.consume(3, 3, 5, 5, -1, -1))
    }

    @Test
    fun realSelectionChangesAndReplacedFieldsInvalidateOutstandingCallbacks() {
        val updates = SuzakuChoiceUpdates()
        updates.choice(3, 5)
        assertFalse(updates.consume(3, 3, 5, 5, 2, 5))
        assertFalse(updates.consume(3, 3, 5, 5, -1, -1))
        updates.choice(3, 5)
        assertFalse(updates.consume(3, 3, 4, 5, -1, -1))
        updates.choice(3, 5)
        assertFalse(updates.consume(4, 4, 5, 5, -1, -1))
        updates.choice(3, 5)
        updates.space(5)
        updates.clear()
        assertFalse(updates.consume(5, 5, 6, 6, -1, -1))
    }

    @Test
    fun englishRequiresExactlyOneDeliveredSpaceAndAnUnmovedCaret() {
        val choice = checkNotNull(SuzakuNextWord.afterChoice(3, 5, SuzakuInputLanguage.ENGLISH))
        assertTrue(choice.at(8, 8))
        assertTrue(choice.needsSpace)
        val spaced = checkNotNull(choice.afterSpace())
        assertFalse(spaced.needsSpace)
        assertTrue(spaced.at(9, 9))
        assertFalse(spaced.at(8, 8))
        assertFalse(spaced.at(9, 10))
        assertNull(spaced.afterSpace())
    }

    @Test
    fun chineseAndJapaneseContinueDirectlyAfterTheChosenText() {
        for (language in listOf(SuzakuInputLanguage.CHINESE, SuzakuInputLanguage.JAPANESE)) {
            val next = checkNotNull(SuzakuNextWord.afterChoice(2, "日本語".length, language))
            assertTrue(next.at(5, 5))
            assertFalse(next.needsSpace)
            assertNull(next.afterSpace())
        }
    }

    @Test
    fun unknownRangeAndLargeOrInvalidChoicesDoNotStartAContinuation() {
        val en = SuzakuInputLanguage.ENGLISH
        assertNull(SuzakuNextWord.afterChoice(-1, 4, en))
        assertNull(SuzakuNextWord.afterChoice(1, 0, en))
        assertNull(SuzakuNextWord.afterChoice(4, 97, en))
        assertNull(SuzakuNextWord.afterChoice(Int.MAX_VALUE, 1, en))
    }
}
