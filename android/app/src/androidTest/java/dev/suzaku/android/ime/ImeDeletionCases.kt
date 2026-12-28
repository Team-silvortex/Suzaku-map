package dev.suzaku.android.ime

import android.os.SystemClock
import android.view.MotionEvent
import android.view.inputmethod.BaseInputConnection
import android.widget.EditText
import android.widget.LinearLayout

internal fun ImeTestSession.holdingBackspaceStopsAtTheStartOfTheCurrentDraft() {
    chooseLanguage("languageChinese")
    type("ni")
    click("candidateStrip", "你")
    type("hao")
    expect(screen.first, "你hao", 1)
    val backspace = onMain { softButton("Backspace").apply { touch(MotionEvent.ACTION_DOWN) } }
    try {
        await("repeat reaches the draft boundary") {
            onMain { screen.first.length() <= 1 }
        }
        // A few more ticks must not cross into the app's earlier text.
        SystemClock.sleep(3 * SuzakuKeyRepeatState().repeatIntervalMillis)
        check(onMain { screen.first.text.toString() == "你" && !backspace.isPressed }) {
            "Repeating past the draft erased accepted text or left Backspace armed"
        }
        onMain { backspace.touch(MotionEvent.ACTION_UP) }
    } finally {
        onMain { backspace.touch(MotionEvent.ACTION_CANCEL) }
    }
    expect(screen.first, "你")
    key("Backspace")
    expect(screen.first, "")
}

internal fun ImeTestSession.choosingWithTheOtherThumbCannotTurnHeldBackspaceIntoAnAppDeletion() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    onMain {
        val key = softButton("Backspace")
        key.touch(MotionEvent.ACTION_DOWN)
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        check(strip.getChildAt(0).performClick())
        key.touch(MotionEvent.ACTION_UP)
    }
    instrumentation.waitForIdleSync()
    check(onMain { screen.first.text.toString() == "你" }) { "The held key deleted the accepted word" }
    expect(screen.first, "你")
}

internal fun ImeTestSession.backspaceDeletesOnlyTheSelectedRangeInEitherDirection() {
    val text = "前⭐中间后"
    onMain {
        screen.second.setText(text)
        screen.second.setSelection(1, text.length - 1)
    }
    focus(screen.second, R.string.candidate_empty)
    key("Backspace")
    expect(screen.second, "前后")
    check(onMain { screen.second.selectionStart == 1 && screen.second.selectionEnd == 1 })
    key("a")
    await("new spelling exactly at the cleared range") {
        onMain {
            val edit = screen.second.text
            edit.toString() == "前a后" && BaseInputConnection.getComposingSpanStart(edit) == 1 &&
                BaseInputConnection.getComposingSpanEnd(edit) == 2
        }
    }
    onMain {
        screen.number.setText("12345")
        screen.number.setSelection(4, 1)
    }
    focus(screen.number, R.string.candidate_direct_input)
    key("Backspace")
    expect(screen.number, "15")
    check(onMain { screen.number.selectionStart == 1 && screen.number.selectionEnd == 1 })
    expect(screen.second, "前a后")
}

internal fun ImeTestSession.holdingBackspaceRemovesOneSelectionAndStopsBeforeItsNeighbour() {
    val text = "a🌍bc!"
    onMain {
        screen.second.setText(text)
        screen.second.setSelection(1, text.length - 1)
    }
    focus(screen.second, R.string.candidate_empty)
    val key = onMain { softButton("Backspace").apply { touch(MotionEvent.ACTION_DOWN) } }
    try {
        await("selected text deletion") { onMain { screen.second.length() < text.length } }
        SystemClock.sleep(3 * SuzakuKeyRepeatState().repeatIntervalMillis)
        check(onMain { screen.second.text.toString() == "a!" && !key.isPressed }) {
            "A held deletion crossed the selection boundary"
        }
        onMain { key.touch(MotionEvent.ACTION_UP) }
    } finally {
        onMain { key.touch(MotionEvent.ACTION_CANCEL) }
    }
    expect(screen.second, "a!")
    key("Backspace")
    expect(screen.second, "!")
}

