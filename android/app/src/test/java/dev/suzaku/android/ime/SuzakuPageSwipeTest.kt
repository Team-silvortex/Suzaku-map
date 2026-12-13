package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Test

class SuzakuPageSwipeTest {
    @Test
    fun scrollingToReadLongCandidatesDoesNotAlsoPage() {
        val start = SuzakuPageSwipe(true, false, 120f, 24f, 48f)
        assertEquals(0, start.delta(10f, 24f))
        assertEquals(-1, start.delta(220f, 24f))
        val end = SuzakuPageSwipe(false, true, 120f, 24f, 48f)
        assertEquals(0, end.delta(220f, 24f))
        assertEquals(1, end.delta(10f, 24f))
    }

    @Test
    fun shortDragsAndVerticalMovementKeepThePage() {
        val both = SuzakuPageSwipe(true, true, 120f, 24f, 48f)
        assertEquals(0, both.delta(150f, 23f))
        assertEquals(0, both.delta(60f, 60f))
        assertEquals(-1, both.delta(168f, 25f))
        assertEquals(1, both.delta(72f, 25f))
    }
}
