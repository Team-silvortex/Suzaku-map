package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test

class SuzakuInputLanguageTest {
    private val en = SuzakuInputLanguage.ENGLISH
    private val zh = SuzakuInputLanguage.CHINESE
    private val ja = SuzakuInputLanguage.JAPANESE

    @Test fun oldAndMissingPreferencesKeepTheFirstLanguageAndGetADistinctPartner() {
        assertEquals(SuzakuLanguagePair(en, zh), SuzakuLanguagePair.restore(null, null))
        assertEquals(SuzakuLanguagePair(en, zh), SuzakuLanguagePair.restore("unsupported", "en"))
        assertEquals(SuzakuLanguagePair(ja, en), SuzakuLanguagePair.restore("ja", null))
        assertEquals(SuzakuLanguagePair(zh, en), SuzakuLanguagePair.restore("zh", "zh"))
        assertEquals(SuzakuLanguagePair(zh, en), SuzakuLanguagePair.restore("zh", "bad"))
    }

    @Test fun choosingAThirdLanguageReplacesOnlyTheOlderSlot() {
        for (current in SuzakuInputLanguage.entries) {
            assertEquals(current, SuzakuInputLanguage.fromCode(current.code))
            for (previous in SuzakuInputLanguage.entries.filter { it != current }) {
                val initial = SuzakuLanguagePair.restore(current.code, previous.code)
                assertEquals(SuzakuLanguagePair(current, previous), initial)
                assertSame(initial, initial.select(current))
                val other = initial.select(initial.previous)
                assertEquals(SuzakuLanguagePair(previous, current), other)
                assertEquals(initial, other.select(other.previous))
                val third = SuzakuInputLanguage.entries.single { it != current && it != previous }
                assertEquals(SuzakuLanguagePair(third, current), initial.select(third))
            }
        }
    }

    @Test fun chatDoesNotWriteBackToTheMainPair() {
        val original = SuzakuLanguagePair(ja, zh)
        val chat = SuzakuChat(original, false,
            lookup = { _, _, _ -> error("switching an empty draft must not request candidates") },
            parse = { error("unexpected command") }, stop = { error("unexpected cancellation") },
        )
        chat.switchLanguage(chat.languages.previous)
        assertEquals(SuzakuLanguagePair(zh, ja), chat.languages)
        chat.switchLanguage(en)
        assertEquals(SuzakuLanguagePair(en, zh), chat.languages)
        assertEquals(SuzakuLanguagePair(ja, zh), original)
    }
}
