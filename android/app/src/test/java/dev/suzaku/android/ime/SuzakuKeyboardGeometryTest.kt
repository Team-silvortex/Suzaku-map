package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuKeyboardGeometryTest {
    @Test
    fun handCyclesAndUnknownSettingsFailBackToFullWidth() {
        val full = SuzakuHand.FULL
        assertEquals(full, SuzakuHand.fromCode(null))
        assertEquals(full, SuzakuHand.fromCode("unknown"))
        assertEquals(SuzakuHand.LEFT, full.next())
        assertEquals(SuzakuHand.RIGHT, full.next().next())
        assertEquals(full, full.next().next().next())
        for (hand in SuzakuHand.entries) assertEquals(hand, SuzakuHand.fromCode(hand.code))
    }

    @Test
    fun usesMeasuredWidthAndNeverClipsTheOppositeEdge() {
        for (height in listOf(320, 640, 840)) {
            val layout = SuzakuKeyboardGeometry(height)
            for (width in listOf(248, 292, 352, 412, 584, 1280)) {
                assertEquals(width, layout.panelWidth(width, SuzakuHand.FULL))
                val left = layout.panelWidth(width, SuzakuHand.LEFT)
                assertEquals(left, layout.panelWidth(width, SuzakuHand.RIGHT))
                assertTrue(left in minOf(300, width)..minOf(384, width))
            }
        }
        assertEquals(300, SuzakuKeyboardGeometry(640).panelWidth(352, SuzakuHand.LEFT))
        assertEquals(384, SuzakuKeyboardGeometry(336).panelWidth(584, SuzakuHand.RIGHT))
    }

    @Test
    fun directHandChangeAlwaysSwapsSidesWithoutPassingThroughFullWidth() {
        assertNull(SuzakuHand.FULL.opposite())
        assertEquals(SuzakuHand.LEFT, SuzakuHand.RIGHT.opposite())
        assertEquals(SuzakuHand.RIGHT, SuzakuHand.LEFT.opposite())
    }

    @Test
    fun sideShortcutsRequireAnEntireTouchTargetAndStayBesideThePanel() {
        val portrait = SuzakuKeyboardGeometry(640, 360)
        assertNull(portrait.handRailLeft(351, SuzakuHand.LEFT))
        assertEquals(304, portrait.handRailLeft(352, SuzakuHand.LEFT))
        assertEquals(0, portrait.handRailLeft(352, SuzakuHand.RIGHT))
        for (layout in listOf(portrait, SuzakuKeyboardGeometry(336), SuzakuKeyboardGeometry(820))) {
            assertTrue(layout.handTarget >= 48)
            for (width in 248..1280) {
                assertNull(layout.handRailLeft(width, SuzakuHand.FULL))
                val panel = layout.panelWidth(width, SuzakuHand.LEFT)
                val left = layout.handRailLeft(width, SuzakuHand.LEFT)
                val right = layout.handRailLeft(width, SuzakuHand.RIGHT)
                if (width - panel < layout.handTarget + 4) {
                    assertNull(left)
                    assertNull(right)
                } else {
                    assertEquals(panel + 4, left)
                    assertEquals(width - panel - 4, checkNotNull(right) + layout.handTarget)
                    assertTrue(checkNotNull(left) + layout.handTarget <= width && right >= 0)
                }
            }
        }
    }

    @Test
    fun shortWindowsKeepTheEditorVisibleEvenWithANumberRow() {
        for (height in listOf(320, 336, 360, 392, 480)) {
            val layout = SuzakuKeyboardGeometry(height)
            assertTrue(layout.compact)
            for (rows in 4..5) {
                val key = layout.keyHeight(rows)
                assertTrue(key in 30..44)
                val imeHeight = 110 + rows * (key + layout.gap)
                assertTrue(imeHeight <= height - 40)
            }
        }
    }

    @Test
    fun portraitInsetsLeaveAnEditorDuringPhoneRotation() {
        val layout = SuzakuKeyboardGeometry(568, 360)
        assertTrue(layout.foldTools)
        val rotated = SuzakuKeyboardGeometry(336, 360)
        for (rows in 4..5) {
            val height = 110 + rows * (layout.keyHeight(rows) + layout.gap)
            assertTrue(height <= 360 - 80)
            val landscapeHeight = 110 + rows * (rotated.keyHeight(rows) + rotated.gap)
            assertTrue(landscapeHeight < height)
            assertTrue(landscapeHeight <= 336 - 60)
        }
    }

    @Test
    fun tallTabletKeepsComfortableKeysInLandscape() {
        val layout = SuzakuKeyboardGeometry(680)
        assertFalse(layout.compact)
        assertEquals(46, layout.keyHeight(4))
        assertEquals(46, layout.keyHeight(5))
    }
}
