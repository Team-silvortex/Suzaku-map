package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CandidateSizingTest {
    @Test fun touchHeightCapsTheGlyphSizeWithoutEnlargingOrdinaryText() {
        assertEquals(17f, CandidateSizing.labelHeight(17f, 48), 0f)
        assertEquals(32f, CandidateSizing.labelHeight(34f, 48), 0f)
    }

    @Test fun localGapAndOptionalReviewConsumeExactlyTheirOwnWidth() {
        assertEquals(158, CandidateSizing.labelBudget(160, 2, 2))
        assertEquals(160, CandidateSizing.labelBudget(160, 1, 2))
        assertEquals(106, CandidateSizing.labelBudget(160, 3, 2, 48))
        assertEquals(-1, CandidateSizing.labelBudget(49, 1, 2, 48))
    }

    @Test fun shortenTheSpellingOnlyWhenItBuysOneCompleteCorrection() {
        for (room in 0..320) {
            val limit = CandidateSizing.spellingLimit(room, 48, 124, 69, 90)
            when {
                room < 117 || room >= 193 -> assertEquals(null, limit)
                else -> {
                    val width = requireNotNull(limit)
                    assertTrue(width in 48 until 124)
                    assertTrue(room - width in 69..90)
                    if (room >= 138) assertEquals(90, room - width)
                }
            }
        }
    }

    @Test fun onlyAnOversizeTailWithRoomForAWholeTargetGetsASeparatePreview() {
        fun width(room: Int, tail: Int = 284) = CandidateSizing.previewWidth(room, 3, 48, tail, 99, 128)
        assertEquals(null, width(164, 164))
        assertEquals(null, width(152))
        assertEquals(48, width(153))
        assertEquals(48, width(164))
        assertEquals(66, width(200))
        for (room in 0..420) {
            val extra = width(room) ?: continue
            assertTrue(extra >= 48 && extra <= room - 99 - 6)
            assertTrue(CandidateSizing.labelBudget(room, 2, 3, extra) >= 99)
        }
    }

    @Test fun oneScrolledSentenceCanUseTheRowWithoutShrinkingPastOrdinarySize() {
        fun fraction(width: Int) = CandidateSizing.fitLine { 120 + 120 * it <= width }
        assertEquals(1f, fraction(119), 0f)
        assertEquals(0f, fraction(120), 0f)
        assertEquals(0.5f, fraction(180), 0f)
        assertEquals(1f, fraction(240), 0f)
    }

    @Test fun singleAndOverflowingLabelsKeepTheUsersSize() {
        for (count in 0..1) {
            assertEquals(1f, CandidateSizing.enlargement(count) { error("unnecessary probe") }, 0f)
        }
        val probes = mutableListOf<Float>()
        assertEquals(1f, CandidateSizing.enlargement(2) { probes.add(it); false }, 0f)
        assertEquals(listOf(1f, 0f), probes)
    }

    @Test fun chooseTheLargestFittingStepAndRespectTheReviewTarget() {
        for (count in 2..3) for (width in 0..400) for (review in listOf(null, 48)) {
            val room = CandidateSizing.labelBudget(width, count, 2, review)
            fun cost(step: Int) = count * (48 + step)
            val expected = (32 downTo 0).firstOrNull { cost(it) <= room } ?: 32
            var probes = 0
            val scale = CandidateSizing.enlargement(count) {
                probes++
                cost((it * 32).toInt()) <= room
            }
            assertEquals(expected / 32f, scale, 0f)
            assertTrue(probes <= 7)
        }
    }
}
