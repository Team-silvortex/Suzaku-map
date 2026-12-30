package dev.suzaku.android.ime

// Use Android's UTF-16 composing range, never surrounding application text.
// A choice can only inform the next spelling at this exact insertion point.
internal class SuzakuNextWord private constructor(
    val caret: Int,
    val needsSpace: Boolean,
) {
    fun at(start: Int, end: Int) = start == caret && end == caret

    fun afterSpace(): SuzakuNextWord? =
        if (needsSpace && caret < Int.MAX_VALUE) SuzakuNextWord(caret + 1, false) else null

    companion object {
        fun afterChoice(
            composingStart: Int,
            acceptedLength: Int,
            language: SuzakuInputLanguage,
        ): SuzakuNextWord? {
            if (composingStart < 0 || acceptedLength !in 1..96 ||
                composingStart > Int.MAX_VALUE - acceptedLength
            ) return null
            return SuzakuNextWord(
                composingStart + acceptedLength,
                needsSpace = language == SuzakuInputLanguage.ENGLISH,
            )
        }
    }
}

// Some editors report an unmarked edit after the next composition has
// started. Match only the expected changes to offsets, never app text.
internal class SuzakuChoiceUpdates {
    private enum class Edit { NONE, CHOICE, CLOSE, SEPARATORS, ERASURE }

    private var edit = Edit.NONE
    private var beforeStart = -1
    private var beforeEnd = -1
    private var firstCaret = -1
    private var lastCaret = -1
    private var closingPreviousSpelling = false
    private var coalescedFrom: Int? = null
    private var pendingBackspaces = 0L
    private var previousCaret: Int? = null
    val erasing get() = edit == Edit.ERASURE

    fun clear() {
        edit = Edit.NONE
        beforeStart = -1
        beforeEnd = -1
        firstCaret = -1
        lastCaret = -1
        closingPreviousSpelling = false
        coalescedFrom = null
        pendingBackspaces = 0L
        previousCaret = null
    }

    // The same editor can publish a new selection and then restart with
    // *older* initial offsets. The first callback resolves that conflict.
    // Never use this hint to recover a spelling, move the caret or edit text.
    fun restarted(reported: Int?, initial: Int?) {
        clear()
        if (reported != null && reported >= 0 && initial != null && initial >= 0 && reported != initial) {
            previousCaret = reported
        }
    }

    fun choice(from: Int, to: Int) {
        clear()
        if (from < 0 || to < 0) return
        edit = Edit.CHOICE
        beforeStart = from
        beforeEnd = from
        firstCaret = to
        lastCaret = to
    }

    // An inline spelling may be closed before its initial caret is
    // reported. The app can coalesce both edits or report just the close.
    fun close(reported: Int?, end: Int) {
        choice(reported ?: end, end)
        if (edit == Edit.CHOICE) edit = Edit.CLOSE
    }

    fun insert(start: Int?, end: Int?, length: Int) {
        if (start == null || end == null) return clear()
        val left = minOf(start, end)
        if (left < 0 || length <= 0 || length > Int.MAX_VALUE - left) return clear()
        choice(start, left + length)
        beforeEnd = end
    }

    // A dispatched replacement may have left the old marked span intact.
    // If we close it, either the replacement or this exact unchanged caret
    // can be reported. Neither permits a second write.
    fun closePreviousSpelling() {
        closingPreviousSpelling = edit == Edit.CHOICE
    }

    fun replace(start: Int, before: Int, after: Int, pendingCaret: Int? = null) {
        if (start < 0 || before <= 0 || after < 0 || maxOf(before, after) > Int.MAX_VALUE - start) {
            return clear()
        }
        choice(start + before, start + after)
        // The initial spelling and its replacement can share one callback.
        coalescedFrom = pendingCaret?.takeIf { it >= 0 }
    }

    fun spellingReported() {
        // The editor reported the marked range separately. A replacement
        // can no longer be reported from the earlier caret.
        coalescedFrom = null
    }

    fun erase(start: Int, end: Int) {
        // A second tap can arrive before the editor reports the first.
        // Count only presses made at the same reported insertion point.
        val repeated = erasing && start == end && start == beforeStart && end == beforeEnd
        erasure(start, end, if (repeated) pendingBackspaces + 1 else 1)
    }

    private fun erasure(start: Int, end: Int, count: Long) {
        if (start < 0 || end < 0 || start == 0 && end == 0) return clear()
        // A selection collapses at its left boundary, in either direction.
        // One deleted scalar can occupy one or two UTF-16 units.
        edit = Edit.ERASURE
        beforeStart = start
        beforeEnd = end
        pendingBackspaces = if (start == end) minOf(start.toLong(), count) else 1
        lastCaret = if (start == end) start - 1 else minOf(start, end)
        firstCaret = if (start == end) maxOf(0L, start - 2L * pendingBackspaces).toInt() else lastCaret
    }

    private fun separators(from: Int, count: Int) {
        if (from < 0 || count < 1 || from > Int.MAX_VALUE - count) return clear()
        edit = Edit.SEPARATORS
        beforeStart = from
        beforeEnd = from
        firstCaret = from + 1
        lastCaret = from + count
    }

    fun separator(caret: Int?) {
        // A word, punctuation and a space can all reach the app before
        // its first callback. Each separator advances exactly one unit.
        when {
            edit == Edit.NONE -> separators(caret ?: -1, 1)
            erasing || lastCaret == Int.MAX_VALUE -> clear()
            else -> lastCaret++
        }
    }

    fun consume(oldStart: Int, oldEnd: Int, start: Int, end: Int, rangeStart: Int, rangeEnd: Int): Boolean {
        if (oldStart == previousCaret && oldStart == oldEnd && beforeStart == beforeEnd) {
            if (edit == Edit.SEPARATORS) separators(oldStart, lastCaret - beforeStart)
            else if (erasing) erasure(oldStart, oldEnd, pendingBackspaces)
        }
        previousCaret = null
        val original = oldStart == beforeStart && oldEnd == beforeEnd ||
            edit == Edit.CHOICE && oldStart == coalescedFrom && oldEnd == oldStart
        // Some apps skip the initial commit and report the following
        // separator against the new caret directly.
        val afterChoice = oldStart == oldEnd && oldStart == firstCaret &&
            (edit == Edit.CLOSE || edit == Edit.CHOICE && start > firstCaret)
        val unmarked = start == end && rangeStart == -1 && rangeEnd == -1
        // An unchanged caret may be the normal report for an equal-length
        // replacement, or a shorter word plus a separator. Consume that
        // prefix first so subsequent separators still have their own reports.
        val matches = edit != Edit.NONE && (original || afterChoice) && unmarked && start in firstCaret..lastCaret
        val closedOldMark = edit == Edit.CHOICE && closingPreviousSpelling && original &&
            unmarked && start == beforeStart
        if (matches && erasing && oldStart == oldEnd) {
            // A combined callback covers at least one press per two UTF-16
            // units. A later one must start exactly where this one ended.
            val remaining = pendingBackspaces - (oldStart - start + 1L) / 2
            if (remaining > 0) erasure(start, start, remaining) else clear()
        } else if (matches && !erasing && start < lastCaret) {
            // Consume a coalesced prefix once. The next echo must start here.
            separators(start, lastCaret - start)
        } else {
            clear()
        }
        return matches || closedOldMark
    }
}
