package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuCandidatesTest {
    @Test fun onlyAnExactNewEndingCanStandInForARepeatedDraft() {
        val draft = "could you send me the"
        val page = CandidateRenderState(
            CandidateRenderMode.NATIVE, 1, "en",
            listOf(draft, "$draft details", "$draft receipt?", "$draft details?", "$draft receipt"), draft,
            pages = 1,
        )
        assertEquals(SpellingPair(" details".length), page.spellingPair())
        assertEquals("$draft details", page.choose(1)?.text)
        assertEquals(listOf(1), page.items[1].slots)
        assertEquals(listOf(2, 3), page.items[2].slots)
        assertNull(page.copy(page = 1, pages = 2).spellingPair())
        assertNull(page.copy(mode = CandidateRenderMode.EDITOR_COMPLETIONS).spellingPair())
        assertNull(page.copy(spelling = "another editor").spellingPair())
        assertNull(page.copy(labels = listOf(draft, "$draft details?", "$draft receipt?")).spellingPair())
        fun pair(seed: String, next: String) = page.copy(spelling = seed, labels = listOf(seed, next)).spellingPair()
        assertEquals(SpellingPair(), pair("nihoa", "你好"))
        assertEquals(SpellingPair(), pair("we can", "we cannot"))
        assertEquals(SpellingPair(), pair("we can", "we can !"))
        assertEquals(SpellingPair(), pair("we can", "we can a\nb"))
        assertEquals(SpellingPair(), pair("we can", "We can go"))
        assertEquals(SpellingPair(2), pair("we can ", "we can go"))
    }

    private val second = SuzakuImeRenderSnapshot.fromPage(
        arrayOf("ni", "-1", "1", "2", "你们", "你好，很高兴认识你。"),
    )

    private fun show(
        snapshot: SuzakuImeRenderSnapshot = second,
        field: Long = 1,
        language: String = "zh",
        secure: Boolean = false,
        suggestions: Boolean = true,
        editorLabels: List<String>? = null,
    ) = CandidateRenderState.present(snapshot, field, language, secure, suggestions, editorLabels)

    @Test
    fun offPageHighlightDoesNotBecomeAChoiceAndTheSlotKeepsItsRawText() {
        val page = show()
        assertEquals(-1, page.selectedIndex)
        assertTrue(page.showPager)
        assertTrue(page.hasPrevious)
        assertFalse(page.hasNext)
        val choice = checkNotNull(page.choose(1))
        assertEquals("你好，很高兴认识你。", choice.text)
        assertEquals("ni", choice.target.spelling)
        assertEquals(1, choice.target.page)
        assertNull(page.choose(-1))
        assertNull(page.choose(2))
        assertEquals(-1, page.turnPage(-1)?.delta)
        for (delta in listOf(Int.MIN_VALUE, -2, 0, 1, Int.MAX_VALUE)) {
            assertNull(page.turnPage(delta))
        }
        val first = show(second.copy(page = 0))
        assertNull(first.turnPage(-1))
        assertEquals(1, first.turnPage(1)?.delta)
    }

    @Test
    fun matchingLabelsDoNotAuthorizeClicksAfterChangesToTheTarget() {
        val page = show()
        val editing = show(second.copy(displayText = "nin"))
        assertTrue(page.sharesPage(editing))
        assertFalse(page.sameTargets(editing))
        for (other in listOf(show(field = 2), show(language = "ja"), show(second.copy(page = 0)))) {
            assertFalse(page.sharesPage(other))
            assertFalse(page.sameTargets(other))
        }
        val newHighlight = second.copy(selectedIndex = 1)
        assertTrue(page.sameTargets(show(newHighlight)))
        assertTrue(page.matches(newHighlight))
    }

    @Test
    fun recheckingTheNativePageProtectsSwipesAndLegacyCommits() {
        val page = show()
        for (changed in listOf(
            second.copy(displayText = "nin"),
            second.copy(page = 0),
            second.copy(pages = 3),
            second.copy(candidateLabels = listOf("你们", "拟好")),
            SuzakuImeRenderSnapshot.EMPTY,
        )) {
            assertFalse(page.matches(changed))
        }
        val legacy = SuzakuImeRenderSnapshot.fromNativePayload(arrayOf("hel", "0", "hel", "hello"))
        assertTrue(show(legacy).matches(legacy))
        assertEquals("hello", show(legacy).choose(1)?.text)
        assertNull(show(legacy).turnPage(1))
    }

    @Test
    fun editorCompletionsAndPlaceholdersCannotDispatchNativeActions() {
        val secure = show(secure = true, editorLabels = listOf("private"))
        assertFalse(secure.hasActivity)
        assertTrue(secure.spelling.isEmpty() && secure.labels.isEmpty())
        val direct = show(suggestions = false)
        assertFalse(direct.hasActivity)
        val waiting = show(editorLabels = emptyList())
        val completions = show(editorLabels = listOf("from editor"))
        assertTrue(completions.hasActivity)
        assertEquals(listOf("from editor"), completions.labels)
        val draftOnly = show(second.copy(candidateLabels = emptyList()))
        assertTrue(draftOnly.hasActivity)
        for (state in listOf(
            secure, direct, waiting, completions, draftOnly, show(second.copy(displayText = "")),
        )) {
            assertFalse(state.showPager)
            assertNull(state.choose(0))
            assertNull(state.turnPage(-1))
            assertFalse(state.matches(second))
        }
    }
}
