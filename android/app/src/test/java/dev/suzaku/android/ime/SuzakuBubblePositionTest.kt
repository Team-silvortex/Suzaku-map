package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class SuzakuBubblePositionTest {
    @Test fun rotationCanRestartThenReopenTheSameVisibleField() {
        val client = Any()
        val folded = FoldedEditor(client, 12)
        assertTrue(folded.matches(client, 12, restarting = true))
        assertTrue(folded.matches(client, 12, restarting = false))
        assertFalse(folded.matches(client, 13, restarting = true))
        assertFalse(folded.matches(Any(), 12, restarting = false))
        assertFalse(FoldedEditor(null, 12).matches(null, 12, restarting = false))
        assertFalse(FoldedEditor(client, -1).matches(client, -1, restarting = false))
        assertFalse(FoldedEditor(client, 0).matches(client, 0, restarting = false))
    }

    @Test fun dragIsClampedAndOnlySnapsInTheEdgeBand() {
        val span = BubbleBounds(300, 500)
        val start = BubblePosition(0f, 1f)
        assertEquals(BubblePosition(.5f, .5f), span.move(start, 150f, -250f, 24))
        assertEquals(BubblePosition(1f, 0f), span.move(start, 500f, -750f))
        assertEquals(BubblePosition(1f, 1f), span.move(start, 285f, 250f, 24))
        assertEquals(BubblePosition(0f, 1f), span.move(start, 12f, 0f, 24))
        assertEquals(BubblePosition(0.04f, 1f), span.move(start, 12f, 0f))
    }

    @Test fun relativePositionSurvivesRotationAndInvalidStorage() {
        val p = checkNotNull(BubblePosition.restore(.5f, .25f))
        assertEquals(400, BubbleBounds(800, 300).left(p))
        assertEquals(200, BubbleBounds(300, 800).top(p))
        assertEquals(0, BubbleBounds(-8, 0).left(p))
        assertEquals(p, BubbleBounds(0, 0).move(p, 14f, 10f, 20))
        assertNull(BubblePosition.restore(Float.NaN, 1f))
        assertNull(BubblePosition.restore(1f, -0.01f))
        assertNull(BubblePosition.restore(2f, 0f))
    }

    @Test fun theKeyboardAndWheelOnlyLimitVisibleTravel() {
        val preferred = BubblePosition(.5f, .85f)
        val full = BubbleBounds(300, 1000)
        val typing = full.copy(covered = 400)
        val wheel = full.copy(covered = 760)
        assertEquals(850, full.top(preferred))
        assertEquals(600, typing.top(preferred))
        assertEquals(240, wheel.top(preferred))
        val high = BubblePosition(1f, .1f)
        assertEquals(full.top(high), wheel.top(high))
        assertEquals(850, full.top(preferred))
        assertEquals(0, full.copy(covered = 2000).top(preferred))
    }

    @Test fun draggingStartsAtTheVisibleHeightAfterAvoidingTheKeyboard() {
        val preferred = BubblePosition(.5f, .85f)
        val limited = BubbleBounds(300, 1000, 600)
        assertEquals(400, limited.top(preferred))
        assertEquals(360, limited.top(limited.move(preferred, 0f, -40f)))
        assertEquals(400, limited.top(limited.move(preferred, 0f, 100f)))
        assertEquals(0, limited.top(limited.move(preferred, 0f, -600f)))
        val noVerticalRoom = limited.copy(covered = 1000)
        assertEquals(.85f, noVerticalRoom.move(preferred, 100f, 0f).y, 0f)
    }
}
