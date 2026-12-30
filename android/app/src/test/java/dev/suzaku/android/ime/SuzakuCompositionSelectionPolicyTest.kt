package dev.suzaku.android.ime

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuCompositionSelectionPolicyTest {
    @Test
    fun keepsCompositionWhenCursorRemainsAtItsEnd() {
        assertFalse(
            SuzakuCompositionSelectionPolicy.shouldCancel(
                hasComposition = true,
                previousStart = 3,
                newSelectionStart = 8,
                newSelectionEnd = 8,
                composingStart = 3,
                composingEnd = 8,
            )
        )
    }

    @Test
    fun theSameCaretCannotTransferAnAnchoredSpellingToAnotherRange() {
        fun retires(before: Int, start: Int) = SuzakuCompositionSelectionPolicy.shouldCancel(
            hasComposition = true,
            previousStart = before,
            newSelectionStart = 5,
            newSelectionEnd = 5,
            composingStart = start,
            composingEnd = 5,
        )

        assertTrue(retires(0, 2))
        assertTrue(retires(2, 0))
        assertFalse(retires(2, 2))
        assertFalse(retires(-1, 2))
    }

    @Test
    fun cancelsWhenCursorOrSelectionMovesAwayFromCompositionEnd() {
        listOf(
            4 to 4,
            2 to 2,
            3 to 8,
            8 to 9,
        ).forEach { (start, end) ->
            assertTrue(
                SuzakuCompositionSelectionPolicy.shouldCancel(
                    hasComposition = true,
                    previousStart = 3,
                    newSelectionStart = start,
                    newSelectionEnd = end,
                    composingStart = 3,
                    composingEnd = 8,
                )
            )
        }
    }

    @Test
    fun cancelsCompositionWhenEditorStopsReportingAValidRange() {
        assertTrue(
            SuzakuCompositionSelectionPolicy.shouldCancel(
                hasComposition = true,
                previousStart = 3,
                newSelectionStart = 8,
                newSelectionEnd = 8,
                composingStart = -1,
                composingEnd = -1,
            )
        )
        assertTrue(
            SuzakuCompositionSelectionPolicy.shouldCancel(
                hasComposition = true,
                previousStart = 3,
                newSelectionStart = 8,
                newSelectionEnd = 8,
                composingStart = 8,
                composingEnd = 8,
            )
        )
    }

    @Test
    fun ignoresSelectionChangesWithoutAnActiveComposition() {
        assertFalse(
            SuzakuCompositionSelectionPolicy.shouldCancel(
                hasComposition = false,
                previousStart = 3,
                newSelectionStart = 1,
                newSelectionEnd = 4,
                composingStart = -1,
                composingEnd = -1,
            )
        )
    }
}
