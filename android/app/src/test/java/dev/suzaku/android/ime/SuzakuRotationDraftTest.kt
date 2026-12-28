package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SuzakuRotationDraftTest {
    private val token = Any()
    private val english = SuzakuInputLanguage.ENGLISH
    private val owner = checkNotNull(SuzakuDraftField.identify(token, "editor", 12, 1, 6))
    private val draft = SuzakuRotationDraft(owner, english, 3, "hi", 1, 500)

    @Test fun anonymousFieldsNeverOwnAnEditableDraft() {
        assertNull(SuzakuDraftField.identify(null, "editor", 12, 1, 6))
        assertNull(SuzakuDraftField.identify(token, null, 12, 1, 6))
        assertNull(SuzakuDraftField.identify(token, "", 12, 1, 6))
        assertNull(SuzakuDraftField.identify(token, "editor", -1, 1, 6))
        assertNull(SuzakuDraftField.identify(token, "editor", 0, 1, 6))
        assertFalse(owner.matches(null))
    }

    @Test fun equalButReplacedBindingCannotRecoverTypingOrWriting() {
        data class Token(val n: Int)
        val first = Token(1)
        val second = Token(1)
        fun field(client: Token) = checkNotNull(SuzakuDraftField.identify(client, "editor", 12, 1, 6))
        val identity = field(first)
        assertTrue(identity.matches(field(first)))
        assertEquals(first, second)
        assertFalse(identity.matches(field(second)))
        assertFalse(identity.matchesAt(field(second), 5, 5, 5))
        assertFalse(SuzakuRotationDraft(identity, english, 3, "hi", 1, 500)
            .matches(field(second), english, 5, 5) { error("unrelated field") })
    }

    @Test fun writingNeedsTheSameIdentifiedEditorAndOneUnmovedCaret() {
        val same = SuzakuDraftField.identify(token, "editor", 12, 1, 6)
        assertTrue(owner.matchesAt(same, 0, 0, 0))
        assertTrue(owner.matchesAt(same, 5, 5, 5))
        assertFalse(owner.matchesAt(same, null, 5, 5))
        assertFalse(owner.matchesAt(same, -1, -1, -1))
        assertFalse(owner.matchesAt(same, 5, 5, 6))
        assertFalse(owner.matchesAt(same, 5, 4, 5))
        assertFalse(owner.matchesAt(same, 5, 4, 4))
        assertFalse(owner.matchesAt(SuzakuDraftField.identify(token, "editor", 12, 1, 0), 5, 5, 5))
    }

    @Test fun aDelayedMainThreadCannotExtendTheRestartWindow() {
        assertFalse(draft.freshAt(499))
        assertTrue(draft.freshAt(500))
        assertTrue(draft.freshAt(1_499))
        assertFalse(draft.freshAt(1_500))
    }

    @Test fun onlyAClosingSpanAtTheOriginalCaretCanPrecedeTheRestore() {
        assertTrue(draft.isClosingRange(5, 5, 5, 5, -1, -1))
        assertFalse(draft.isClosingRange(4, 4, 5, 5, -1, -1))
        assertFalse(draft.isClosingRange(5, 5, 4, 4, -1, -1))
        assertFalse(draft.isClosingRange(5, 4, 5, 5, -1, -1))
        assertFalse(draft.isClosingRange(5, 5, 4, 5, -1, -1))
        assertFalse(draft.isClosingRange(5, 5, 5, 5, 3, 5))
        assertFalse(draft.isClosingRange(5, 5, 5, 5, 5, 5))
        assertFalse(draft.isClosingRange(5, 5, 5, 5, -1, 5))
    }

    @Test fun onlyTheSameClientAndUnchangedCaretMayCheckTheSuffix() {
        fun allowed(
            client: Any? = token, app: String? = "editor", field: Int = 12,
            type: Int = 1, options: Int = 6, language: SuzakuInputLanguage = english,
            left: Int = 5, right: Int = 5,
        ) = draft.matches(SuzakuDraftField.identify(client, app, field, type, options), language, left, right) {
            error("another field must not be asked for text")
        }
        assertFalse(allowed(client = null))
        assertFalse(allowed(client = Any()))
        assertFalse(allowed(app = "other"))
        assertFalse(allowed(field = 0))
        assertFalse(allowed(field = 13))
        assertFalse(allowed(type = 129))
        assertFalse(allowed(options = 2))
        assertFalse(allowed(language = SuzakuInputLanguage.JAPANESE))
        assertFalse(allowed(left = 4, right = 4))
        assertFalse(allowed(left = 4))
        assertFalse(allowed(right = 6))
    }

    @Test fun exactSpellingAtANonZeroOffsetIsRequired() {
        fun match(suffix: CharSequence?) = draft.matches(owner, english, 5, 5) {
            assertEquals(2, it)
            suffix
        }
        assertTrue(match(StringBuilder("hi")))
        assertFalse(match(null))
        assertFalse(match("i"))
        assertFalse(match("hi "))
        assertFalse(match("Hi"))
        assertFalse(match("ho"))
    }

    @Test fun invalidRangesAndUnidentifiedFieldsStayInactive() {
        fun match(start: Int, spelling: String, field: Int = 12): Boolean {
            val invalid = SuzakuRotationDraft(owner, english, start, spelling, 0, 500)
            val next = SuzakuDraftField.identify(token, "editor", field, 1, 6)
            return invalid.matches(next, english, invalid.end, invalid.end) {
                error("invalid region")
            }
        }
        assertFalse(match(-1, "hi"))
        assertFalse(match(0, ""))
        assertFalse(match(Int.MAX_VALUE, "a"))
        assertFalse(match(1, "a", -1))
    }
}