internal fun ImeTestSession.changingSelectionDisarmsTheKeyHeldOverTheFormerCaret() {
    onMain {
        screen.second.setText("12345")
        screen.second.setSelection(5)
    }
    focus(screen.second, R.string.candidate_empty)
    val key = onMain {
        softButton("Backspace").apply {
            touch(MotionEvent.ACTION_DOWN)
            screen.second.setSelection(1, 4)
        }
    }
    try {
        await("changing the selection retired Backspace") {
            onMain { !key.isPressed || screen.second.length() != 5 }
        }
        onMain { key.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        check(onMain {
            screen.second.text.toString() == "12345" &&
                screen.second.selectionStart == 1 && screen.second.selectionEnd == 4
        }) { "A stale press changed the selected range or its neighbour" }
    } finally {
        onMain { key.touch(MotionEvent.ACTION_CANCEL) }
    }
    key("Backspace")
    expect(screen.second, "15")
}

internal fun ImeTestSession.aRefusedRangeDeletionCannotFallThroughToSurroundingText() {
    val clears = java.util.concurrent.atomic.AtomicInteger()
    val surrounding = java.util.concurrent.atomic.AtomicInteger()
    val field = onMain {
        screen.wrappedField { base ->
            object : android.view.inputmethod.InputConnectionWrapper(base, false) {
                override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
                    if (text?.isEmpty() == true) clears.incrementAndGet()
                    return false
                }
                override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int): Boolean {
                    surrounding.incrementAndGet()
                    return false
                }
            }
        }.apply {
            setText("before after")
            setSelection(1, 5)
        }
    }
    focus(field, R.string.candidate_empty)
    val delete = onMain { softButton("Backspace").apply { touch(MotionEvent.ACTION_DOWN) } }
    try {
        await("attempted deletion") { clears.get() + surrounding.get() > 0 }
        SystemClock.sleep(3 * SuzakuKeyRepeatState().repeatIntervalMillis)
        onMain { delete.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        check(clears.get() == 1 && surrounding.get() == 0)
        check(onMain { field.selectionStart == 1 && field.selectionEnd == 5 })
    } finally {
        onMain { delete.touch(MotionEvent.ACTION_CANCEL) }
    }
    expect(field, "before after")
}

private fun ImeTestSession.expectNewWord(field: EditText, prefix: String, suffix: String = "") {
    fun expectReading(reading: String) {
        await("a separate word after a fast edit", {
            onMain {
                val text = field.text
                "length=${text.length}, caret=${field.selectionStart}, " +
                    "span=${BaseInputConnection.getComposingSpanStart(text)}..${BaseInputConnection.getComposingSpanEnd(text)}"
            }
        }) {
            onMain {
                val text = field.text
                val caret = prefix.length + reading.length
                (prefix + reading + suffix).contentEquals(text) &&
                    field.selectionStart == caret && field.selectionEnd == caret &&
                    BaseInputConnection.getComposingSpanStart(text) == prefix.length &&
                    BaseInputConnection.getComposingSpanEnd(text) == caret
            }
        }
    }
    instrumentation.waitForIdleSync()
    expectReading("h")
    key("i")
    expectReading("hi")
}

private fun ImeTestSession.endPhraseAndStartWord(punctuation: String, expected: String) {
    await("the punctuation keys have settled") {
        onMain { softButtonOrNull(punctuation) != null && softButtonOrNull("Space") != null }
    }
    onMain {
        TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
            .roll(softButton(punctuation), softButton("Space"), softButton("h"))
    }
    expectNewWord(screen.first, expected)
    expect(screen.second, "")
}

internal fun ImeTestSession.aPeriodAndSpaceDoNotSplitTheNextWord() {
    endPhraseAndStartWord(".", ". ")
}

internal fun ImeTestSession.aCommaFinishingOneSpellingAndASpaceKeepTheNextWordTogether() {
    type("hi")
    expect(screen.first, "hi", 0)
    endPhraseAndStartWord(",", "hi, ")
}

