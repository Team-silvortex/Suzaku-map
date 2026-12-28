package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuKeyRepeatStateTest {
    @Test
    fun startsAfterInitialDelayThenUsesRepeatInterval() {
        val state = SuzakuKeyRepeatState(
            initialDelayMillis = 400L,
            repeatIntervalMillis = 70L,
        )

        assertEquals(400L, state.begin())
        assertTrue(state.isActive)
        assertFalse(state.hasRepeated)
        assertEquals(70L, state.tick())
        assertTrue(state.hasRepeated)
        assertTrue(state.finish())
        assertFalse(state.isActive)
        assertFalse(state.hasRepeated)
    }

    @Test
    fun cursorChangesBelongToOutstandingRepeatsOnly() {
        val state = SuzakuKeyRepeatState()
        state.begin()
        assertFalse(state.acknowledgesDeletion(5, 4))
        state.tick()
        state.expectHostDeletion()
        assertTrue(state.acknowledgesDeletion(5, 3))
        assertFalse(state.acknowledgesDeletion(3, 2))
        repeat(2) {
            state.tick()
            state.expectHostDeletion()
        }
        assertTrue(state.acknowledgesDeletion(5, 2))
        state.tick()
        state.expectHostDeletion()
        assertFalse(state.acknowledgesDeletion(4, 1))
        assertFalse(state.acknowledgesDeletion(2, 3))
        assertFalse(state.acknowledgesDeletion(1, -1))
        state.finish()
        state.begin()
        assertFalse(state.acknowledgesDeletion(3, 2))
    }

    @Test
    fun quickTapAndInactiveTicksNeverReportARepeat() {
        val state = SuzakuKeyRepeatState()

        assertNull(state.tick())
        state.begin()
        assertFalse(state.finish())
        assertNull(state.tick())
        assertFalse(state.finish())
    }
}
