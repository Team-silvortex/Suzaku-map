package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Test

class SuzakuImeRenderSnapshotTest {
    @Test
    fun parsesDisplaySelectionAndCandidatesFromOnePayload() {
        val snapshot = SuzakuImeRenderSnapshot.fromNativePayload(
            arrayOf("ni hao", "2", "你好", "你号", "拟好"),
        )

        assertEquals("ni hao", snapshot.displayText)
        assertEquals(2, snapshot.selectedIndex)
        assertEquals(listOf("你好", "你号", "拟好"), snapshot.candidateLabels)
    }

    @Test
    fun malformedOrMissingMetadataFallsBackSafely() {
        assertEquals(SuzakuImeRenderSnapshot.EMPTY, SuzakuImeRenderSnapshot.fromNativePayload(emptyArray()))

        val snapshot = SuzakuImeRenderSnapshot.fromNativePayload(arrayOf("draft", "invalid", "one"))
        assertEquals(0, snapshot.selectedIndex)
        assertEquals(listOf("one"), snapshot.candidateLabels)
    }

    @Test
    fun candidatePayloadIsBoundedBeforeRendering() {
        val snapshot = SuzakuImeRenderSnapshot.fromNativePayload(
            arrayOf("draft", "0", "1", "2", "3", "4"),
            candidateLimit = 2,
        )

        assertEquals(listOf("1", "2"), snapshot.candidateLabels)
    }

    @Test
    fun pagePositionsAreIndependentOfTheEngineSelection() {
        val page = SuzakuImeRenderSnapshot.fromPage(arrayOf("ni", "-1", "1", "2", "你们", "牛奶"))
        assertEquals(-1, page.selectedIndex)
        assertEquals(1, page.page)
        assertEquals(2, page.pages)
        assertEquals(listOf("你们", "牛奶"), page.candidateLabels)
    }

    @Test
    fun invalidPagesCannotOfferTheWrongCandidate() {
        val textOnly = SuzakuImeRenderSnapshot.EMPTY.copy(displayText = "ni")
        for (payload in listOf(
            arrayOf("ni", "0"),
            arrayOf("ni", "0", "-1", "2", "你"),
            arrayOf("ni", "0", "2", "2", "你"),
            arrayOf("ni", "0", "0", "no", "你"),
            arrayOf("ni", "0", "0", "1", "1", "2", "3", "4", "5", "6", "7"),
        )) {
            assertEquals(textOnly, SuzakuImeRenderSnapshot.fromPage(payload))
        }
        assertEquals(SuzakuImeRenderSnapshot.EMPTY,
            SuzakuImeRenderSnapshot.fromPage(arrayOf("", "-1", "0", "0")))
    }
}
