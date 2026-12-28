package dev.suzaku.android.ime

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuDismissSwipeTest {
    private val swipe = SuzakuDismissSwipe(1f, 8)

    @Test fun releaseOnlyAfterCrossingSeveralLettersInEitherDirection() {
        for (sign in listOf(-1f, 1f)) {
            swipe.begin(195f, 70f, 390)
            swipe.move(195f + sign * 50f, 65f)
            assertFalse(swipe.ready)
            assertFalse(swipe.release(195f + sign * 116f, 70f))
            swipe.begin(195f, 70f, 390)
            swipe.move(195f + sign * 140f, 48f)
            assertTrue(swipe.tracking)
            assertTrue(swipe.ready)
            assertTrue(swipe.release(195f + sign * 125f, 48f))
            assertFalse(swipe.ready)
            assertFalse(swipe.release(195f + sign * 170f, 48f))
        }
    }

    @Test fun turningBackLeavingTheRowOrCancellingEndsTheStroke() {
        for (sign in listOf(-1f, 1f)) {
            swipe.begin(200f, 70f, 400)
            swipe.move(200f + sign * 150f, 70f)
            swipe.move(200f + sign * 125f, 70f)
            assertFalse(swipe.ready)
            assertFalse(swipe.release(200f + sign * 165f, 70f))
            swipe.begin(200f, 70f, 400)
            swipe.move(200f + sign * 72f, 110f)
            assertFalse(swipe.release(200f + sign * 140f, 70f))
            swipe.begin(200f, 70f, 400)
            swipe.cancel()
            assertFalse(swipe.release(200f + sign * 140f, 70f))
        }
    }

    @Test fun slightFingerWobbleAtTouchDownDoesNotLockInTheWrongDirection() {
        for (sign in listOf(-1f, 1f)) {
            swipe.begin(200f, 72f, 400)
            swipe.move(200f - sign * 5f, 73f)
            swipe.move(200f + sign * 55f, 70f)
            assertTrue(swipe.release(200f + sign * 150f, 70f))
        }
    }

    @Test fun targetScalesWithDensityAndTheCurrentHandWidth() {
        val dense = SuzakuDismissSwipe(2.625f, 21)
        dense.begin(100f, 80f, 1040)
        assertFalse(dense.release(410f, 80f))
        dense.begin(100f, 80f, 860)
        assertTrue(dense.release(410f, 80f))
        swipe.begin(100f, 80f, 220)
        assertFalse(swipe.release(175f, 80f))
        swipe.begin(100f, 80f, 960)
        assertTrue(swipe.release(244f, 80f))
    }
}
