package dev.suzaku.android.ime

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SuzakuNextWordTest {
    @Test
    fun onlyExactIndividualAndCombinedReportsBelongToTwoExplicitWrites() {
        for ((a, b) in listOf(1 to 1, 4 to 1, 1 to 4)) {
            val target = WritingTarget(a, b, -1, 0, null)
            val old = WritingAttempt(target, "hello".length, 1)
            val latest = WritingAttempt(target, "🙂".length, 2, old)
            fun at(end: Int, from: Int = a, start: Int = end, mark: Int = -1) =
                latest.report(false, null, from, b, start, end, mark, mark)
            assertEquals(WritingAttempt.Report.EARLIER, at(6))
            assertEquals(WritingAttempt.Report.CURRENT, at(8))
            for (end in listOf(1, 2, 4, 5, 7, 9)) assertEquals(WritingAttempt.Report.UNRELATED, at(end))
            assertEquals(WritingAttempt.Report.UNRELATED, at(6, from = a + 1))
            assertEquals(WritingAttempt.Report.UNRELATED, at(6, start = 5))
            assertEquals(WritingAttempt.Report.UNRELATED, at(8, mark = 0))

            val rebased = latest.afterEarlier(WritingTarget(6, 6, -1, 0, null))
            val updates = SuzakuChoiceUpdates()
            rebased.expect(updates, null)
            assertTrue(updates.consume(6, 6, 8, 8, -1, -1))
            assertFalse(updates.consume(6, 6, 8, 8, -1, -1))
            assertEquals(WritingAttempt.Report.UNRELATED, rebased.report(false, null, a, b, 6, 6, -1, -1))
        }
    }

    @Test
    fun aClosedRetryNeedsReviewOnlyForADifferentRevisionAtTheSameTarget() {
        fun atStart() = WritingTarget(0, 0, -1, 0, null)
        val target = atStart()
        val initial = WritingAttempt(target, 5, 1)
        val retry = WritingAttempt(target, 5, 1, initial)
        val changed = WritingAttempt(target, 5, 2, retry)
        val other = WritingAttempt(atStart(), 5, 3, changed)
        fun receipt(attempt: WritingAttempt) = attempt.report(true, null, 0, 0, 5, 5, -1, -1)
        assertEquals(WritingAttempt.Report.CURRENT, receipt(retry))
        assertEquals(WritingAttempt.Report.EARLIER, receipt(changed))
        assertEquals(WritingAttempt.Report.CURRENT, receipt(other))
        assertEquals(WritingAttempt.Report.UNRELATED, other.report(false, null, 0, 0, 10, 10, -1, -1))
    }

    @Test
    fun anOpenRetryMayHaveOneMoreReportAtExactlyTheNextPosition() {
        val target = WritingTarget(0, 0, -1, 0, null)
        val retry = WritingAttempt(target, 5, 1, WritingAttempt(target, 5, 1))
        assertEquals(WritingAttempt.Report.EARLIER, retry.report(true, null, 0, 0, 5, 5, -1, -1, reviewing = true))

        val pending = retry.afterEarlier(WritingTarget(5, 5, -1, 0, null))
        val updates = SuzakuChoiceUpdates()
        pending.expect(updates, null)
        assertTrue(updates.consume(5, 5, 10, 10, -1, -1))
        assertEquals(WritingAttempt.Report.CURRENT, pending.report(true, null, 5, 5, 10, 10, -1, -1, reviewing = true))
        assertFalse(updates.consume(5, 5, 10, 10, -1, -1))
        assertEquals(WritingAttempt.Report.UNRELATED, pending.report(false, null, 5, 5, 9, 9, -1, -1, reviewing = true))
    }

    @Test
    fun writingReportsKeepTheFirstMarkedSpellingBoundaryAndRejectOverflow() {
        val target = WritingTarget(3, 3, -1, 2, 3)
        val initial = WritingAttempt(target, 5, 1)
        val latest = WritingAttempt(target, 2, 2, initial)
        assertEquals(WritingAttempt.Report.CURRENT, latest.report(false, 3, 3, 3, 10, 10, -1, -1))
        assertEquals(WritingAttempt.Report.UNRELATED, latest.report(false, null, 3, 3, 10, 10, -1, -1))
        assertEquals(WritingAttempt.Report.EARLIER, latest.report(false, null, 5, 5, 8, 8, -1, -1))
        val limit = Int.MAX_VALUE - 5
        val nearEnd = WritingTarget(limit, limit, -1, 0, null)
        val one = WritingAttempt(nearEnd, 5, 1)
        val two = WritingAttempt(nearEnd, 2, 2, one)
        assertEquals(WritingAttempt.Report.UNRELATED, two.report(false, null, limit, limit, 1, 1, -1, -1))
        assertEquals(WritingAttempt.Report.EARLIER, two.report(false, null, limit, limit,
            Int.MAX_VALUE, Int.MAX_VALUE, -1, -1))
    }

    @Test
    fun aDelayedInsertionMustMatchTheExactCollapsedTargetAndUtf16Length() {
        val updates = SuzakuChoiceUpdates()
        for (caret in listOf(0, 3, Int.MAX_VALUE - 2)) {
            updates.insert(caret, caret, "🙂".length)
            assertTrue(updates.consume(caret, caret, caret + 2, caret + 2, -1, -1))
            assertFalse(updates.consume(caret, caret, caret + 2, caret + 2, -1, -1))
            updates.insert(caret, caret, 2)
            assertFalse(updates.consume(caret, caret, caret + 1, caret + 1, -1, -1))
            updates.insert(caret, caret, 2)
            assertFalse(updates.consume(caret, caret, caret + 2, caret + 2, caret, caret + 2))
        }
        for (caret in listOf(null, -1, Int.MAX_VALUE)) {
            updates.insert(1, 1, 2)
            updates.insert(caret, caret, 2)
            assertFalse(updates.consume(1, 1, 3, 3, -1, -1))
        }
    }

    @Test
    fun aSelectedRangeKeepsItsDirectionAndCollapsesAtTheLeftPlusTheReplacementLength() {
        val updates = SuzakuChoiceUpdates()
        for ((a, b) in listOf(1 to 4, 4 to 1)) {
            val target = WritingTarget(a, b, -1, 0, null)
            assertTrue(target.replacesSelection)
            assertFalse(target.replacesSpelling)
            fun arm() = target.expect(updates, "🙂".length, null)
            arm()
            assertTrue(updates.consume(a, b, 3, 3, -1, -1))
            assertFalse(updates.consume(a, b, 3, 3, -1, -1))
            arm()
            assertFalse(updates.consume(b, a, 3, 3, -1, -1))
            arm()
            assertFalse(updates.consume(a, b, 6, 6, -1, -1))
            arm()
            assertFalse(updates.consume(a, b, 3, 3, 1, 3))
            arm()
            assertFalse(updates.consume(a, b, 3, 4, -1, -1))
        }
    }

    @Test
    fun onlyTheOutstandingSpellingCanBeReportedWhileRevising() {
        val target = WritingTarget(3, 3, -1, 2, 3)
        assertTrue(target.replacesSpelling)
        assertFalse(target.replacesSelection)
        assertTrue(target.reportsSpelling(3, 3, 3, 5, 5, 3, 5))
        assertFalse(target.reportsSpelling(null, 3, 3, 5, 5, 3, 5))
        assertFalse(target.reportsSpelling(3, 3, 3, 4, 4, 3, 5))
        assertFalse(target.reportsSpelling(3, 3, 3, 5, 5, 2, 5))
        assertFalse(target.reportsSpelling(3, 3, 3, 5, 5, -1, -1))
        assertFalse(target.reportsSpelling(3, 3, 2, 5, 5, 3, 5))
        assertFalse(target.reportsSpelling(3, 3, 3, 5, 4, 3, 5))
        assertFalse(WritingTarget(3, 3, 3, 2, null).reportsSpelling(3, 3, 3, 5, 5, 3, 5))
    }

    @Test
    fun unmarkedReplacementCanCoverTheFirstSpellingOrFollowItOnce() {
        val updates = SuzakuChoiceUpdates()
        val target = WritingTarget(3, 3, -1, 2, 3)
        for (old in listOf(3, 5)) {
            target.expect(updates, 5, 3)
            assertTrue(updates.consume(old, old, 8, 8, -1, -1))
            val other = if (old == 3) 5 else 3
            assertFalse(updates.consume(other, other, 8, 8, -1, -1))
        }
        target.expect(updates, 5, 3)
        updates.spellingReported()
        assertFalse(updates.consume(3, 3, 8, 8, -1, -1))
        target.expect(updates, 5, 3)
        updates.spellingReported()
        assertTrue(updates.consume(5, 5, 8, 8, -1, -1))
        target.expect(updates, 5, null)
        assertFalse(updates.consume(3, 3, 8, 8, -1, -1))
        target.expect(updates, 5, 3)
        assertFalse(updates.consume(4, 4, 8, 8, -1, -1))
        target.expect(updates, 5, 3)
        assertFalse(updates.consume(3, 3, 8, 8, 3, 8))
        target.expect(updates, 5, 3)
        assertFalse(updates.consume(3, 3, 7, 7, -1, -1))
    }

    @Test
    fun afterClosingAnUnreportedReplacementOnlyOneExactAnswerIsConsumed() {
        val updates = SuzakuChoiceUpdates()
        for (end in listOf(2, 5)) {
            updates.replace(0, 2, 5)
            updates.closePreviousSpelling()
            assertTrue(updates.consume(2, 2, end, end, -1, -1))
            assertFalse(updates.consume(2, 2, 2, 2, -1, -1))
            assertFalse(updates.consume(2, 2, 5, 5, -1, -1))
        }
        updates.replace(0, 2, 5)
        assertFalse(updates.consume(2, 2, 2, 2, -1, -1))
        updates.replace(0, 2, 5)
        updates.closePreviousSpelling()
        assertFalse(updates.consume(2, 2, 3, 3, -1, -1))
        updates.replace(0, 2, 5)
        updates.closePreviousSpelling()
        assertFalse(updates.consume(2, 2, 2, 2, 0, 2))
    }

    @Test
    fun closingBeforeTheCaretArrivesOnlyAcknowledgesTheExactUnmarkedEndOnce() {
        val updates = SuzakuChoiceUpdates()
        for ((reported, end) in listOf(2 to 10, 15 to 9, 4 to 4)) {
            for (old in listOf(reported, end)) {
                updates.close(reported, end)
                assertTrue(updates.consume(old, old, end, end, -1, -1))
                assertFalse(updates.consume(old, old, end, end, -1, -1))
                updates.close(reported, end)
                assertFalse(updates.consume(old, old, end, end, 0, end))
                assertFalse(updates.consume(old, old, end, end, -1, -1))
                updates.close(reported, end)
                assertFalse(updates.consume(old, old, end, end + 1, -1, -1))
                updates.close(reported, end)
                assertFalse(updates.consume(old, old, end - 1, end - 1, -1, -1))
            }
            updates.close(reported, end)
            assertFalse(updates.consume(0, 0, end, end, -1, -1))
        }
        updates.choice(2, 10)
        assertFalse(updates.consume(10, 10, 10, 10, -1, -1))
    }

    @Test
    fun finishingAndErasingSpellingAcceptOnlyTheExactUnmarkedCaretOnce() {
        val updates = SuzakuChoiceUpdates()
        val prefix = "🙂 ".length
        for (after in listOf(0, 2, 5, 108)) {
            updates.replace(prefix, 5, after)
            val caret = prefix + after
            assertTrue(updates.consume(8, 8, caret, caret, -1, -1))
            assertFalse(updates.consume(8, 8, caret, caret, -1, -1))
            updates.replace(prefix, 5, after)
            assertFalse(updates.consume(8, 8, caret + 1, caret + 1, caret, caret + 1))
            assertFalse(updates.consume(8, 8, caret, caret, -1, -1))
        }
    }

    @Test
    fun anUnknownOrOverflowingSpellingCannotKeepAnOlderTransitionAlive() {
        val updates = SuzakuChoiceUpdates()
        for ((start, before, after) in listOf(
            Triple(-1, 5, 2), Triple(0, 0, 2), Triple(1, 4, -1),
            Triple(Int.MAX_VALUE - 3, 5, 2), Triple(Int.MAX_VALUE - 3, 2, 5),
        )) {
            updates.replace(0, 5, 2)
            updates.replace(start, before, after)
            assertFalse(updates.consume(5, 5, 2, 2, -1, -1))
        }
    }

    @Test
    fun delayedChoiceAndSpaceCallbacksAreConsumedOnceEvenIfCoalesced() {
        val updates = SuzakuChoiceUpdates()
        updates.choice(3, 5)
        updates.separator(5)
        assertTrue(updates.consume(3, 3, 5, 5, -1, -1))
        assertTrue(updates.consume(5, 5, 6, 6, -1, -1))
        assertFalse(updates.consume(5, 5, 6, 6, -1, -1))
        updates.choice(3, 5)
        updates.separator(5)
        assertTrue(updates.consume(3, 3, 6, 6, -1, -1))
        assertFalse(updates.consume(3, 3, 5, 5, -1, -1))
    }

    @Test
    fun aSeparatorUsesThePendingReplacementOrOneKnownCaret() {
        val updates = SuzakuChoiceUpdates()
        updates.replace(3, 5, 2)
        updates.separator(8)
        assertTrue(updates.consume(8, 8, 6, 6, -1, -1))
        assertFalse(updates.consume(8, 8, 5, 5, -1, -1))
        updates.separator(8)
        assertTrue(updates.consume(8, 8, 9, 9, -1, -1))
        assertFalse(updates.consume(8, 8, 9, 9, -1, -1))
        updates.separator(null)
        assertFalse(updates.consume(0, 0, 1, 1, -1, -1))
        updates.separator(Int.MAX_VALUE)
        assertFalse(updates.consume(Int.MAX_VALUE, Int.MAX_VALUE, Int.MIN_VALUE, Int.MIN_VALUE, -1, -1))
    }

    @Test
    fun punctuationAndSpaceFollowOneCommitInAnyCallbackGrouping() {
        val updates = SuzakuChoiceUpdates()
        for (path in listOf(listOf(8, 5, 6, 7), listOf(8, 6, 7), listOf(8, 5, 7), listOf(8, 7))) {
            updates.replace(3, 5, 2)
            updates.separator(8)
            updates.separator(8)
            for ((from, to) in path.zipWithNext()) {
                assertTrue(updates.consume(from, from, to, to, -1, -1))
            }
            assertFalse(updates.consume(6, 6, 7, 7, -1, -1))
        }
        updates.separator(8)
        updates.separator(8)
        assertTrue(updates.consume(8, 8, 10, 10, -1, -1))
        assertFalse(updates.consume(8, 8, 9, 9, -1, -1))
    }

    @Test
    fun aClosedInlineMarkCanStillPrecedeSeparatePunctuationAndSpaceReports() {
        val updates = SuzakuChoiceUpdates()
        // hi, then a comma and a space. The same-position echo can acknowledge
        // the accepted word, and cannot consume the two later edits.
        for (carets in listOf(listOf(2, 2, 3, 4), listOf(2, 2, 4), listOf(2, 3, 4), listOf(2, 4))) {
            updates.replace(0, 2, 2)
            updates.closePreviousSpelling()
            updates.separator(2)
            updates.separator(2)
            for ((from, to) in carets.zipWithNext()) {
                assertTrue(updates.consume(from, from, to, to, -1, -1))
            }
            assertFalse(updates.consume(3, 3, 4, 4, -1, -1))
        }
        // A shorter accepted choice and a comma can also end at the old
        // position. The following space must still belong to that sequence.
        updates.replace(0, 2, 1)
        updates.closePreviousSpelling()
        updates.separator(2)
        updates.separator(2)
        assertTrue(updates.consume(2, 2, 2, 2, -1, -1))
        assertTrue(updates.consume(2, 2, 3, 3, -1, -1))
        assertFalse(updates.consume(3, 3, 4, 4, -1, -1))

        updates.replace(0, 2, 2)
        updates.closePreviousSpelling()
        updates.separator(2)
        assertTrue(updates.consume(2, 2, 2, 2, -1, -1))
        assertFalse(updates.consume(2, 2, 2, 2, -1, -1))
        assertFalse(updates.consume(2, 2, 3, 3, -1, -1))
    }

    @Test
    fun aDifferentSelectionOrMarkedLetterRetiresAllPendingSeparators() {
        val updates = SuzakuChoiceUpdates()
        for ((start, end, span) in listOf(Triple(6, 6, 5), Triple(6, 7, -1), Triple(8, 8, -1))) {
            updates.choice(3, 5)
            updates.separator(3)
            updates.separator(3)
            assertFalse(updates.consume(3, 3, start, end, span, if (span < 0) -1 else end))
            assertFalse(updates.consume(3, 3, 7, 7, -1, -1))
        }
        updates.separator(Int.MAX_VALUE - 1)
        updates.separator(Int.MAX_VALUE - 1)
        assertFalse(updates.consume(Int.MAX_VALUE - 1, Int.MAX_VALUE - 1, Int.MAX_VALUE, Int.MAX_VALUE, -1, -1))
    }

    @Test
    fun aRestartCanReportAnOlderCursorThanTheLastSelectionInTheSameField() {
        val updates = SuzakuChoiceUpdates()
        for (base in listOf(3, 7)) {
            updates.restarted(reported = 3, initial = 7)
            updates.separator(7)
            updates.separator(7)
            assertTrue(updates.consume(base, base, base + 1, base + 1, -1, -1))
            assertTrue(updates.consume(base + 1, base + 1, base + 2, base + 2, -1, -1))
            assertFalse(updates.consume(base, base, base + 2, base + 2, -1, -1))
        }
        updates.restarted(3, 7)
        updates.erase(7, 7)
        assertTrue(updates.consume(3, 3, 2, 2, -1, -1))
        assertFalse(updates.consume(7, 7, 6, 6, -1, -1))
    }

    @Test
    fun theRestartHintDoesNotCoverAnotherPositionSelectionOrChoice() {
        val updates = SuzakuChoiceUpdates()
        updates.restarted(3, 7)
        updates.separator(7)
        assertFalse(updates.consume(2, 2, 3, 3, -1, -1))
        updates.separator(7)
        assertFalse(updates.consume(3, 3, 4, 4, -1, -1))
        updates.restarted(3, 7)
        updates.separator(7)
        assertFalse(updates.consume(3, 3, 4, 4, 3, 4))
        updates.restarted(3, 7)
        updates.erase(7, 6)
        assertFalse(updates.consume(3, 3, 2, 2, -1, -1))
        updates.restarted(3, 7)
        updates.choice(7, 9)
        updates.separator(7)
        assertFalse(updates.consume(3, 3, 4, 4, -1, -1))
        updates.restarted(3, 7)
        updates.clear()
        updates.separator(7)
        assertFalse(updates.consume(3, 3, 4, 4, -1, -1))
        updates.restarted(Int.MAX_VALUE, 7)
        updates.separator(7)
        assertFalse(updates.consume(Int.MAX_VALUE, Int.MAX_VALUE, Int.MIN_VALUE, Int.MIN_VALUE, -1, -1))
    }

    @Test
    fun onlyOneHostCodePointOrTheExactSelectedRangeMayClose() {
        val updates = SuzakuChoiceUpdates()
        for ((start, end, target) in listOf(Triple(6, 6, 5), Triple(6, 6, 4), Triple(1, 1, 0),
            Triple(2, 7, 2), Triple(7, 2, 2))) {
            updates.erase(start, end)
            assertTrue(updates.erasing)
            assertTrue(updates.consume(start, end, target, target, -1, -1))
            assertFalse(updates.erasing)
            assertFalse(updates.consume(start, end, target, target, -1, -1))
        }
        updates.erase(7, 2)
        assertFalse(updates.consume(2, 7, 2, 2, -1, -1))
        updates.erase(7, 2)
        assertFalse(updates.consume(7, 2, 5, 5, -1, -1))
        updates.erase(4, 4)
        assertFalse(updates.consume(4, 4, 1, 1, -1, -1))
        updates.erase(4, 4)
        assertFalse(updates.consume(4, 4, 3, 3, 2, 3))
        assertFalse(updates.consume(4, 4, 3, 3, -1, -1))
        updates.erase(0, 0)
        assertFalse(updates.erasing)
        updates.erase(-1, 3)
        assertFalse(updates.erasing)
        updates.erase(6, 6)
        updates.clear()
        assertFalse(updates.consume(6, 6, 5, 5, -1, -1))
    }

    @Test
    fun consecutiveBackspacesKeepOneContinuousRunOfUnmarkedOffsets() {
        val updates = SuzakuChoiceUpdates()
        for (path in listOf(listOf(8, 6, 5, 3), listOf(8, 5, 3), listOf(8, 6, 3), listOf(8, 3))) {
            repeat(3) { updates.erase(8, 8) }
            for ((from, to) in path.zipWithNext()) {
                assertTrue(updates.consume(from, from, to, to, -1, -1))
            }
            assertFalse(updates.consume(3, 3, 2, 2, -1, -1))
        }
        updates.restarted(8, 12)
        repeat(2) { updates.erase(12, 12) }
        assertTrue(updates.consume(8, 8, 7, 7, -1, -1))
        updates.erase(7, 7)
        assertTrue(updates.consume(7, 7, 3, 3, -1, -1))
        assertFalse(updates.erasing)
    }

    @Test
    fun extraBackspacesDoNotCoverOtherMovementsOrCarryOverToASelection() {
        val updates = SuzakuChoiceUpdates()
        for ((from, to, marked) in listOf(Triple(8, 7, false), Triple(7, 4, false), Triple(7, 6, true))) {
            repeat(2) { updates.erase(8, 8) }
            assertTrue(updates.consume(8, 8, 7, 7, -1, -1))
            assertFalse(updates.consume(from, from, to, to, if (marked) to - 1 else -1, if (marked) to else -1))
            assertFalse(updates.consume(7, 7, 6, 6, -1, -1))
        }
        repeat(2) { updates.erase(8, 8) }
        assertFalse(updates.consume(8, 8, 3, 3, -1, -1))
        repeat(2) { updates.erase(8, 8) }
        updates.erase(8, 6)
        assertTrue(updates.consume(8, 6, 6, 6, -1, -1))
        assertFalse(updates.consume(6, 6, 5, 5, -1, -1))
        repeat(2) { updates.erase(1, 1) }
        assertTrue(updates.consume(1, 1, 0, 0, -1, -1))
        assertFalse(updates.erasing)
    }

    @Test
    fun endingAnOldSpellingAtTheSameCaretOwnsOnlyOneExactAcknowledgement() {
        val updates = SuzakuChoiceUpdates()
        updates.choice(2, 2)
        assertTrue(updates.consume(2, 2, 2, 2, -1, -1))
        assertFalse(updates.consume(2, 2, 2, 2, -1, -1))
        updates.choice(2, 2)
        assertFalse(updates.consume(2, 2, 3, 3, 2, 3))
        assertFalse(updates.consume(2, 2, 2, 2, -1, -1))
        updates.choice(2, 2)
        assertFalse(updates.consume(2, 2, 1, 1, -1, -1))
    }

    @Test
    fun realSelectionChangesAndReplacedFieldsInvalidateOutstandingCallbacks() {
        val updates = SuzakuChoiceUpdates()
        updates.choice(3, 5)
        assertFalse(updates.consume(3, 3, 5, 5, 2, 5))
        assertFalse(updates.consume(3, 3, 5, 5, -1, -1))
        updates.choice(3, 5)
        assertFalse(updates.consume(3, 3, 4, 5, -1, -1))
        updates.choice(3, 5)
        assertFalse(updates.consume(4, 4, 5, 5, -1, -1))
        updates.choice(3, 5)
        updates.separator(5)
        updates.clear()
        assertFalse(updates.consume(5, 5, 6, 6, -1, -1))
    }

    @Test
    fun englishRequiresExactlyOneDeliveredSpaceAndAnUnmovedCaret() {
        val choice = checkNotNull(SuzakuNextWord.afterChoice(3, 5, SuzakuInputLanguage.ENGLISH))
        assertTrue(choice.at(8, 8))
        assertTrue(choice.needsSpace)
        val spaced = checkNotNull(choice.afterSpace())
        assertFalse(spaced.needsSpace)
        assertTrue(spaced.at(9, 9))
        assertFalse(spaced.at(8, 8))
        assertFalse(spaced.at(9, 10))
        assertNull(spaced.afterSpace())
    }

    @Test
    fun chineseAndJapaneseContinueDirectlyAfterTheChosenText() {
        for (language in listOf(SuzakuInputLanguage.CHINESE, SuzakuInputLanguage.JAPANESE)) {
            val next = checkNotNull(SuzakuNextWord.afterChoice(2, "日本語".length, language))
            assertTrue(next.at(5, 5))
            assertFalse(next.needsSpace)
            assertNull(next.afterSpace())
        }
    }

    @Test
    fun unknownRangeAndLargeOrInvalidChoicesDoNotStartAContinuation() {
        val en = SuzakuInputLanguage.ENGLISH
        assertNull(SuzakuNextWord.afterChoice(-1, 4, en))
        assertNull(SuzakuNextWord.afterChoice(1, 0, en))
        assertNull(SuzakuNextWord.afterChoice(4, 97, en))
        assertNull(SuzakuNextWord.afterChoice(Int.MAX_VALUE, 1, en))
    }
}
