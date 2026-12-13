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

// Android can report the commit and its following space after the next
// composition has started. Consume only the exact transitions we wrote,
// once, before the editor acknowledges any other selection or range.
internal class SuzakuChoiceUpdates {
    private var choiceFrom = -1
    private var choiceTo = -1
    private var spaceFrom = -1

    fun clear() {
        choiceFrom = -1
        choiceTo = -1
        spaceFrom = -1
    }

    fun choice(from: Int, to: Int) {
        clear()
        choiceFrom = from
        choiceTo = to
    }

    fun space(from: Int) {
        spaceFrom = from
    }

    fun consume(oldStart: Int, oldEnd: Int, start: Int, end: Int, rangeStart: Int, rangeEnd: Int): Boolean {
        if (oldStart >= 0 && oldStart == oldEnd && start == end && rangeStart == -1 && rangeEnd == -1) {
            if (oldStart == choiceFrom && start == choiceTo) {
                choiceFrom = -1
                return true
            }
            if (spaceFrom >= 0 && start == spaceFrom + 1 &&
                (oldStart == spaceFrom || oldStart == choiceFrom)
            ) {
                clear()
                return true
            }
        }
        clear()
        return false
    }
}
