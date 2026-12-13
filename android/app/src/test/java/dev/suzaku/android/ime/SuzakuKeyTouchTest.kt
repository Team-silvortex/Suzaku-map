package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuKeyTouchTest {
    private val presses = SuzakuKeyPresses<String>()

    private fun release(key: String, x: Float = 12f, y: Float = 20f) =
        presses.track(key, x, y, width = 24, height = 40, slop = 8, up = true)

    @Test
    fun fastTapsAndOverlappingThumbsKeepOneReleasePerPress() {
        repeat(20) {
            presses.begin("a")
            presses.begin("backspace")
            assertTrue(release("a"))
            assertTrue(release("backspace"))
            assertFalse(release("backspace"))
        }
    }

    @Test
    fun smallDriftIsAllowedButCannotReachTheNextNarrowKey() {
        presses.begin("a")
        assertTrue(presses.track("a", -2f, 20f, 24, 40, 8, up = false))
        assertTrue(release("a", x = -3f))
        presses.begin("a")
        assertFalse(release("a", x = 29f))
        presses.begin("a")
        assertFalse(release("a", y = 45f))
        presses.begin("a")
        assertFalse(presses.track("a", 26f, 20f, 24, 40, 1, up = true))
    }

    @Test
    fun slidingOffPermanentlyDisarmsOnlyTheAffectedKey() {
        presses.begin("backspace")
        presses.begin("s")
        assertFalse(presses.track("backspace", 60f, 20f, 48, 40, 8, up = false))
        assertFalse(release("backspace"))
        assertTrue(release("s"))
    }

    @Test
    fun cancellationAndEditorResetRejectLateReleases() {
        presses.begin("a")
        presses.begin("s")
        presses.cancel("s")
        assertFalse(release("s"))
        presses.begin("backspace")
        val cleared = mutableListOf<String>()
        presses.clear { cleared.add(it) }
        assertEquals(listOf("a", "backspace"), cleared)
        assertFalse(release("a"))
        assertFalse(release("backspace"))
    }
}
