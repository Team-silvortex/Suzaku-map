package dev.suzaku.android.ime

/**
 * Only the offsets that were current when Write opened, never selected text.
 * Reopening Check preserves the original replacement even if the keyboard has
 * cleared its local spelling since dispatching the first attempt.
 */
internal class WritingTarget(
    private val selectionStart: Int,
    private val selectionEnd: Int,
    composingStart: Int,
    private val spellingLength: Int,
    pendingCaret: Int?,
) {
    val replacesSpelling = spellingLength > 0
    val replacesSelection = !replacesSpelling && selectionStart >= 0 && selectionEnd >= 0 &&
        selectionStart != selectionEnd
    private val prior = pendingCaret?.takeIf {
        replacesSpelling && it >= 0 && selectionStart == it && selectionEnd == it
    }
    private val start = composingStart.takeIf { it >= 0 } ?: prior ?: -1

    // A batched editor may report the original marked text after the
    // author has begun revising it. Only the exact, still outstanding
    // report is about that spelling. A caret inside it is a new decision.
    fun reportsSpelling(
        pendingCaret: Int?, oldStart: Int, oldEnd: Int, newStart: Int, newEnd: Int,
        markStart: Int, markEnd: Int,
    ) = prior != null && prior == pendingCaret && oldStart == prior && oldEnd == prior &&
        markStart == start && markEnd > markStart && markEnd - markStart == spellingLength &&
        newStart == markEnd && newEnd == markEnd

    fun expect(updates: SuzakuChoiceUpdates, units: Int, pendingCaret: Int?) {
        if (replacesSpelling) {
            updates.replace(start, spellingLength, units, prior?.takeIf { it == pendingCaret })
        } else {
            updates.insert(selectionStart, selectionEnd, units)
        }
    }
}

// Keep only the last two explicit dispatch lengths. A cursor report has
// no text, transaction ID or success flag. It can explain a position,
// never prove that an editor accepted a particular revision.
internal class WritingAttempt(
    val target: WritingTarget,
    private val units: Int,
    private val revision: Long,
    previous: WritingAttempt? = null,
) {
    private val earlier = previous?.takeIf { it.target === target }?.units
    private val ambiguous = earlier == units && previous?.revision != revision

    enum class Report { UNRELATED, EARLIER, CURRENT }

    fun expect(updates: SuzakuChoiceUpdates, pendingCaret: Int?) = target.expect(updates, units, pendingCaret)

    fun afterEarlier(caret: WritingTarget) = WritingAttempt(caret, units, revision)

    fun report(
        current: Boolean, pendingCaret: Int?,
        oldStart: Int, oldEnd: Int, newStart: Int, newEnd: Int, markStart: Int, markEnd: Int,
        reviewing: Boolean = false,
    ): Report {
        if (current) {
            // An unchanged retry normally retires Check. If the writer has
            // reopened it, the same offset may still be the first of two
            // reports. Keep at most one exact follow-up for that passage.
            return if (ambiguous || reviewing && earlier == units) Report.EARLIER else Report.CURRENT
        }
        val before = earlier ?: return Report.UNRELATED
        // An editor may publish two distinct reports, or one collapsed
        // report for both inserts. An intermediate offset is a move.
        fun matches(length: Int): Boolean {
            val expected = SuzakuChoiceUpdates()
            target.expect(expected, length, pendingCaret)
            return expected.consume(oldStart, oldEnd, newStart, newEnd, markStart, markEnd)
        }
        return when {
            matches(before) -> Report.EARLIER
            units <= Int.MAX_VALUE - before && matches(before + units) -> Report.CURRENT
            else -> Report.UNRELATED
        }
    }
}
