package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuKeyboardGeometryTest {
    @Test
    fun aStackedConversationReservesAnEditorLineAboveFiveRows() {
        val short = SuzakuKeyboardGeometry(502, 411, 411)
        assertFalse(short.compact)
        assertTrue(short.compactCommands)
        assertEquals(40, short.editorReserve(1f))
        assertEquals(60, short.editorReserve(2f))
        assertEquals(64, short.editorReserve(4f))
        assertFalse(SuzakuKeyboardGeometry(914, 411, 411).compactCommands)
        val side = SuzakuKeyboardGeometry(360, 360, 740)
        assertFalse(side.compactCommands)
        assertEquals(0, side.editorReserve(2f))
    }

    @Test
    fun dictationKeepsRoomForTheEditorEvenOnPhonesWithASidePanel() {
        val wide = SuzakuKeyboardGeometry(411, 411, 914)
        assertEquals(60, wide.editorReserve(2f, dictating = true))
        assertEquals(230, wide.dictationFloor)
        val folded = SuzakuKeyboardGeometry(420, 320, 320)
        assertEquals(60, folded.editorReserve(2f, dictating = true))
        assertEquals(280, folded.dictationFloor)
        assertEquals(280, SuzakuKeyboardGeometry(640, 640, 720).dictationFloor)
    }

    @Test
    fun aLongAssistantCaptionCanShareThePhoneHeaderWithAnExpansionKey() {
        val phone = SuzakuKeyboardGeometry(914, 411, 411)
        // A 1080 px screen at 420 dpi has 403 dp inside the panel.
        assertFalse(phone.inlineExpansion(403, 110))
        val fitted = phone.assistantKeyWidth(403, 110, 100)
        assertTrue(phone.inlineExpansion(403, fitted))
        assertTrue(fitted >= 100)
        assertEquals(94, phone.assistantKeyWidth(403, 94, 88))
        for (width in 300..439) {
            for (minimum in listOf(64, 89, 100, 110)) {
                val key = phone.assistantKeyWidth(width, 110, minimum)
                assertTrue(key in minimum..110)
                val fits = width - 198 - minimum >= 96
                assertEquals(fits, phone.inlineExpansion(width, key))
                if (!fits) assertEquals(110, key)
            }
        }
        val landscape = SuzakuKeyboardGeometry(411, 411, 914)
        assertEquals(130, landscape.assistantKeyWidth(568, 130, 96))
        assertFalse(landscape.inlineExpansion(568, 130))
        assertTrue(landscape.inlineExpansion(570, 130))
    }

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
    fun landscapeAssistantLeavesTheThumbSideToTheKeyboard() {
        assertFalse(SuzakuKeyboardGeometry(640, 320, 320).sideAssistant)
        assertFalse(SuzakuKeyboardGeometry(600, 600, 900).sideAssistant)
        assertFalse(SuzakuKeyboardGeometry(320, 320, 559).sideAssistant)
        for (width in 560..1100) {
            val geometry = SuzakuKeyboardGeometry(320, 320, width)
            val available = width - 8
            for (hand in SuzakuHand.entries) {
                val chat = geometry.assistantWidth(available, hand)
                assertTrue(chat >= 248)
                assertTrue(available - chat >= 300)
                if (hand != SuzakuHand.FULL) assertTrue(available - chat <= 384)
            }
        }
    }

    @Test
    fun shortLandscapeReservesTheCaretEvenWhilePortraitIsStillClosing() {
        for (height in 320..440) {
            val landscape = SuzakuKeyboardGeometry(height, height, 640)
            val portrait = SuzakuKeyboardGeometry(640, height, height)
            for (layout in listOf(landscape, portrait)) {
                for (rows in 4..5) {
                    val row = layout.rowHeight(rows)
                    val header = if (layout.trimEdges) 96 else 110
                    assertTrue(row >= 30)
                    assertTrue("editor at ${height}dp with $rows rows", header + rows * row <= height - 72)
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
    fun shortPortraitWindowsKeepToolsOutOfTheSpellingAndPagingRows() {
        for (width in listOf(244, 299, 300, 320, 360, 412, 439)) {
            val layout = SuzakuKeyboardGeometry(480, width, width)
            assertTrue(layout.compact)
            assertTrue(layout.foldTools)
            assertEquals(width < 300, layout.handInTools)
            assertEquals(minOf(width, 300), layout.panelWidth(minOf(width, 320), SuzakuHand.LEFT))
        }
        val landscape = SuzakuKeyboardGeometry(320, 320, 640)
        assertTrue(landscape.compact)
        assertFalse(landscape.foldTools)
        assertFalse(landscape.handInTools)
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
