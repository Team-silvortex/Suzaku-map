package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuKeyTouchTest {
    private val presses = SuzakuKeyPresses<String>()

    @Test
    fun heldShiftBindsOnlyFollowingLettersAndNeverArmsTheNextTap() {
        val chord = SuzakuShiftChord<String>()
        chord.join("before")
        chord.start("shift", uppercase = true)
        assertFalse(chord.isModifier("shift"))
        chord.join("h")
        chord.join("i")
        assertTrue(chord.isModifier("shift"))
        assertEquals("b", chord.applyCase("before", "b"))
        assertEquals("H", chord.applyCase("h", "h"))
        chord.finish("h", released = true)
        chord.finish("shift", released = true)
        assertEquals("I", chord.applyCase("i", "i"))
        chord.finish("i", released = true)
        assertEquals("i", chord.applyCase("i", "i"))
        assertFalse(chord.isModifier("shift"))
    }

    @Test
    fun cancellingShiftOnlyReleasesLettersThatJoinedThisPress() {
        val chord = SuzakuShiftChord<String>()
        chord.start("shift", uppercase = false)
        chord.join("first")
        chord.finish("shift", released = true)
        chord.start("shift", uppercase = true)
        chord.join("second")
        chord.finish("shift", released = false)
        assertEquals("a", chord.applyCase("first", "A"))
        assertEquals("b", chord.applyCase("second", "b"))
        chord.clear()
        assertEquals("A", chord.applyCase("first", "A"))
    }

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
    fun anEarlierGestureCannotRetireANewerPressOnAReusedKey() {
        presses.begin("backspace", 100L)
        presses.cancel("backspace")
        presses.begin("backspace", 120L)
        assertTrue(presses.predatesPress("backspace", 100L))
        assertFalse(presses.predatesPress("backspace", 120L))
        assertFalse(presses.predatesPress("a", 100L))
        assertTrue(release("backspace"))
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