private fun ImeTestSession.correctTextAndContinue(replaced: String, selected: Boolean, reversed: Boolean, presses: Int = 1) {
    val prefix = "ok "
    val suffix = "!"
    onMain {
        screen.second.setText(prefix + replaced + suffix)
        val end = prefix.length + replaced.length
        val start = if (selected) prefix.length else end
        if (reversed) screen.second.setSelection(end, start) else screen.second.setSelection(start, end)
    }
    focus(screen.second, R.string.candidate_empty)
    onMain {
        val dock = ownedPanel().parent as SuzakuKeyboardDock
        repeat(presses - 1) {
            val backspace = softButton("Backspace")
            TwoThumbStroke(dock).apply {
                send(MotionEvent.ACTION_DOWN, backspace)
                send(MotionEvent.ACTION_UP, backspace)
            }
        }
        TwoThumbStroke(dock).type(softButton("Backspace"), softButton("h"), reversed, drift = 0.12f)
    }
    expectNewWord(screen.second, prefix, suffix)
    expect(screen.first, "")
}

internal fun ImeTestSession.immediatelyRetypingAfterAHostDeletionKeepsBothNeighbours() {
    correctTextAndContinue("q", selected = false, reversed = false)
}

internal fun ImeTestSession.immediatelyRetypingAfterAnEmojiKeepsTheWholeNewWord() {
    correctTextAndContinue("🌍", selected = false, reversed = true)
}

internal fun ImeTestSession.immediatelyRetypingAfterASelectedRangeStartsOneNewWord() {
    correctTextAndContinue("xy", selected = true, reversed = false)
}

internal fun ImeTestSession.immediatelyRetypingAfterAReversedRangeStartsOneNewWord() {
    correctTextAndContinue("xy", selected = true, reversed = true)
}

internal fun ImeTestSession.aQuickDoubleBackspaceAndLetterKeepTheWholeNewWord() {
    correctTextAndContinue("xy", selected = false, reversed = false, presses = 2)
}

internal fun ImeTestSession.twoQuickBackspacesCanEraseBothWidthsBeforeAnOverlappingLetter() {
    correctTextAndContinue("x🌍", selected = false, reversed = true, presses = 2)
}

internal fun ImeTestSession.threeQuickBackspacesLeaveBothNeighboursAndTheNewWordIntact() {
    correctTextAndContinue("🌍y🌍", selected = false, reversed = false, presses = 3)
}

private fun ImeTestSession.backspaceBetweenTaps(extraReport: Pair<Int, Int>?) {
    onMain {
        screen.second.setText("ok 🌍🌍!")
        screen.second.setSelection(7)
    }
    focus(screen.second, R.string.candidate_empty)
    onMain {
        val service = inputService()
        val backspace = softButton("Backspace")
        // A local editor can report the deletion inside ACTION_UP.
        // Keep its own callback batched until the controlled ones finish.
        screen.second.beginBatchEdit()
        try {
            backspace.touch(MotionEvent.ACTION_DOWN)
            backspace.touch(MotionEvent.ACTION_UP)
            backspace.touch(MotionEvent.ACTION_DOWN)
            check(backspace.isPressed)
            service.onUpdateSelection(7, 7, 5, 5, -1, -1)
            check(backspace.isPressed) { "First deletion cancelled the next Backspace" }
            extraReport?.let { (from, to) ->
                // Nothing else was released or repeated at this point.
                service.onUpdateSelection(from, from, to, to, -1, -1)
                check(!backspace.isPressed) { "A second move kept an old Backspace armed" }
            }
            backspace.touch(MotionEvent.ACTION_UP)
        } finally {
            screen.second.endBatchEdit()
            backspace.touch(MotionEvent.ACTION_CANCEL)
        }
    }
    val remaining = if (extraReport == null) "ok !" else "ok 🌍!"
    val caret = remaining.length - 1
    await("only deliberate deletions between unchanged neighbours") {
        onMain {
            remaining.contentEquals(screen.second.text) &&
                screen.second.selectionStart == caret && screen.second.selectionEnd == caret
        }
    }
    expect(screen.first, "")
}

internal fun ImeTestSession.aBackspaceReportBetweenTheNextPressAndReleaseKeepsThatTap() {
    backspaceBetweenTaps(extraReport = null)
}

