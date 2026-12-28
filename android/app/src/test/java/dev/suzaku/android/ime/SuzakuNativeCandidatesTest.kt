package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuNativeCandidatesTest {
    private class Calls : SuzakuNativeCandidates.Api {
        val events = mutableListOf<String>()
        var page = arrayOf("ni", "0", "0", "2", "你", "你好")
        var legacy = arrayOf("ni", "0", "你", "你好")
        var hasPages = true
        var hasMove = true
        var hasCheckedCommit = true
        var accept = true

        override fun page(): Array<String> {
            events += "page"
            if (!hasPages) throw UnsatisfiedLinkError()
            return page
        }

        override fun legacySnapshot() = legacy.also { events += "legacy" }

        override fun move(delta: Int): Boolean {
            events += "move $delta"
            if (!hasMove) throw UnsatisfiedLinkError()
            return accept
        }

        override fun prepare(choice: CandidateIntent.Choose): Boolean {
            events += "check ${choice.slot} ${choice.text}"
            if (!hasCheckedCommit) throw UnsatisfiedLinkError()
            return accept
        }

        override fun select(slot: Int) { events += "select $slot" }
        override fun prepareSelected(force: Boolean) = accept.also { events += "selected $force" }
        override fun take() = "你好".also { events += "take" }
    }

    private val calls = Calls()
    private val pages = SuzakuNativeCandidates(calls)
    private fun render() = CandidateRenderState.present(pages.snapshot(), 1, "zh", false, true, null)

    @Test
    fun checkedRejectionCannotPrepareTheFirstChoiceOrConsumeOutput() {
        val choice = checkNotNull(render().choose(1))
        calls.accept = false
        assertNull(pages.take(true, choice))
        calls.accept = true
        assertEquals("你好", pages.take(true, choice))
        assertEquals(listOf("page", "check 1 你好", "check 1 你好", "take"), calls.events)
    }

    @Test
    fun anImplicitCommitKeepsItsForceFlagAndConsumesOnlyAcceptedText() {
        calls.accept = false
        assertNull(pages.take(false, null))
        calls.accept = true
        assertEquals("你好", pages.take(true, null))
        assertEquals(listOf("selected false", "selected true", "take"), calls.events)
    }

    @Test
    fun aMissingCheckedCommitRequiresTheEntirePageEvenWhenTheTappedTextSurvives() {
        val choice = checkNotNull(render().choose(1))
        calls.hasCheckedCommit = false
        val original = calls.page
        calls.page = arrayOf("ni", "0", "0", "2", "你们", "你好")
        assertNull(pages.take(true, choice))
        calls.page = original
        assertEquals("你好", pages.take(true, choice))
        assertEquals(
            listOf("page", "check 1 你好", "page", "page", "select 1", "selected true", "take"),
            calls.events,
        )
    }

    @Test
    fun legacySnapshotAndCommitCapabilitiesAreIndependent() {
        calls.hasPages = false
        val choice = checkNotNull(render().choose(1))
        assertFalse(choice.target.showPager)
        assertFalse(pages.move(1))
        assertEquals("你好", pages.take(true, choice))
        assertEquals(choice.target, render())
        assertEquals(listOf("page", "legacy", "check 1 你好", "take", "legacy"), calls.events)
    }

    @Test
    fun malformedIntentsStopBeforeAnyJniCallAndARefusalDoesNotRetirePaging() {
        val page = render()
        assertFalse(pages.turn(CandidateIntent.TurnPage(page, -1)))
        assertFalse(pages.turn(CandidateIntent.TurnPage(page, 2)))
        assertNull(pages.take(true, CandidateIntent.Choose(page, 2)))
        val foreign = page.copy(mode = CandidateRenderMode.EDITOR_COMPLETIONS)
        assertNull(pages.take(true, CandidateIntent.Choose(foreign, 0)))
        assertEquals(listOf("page"), calls.events)
        val turn = checkNotNull(page.turnPage(1))
        calls.accept = false
        assertFalse(pages.turn(turn))
        calls.accept = true
        assertTrue(pages.turn(turn))
        assertEquals(listOf("page", "page", "move 1", "page", "move 1"), calls.events)
    }

    @Test
    fun missingPageMovementRetiresOnlyPagingAndCannotChangeTheSelection() {
        val next = checkNotNull(render().turnPage(1))
        calls.hasMove = false
        assertFalse(pages.turn(next))
        assertFalse(pages.move(1))
        val page = render()
        assertFalse(page.showPager)
        assertEquals("你好", pages.take(true, checkNotNull(page.choose(1))))
        assertEquals(listOf("page", "page", "move 1", "legacy", "check 1 你好", "take"), calls.events)
    }

    @Test
    fun aMalformedOrDifferentPageNeverTriggersASwipeOrLegacyRead() {
        val next = checkNotNull(render().turnPage(1))
        val original = calls.page
        calls.page = arrayOf("ni", "0", "2", "2", "你", "你好")
        assertFalse(pages.turn(next))
        calls.page = arrayOf("ni", "0", "0", "3", "你", "你好")
        assertFalse(pages.turn(next))
        calls.page = original
        assertTrue(pages.turn(next))
        assertEquals(listOf("page", "page", "page", "page", "move 1"), calls.events)
    }
}