internal fun ImeTestSession.aSecondCaretMoveBeforeTheNextReleaseStillDisarmsBackspace() {
    backspaceBetweenTaps(extraReport = 5 to 3)
}

internal fun ImeTestSession.aDuplicateDeletionReportCannotProtectAnotherBackspace() {
    backspaceBetweenTaps(extraReport = 7 to 5)
}

internal fun ImeTestSession.individualLateBackspaceReportsCannotDetachTheFirstLetter() {
    onMain {
        screen.second.setText("ok x🌍!")
        screen.second.setSelection(6)
    }
    focus(screen.second, R.string.candidate_empty)
    // The in-process editor can coalesce all three edits. Hold its
    // automatic notification and reproduce a slow app's two individual
    // reports after H was released, before the marked range arrives.
    onMain { screen.second.beginBatchEdit() }
    try {
        onMain {
            val service = inputService()
            val dock = ownedPanel().parent as SuzakuKeyboardDock
            val backspace = softButton("Backspace")
            TwoThumbStroke(dock).apply {
                send(MotionEvent.ACTION_DOWN, backspace)
                send(MotionEvent.ACTION_UP, backspace)
            }
            TwoThumbStroke(dock).type(backspace, softButton("h"), reversed = true, drift = 0.12f)
            check(SuzakuNativeBridge.nativeDisplayText() == "h")
            service.onUpdateSelection(6, 6, 4, 4, -1, -1)
            check(SuzakuNativeBridge.nativeDisplayText() == "h")
            service.onUpdateSelection(4, 4, 3, 3, -1, -1)
            check(SuzakuNativeBridge.nativeDisplayText() == "h") { "Second Backspace split the new word" }
        }
        await("both deletions followed by H") {
            onMain { "ok h!".contentEquals(screen.second.text) && screen.second.selectionStart == 4 }
        }
    } finally {
        onMain { screen.second.endBatchEdit() }
    }
    expectNewWord(screen.second, "ok ", "!")
    expect(screen.first, "")
}

internal fun ImeTestSession.movingOnlyTheCaretCancelsAnEarlierBackspace() {
    onMain {
        screen.second.setText("abcde")
        screen.second.setSelection(5)
    }
    focus(screen.second, R.string.candidate_empty)
    val backspace = onMain {
        softButton("Backspace").apply {
            touch(MotionEvent.ACTION_DOWN)
            screen.second.setSelection(2)
        }
    }
    try {
        await("the caret moved before the first repeat") {
            onMain { !backspace.isPressed || screen.second.length() != 5 }
        }
        onMain { backspace.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        check(onMain { screen.second.text.toString() == "abcde" && screen.second.selectionStart == 2 }) {
            "An old Backspace followed the cursor"
        }
    } finally {
        onMain { backspace.touch(MotionEvent.ACTION_CANCEL) }
    }
    key("Backspace")
    await("a fresh press at the new caret") {
        onMain { screen.second.text.toString() == "acde" && screen.second.selectionStart == 1 }
    }
}

internal fun ImeTestSession.appTextCanRepeatUntilTheUserMovesTheCaret() {
    val initial = "ab😀cd😀efgh"
    val before = "ab😀cd"
    lateinit var field: EditText
    onMain {
        field = screen.wrappedField { base ->
            object : android.view.inputmethod.InputConnectionWrapper(base, false) {
                override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int): Boolean {
                    val result = super.deleteSurroundingTextInCodePoints(beforeLength, afterLength)
                    // Move between two repeat ticks without racing a test-thread sleep.
                    if (field.text.toString() == before) field.setSelection(1)
                    return result
                }
            }
        }
        field.setText(initial)
        field.setSelection(initial.length)
    }
    focus(field, R.string.candidate_empty)
    val backspace = onMain { softButton("Backspace").apply { touch(MotionEvent.ACTION_DOWN) } }
    try {
        await("repeat stopped at the manual cursor change") {
            onMain { !backspace.isPressed || field.length() < before.length }
        }
        onMain { backspace.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        check(onMain { field.text.toString() == before && field.selectionStart == 1 }) {
            "Repeat jumped to a different part of the field"
        }
    } finally {
        onMain { backspace.touch(MotionEvent.ACTION_CANCEL) }
    }
}
