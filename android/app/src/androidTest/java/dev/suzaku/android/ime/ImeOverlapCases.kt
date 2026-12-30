package dev.suzaku.android.ime

import android.graphics.Rect
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.CompletionInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView

private fun ImeTestSession.pressWordAndLetter(word: View): Pair<TwoThumbStroke, View> {
    val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
    val h = softButton("h")
    stroke.send(MotionEvent.ACTION_DOWN, word)
    check(word.isPressed)
    stroke.send(MotionEvent.ACTION_POINTER_DOWN, word, h)
    check(word.isPressed && h.isPressed)
    return stroke to h
}

private fun ImeTestSession.overlapWordAndLetter(word: View, wordFirst: Boolean) {
    onMain {
        val (stroke, h) = pressWordAndLetter(word)
        if (wordFirst) {
            stroke.send(MotionEvent.ACTION_POINTER_UP, word, h, lifted = 0)
            check(h.isPressed)
            stroke.send(MotionEvent.ACTION_UP, h, lifted = 0)
        } else {
            stroke.send(MotionEvent.ACTION_POINTER_UP, word, h, lifted = 1)
            stroke.send(MotionEvent.ACTION_UP, word)
        }
    }
    instrumentation.waitForIdleSync()
}

private fun ImeTestSession.chooseThenContinue(word: View) {
    overlapWordAndLetter(word, wordFirst = true)
    onMain {
        val text = screen.first.text
        check(text.toString() == "你好h") {
            "Overlapping choice and letter, length=${text.length}, " +
                "start=${BaseInputConnection.getComposingSpanStart(text)}, " +
                "joinedOldReading=${text.toString() == "nihaoh"}"
        }
    }
    expect(screen.first, "你好h", 2)
    expect(screen.second, "")
    check(imeView("fanPreview") == null)
}

private fun ImeTestSession.firstLocalWord(): View {
    chooseLanguage("languageChinese")
    type("nihao")
    return visibleLocalGreeting()
}

private fun ImeTestSession.typeAcrossBoundary(first: String, expected: String) {
    await("both keys before a quick edit") {
        onMain { softButtonOrNull(first) != null && softButtonOrNull("h") != null }
    }
    onMain {
        val dock = ownedPanel().parent as SuzakuKeyboardDock
        TwoThumbStroke(dock).type(softButton(first), softButton("h"), reversed = false, drift = 0f)
    }
    continueReading(screen.first, expected)
}

private fun ImeTestSession.continueReading(field: EditText, prefix: String) {
    instrumentation.waitForIdleSync()
    expect(field, prefix + "h", prefix.length)
    type("ao")
    expect(field, prefix + "hao", prefix.length)
    check(onMain { field.selectionStart == prefix.length + 3 && field.selectionEnd == field.selectionStart })
}

internal fun ImeTestSession.punctuationAfterUnconvertedTextDoesNotEndTheNextReading() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    typeAcrossBoundary(".", "nihao.")
    click("candidateStrip", "好")
    expect(screen.first, "nihao.好")
    expect(screen.second, "")
}

internal fun ImeTestSession.aLiteralSpaceAndAnImmediateLetterKeepTheNextReadingEditable() {
    chooseLanguage("languageChinese")
    typeAcrossBoundary("Space", " ")
    click("candidateStrip", "好")
    expect(screen.first, " 好")
    expect(screen.second, "")
}

internal fun ImeTestSession.erasingTheLastLetterAndRetypingKeepsTheNewReadingEditable() {
    chooseLanguage("languageChinese")
    type("n")
    expect(screen.first, "n", 0)
    typeAcrossBoundary("Backspace", "")
    click("candidateStrip", "好")
    expect(screen.first, "好")
    expect(screen.second, "")
}

internal fun ImeTestSession.finishingAnUnconvertedSpellingAndRetypingStartsTheNextReading() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    typeAcrossBoundary(finishTyping, "nihao")
    click("candidateStrip", "好")
    expect(screen.first, "nihao好")
    expect(screen.second, "")
}

internal fun ImeTestSession.fastSelectionInAConversionsOnlyFieldRetainsTheNewReading() {
    onMain {
        screen.second.inputType = 0x000ac001
        screen.second.imeOptions = 0x40000006
    }
    focus(screen.second, R.string.candidate_switch_to_convert)
    chooseLanguage("languageChinese")
    type("nihao")
    overlapWordAndLetter(visibleLocalGreeting(), wordFirst = true)
    continueReading(screen.second, "你好")
    click("candidateStrip", "好")
    expect(screen.second, "你好好")
    expect(screen.first, "")
    check(imeView("smartAction") == null)
}

internal fun ImeTestSession.aFreshSmartReadingAfterAcceptingAWordUsesOnlyTheNewLetters() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        when (spelling) {
            "nihao" -> arrayOf("ok", "你好")
            "hao" -> arrayOf("ok", "好")
            else -> arrayOf("error")
        }
    }) {
        chooseLanguage("languageChinese")
        fun readyWord(expected: String): View {
            await("a fresh visible word of length ${expected.length}") {
                onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect()?.labels?.firstOrNull() == expected }
            }
            return onMain { checkNotNull(activeView(R.id.smartAction)) }
        }
        type("nihao")
        overlapWordAndLetter(readyWord("你好"), wordFirst = true)
        continueReading(screen.first, "你好")
        readyWord("好")
        click("smartAction")
        expect(screen.first, "你好好")
        type("nihao")
        readyWord("你好")
        click("smartAction")
        expect(screen.first, "你好好你好")
        expect(screen.second, "")
        check(calls.toList() == listOf("nihao", "hao", "nihao"))
    }
}

internal fun ImeTestSession.tappingALocalWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder() {
    chooseThenContinue(firstLocalWord())
}

internal fun ImeTestSession.typingBeforeChoosingTheLocalWordFollowsTheNewSpelling() {
    overlapWordAndLetter(firstLocalWord(), wordFirst = false)
    expect(screen.first, "nihaoh", 0)
    expect(screen.second, "")
    check(imeView("fanPreview") == null)
}

internal fun ImeTestSession.aFreshHostWordReleasedBeforeALetterReachesTheEditorExactlyOnce() {
    val chosen = java.util.concurrent.ConcurrentLinkedQueue<Long>()
    val field = completionField(chosen, "b")
    onMain {
        field.context.getSystemService(InputMethodManager::class.java)
            .displayCompletions(field, arrayOf(CompletionInfo(8, 0, "ook", "Book")))
    }
    fun offered() = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0) as? TextView
    await("a fully visible host word before a two-thumb edit") {
        onMain { offered()?.let { it.text.toString() == "Book" && it.showsWholeLine() } == true }
    }
    overlapWordAndLetter(onMain { checkNotNull(offered()) }, wordFirst = true)
    check(chosen.toList() == listOf(8L)) { "Host commits after an overlapping tap: ${chosen.size}" }
    expect(field, "bookh")
    expect(screen.second, "")
}

internal fun ImeTestSession.typingFirstDisarmsTheWordBeneathTheOtherThumb() {
    val word = firstLocalWord()
    val start = SystemClock.uptimeMillis()
    onMain {
        word.touch(MotionEvent.ACTION_DOWN, pressTime = start)
        check(word.isPressed && softButton("h").performClick())
        word.touch(MotionEvent.ACTION_UP, pressTime = start)
    }
    instrumentation.waitForIdleSync()
    expect(screen.first, "nihaoh", 0)
    check(imeView("fanPreview") == null)
}

private fun ImeTestSession.withDirectChineseWord(action: (View) -> Unit) {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("a direct model word before the next letter") {
            onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect() != null }
        }
        action(onMain { checkNotNull(activeView(R.id.smartAction)) })
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.tappingASmartWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder() = withDirectChineseWord(::chooseThenContinue)

private fun ImeTestSession.editWhileHoldingAWord(release: (View) -> Unit) {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("ok", "你好")
    }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        type("nihao")
        click("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        click("smartAction")
        fun visibleWord() = onMain {
            (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect()?.labels?.firstOrNull() == "你好"
        }
        await("an explicit request before overlapping the next key") { visibleWord() }
        release(onMain { checkNotNull(activeView(R.id.smartAction)) })
        expect(screen.first, "nihaoh", 0)
        await("an unpressed manual request for the edited spelling") {
            imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual)
        }
        check(calls.toList() == listOf("nihao"))
        click("smartAction")
        await("a fresh tap can still ask") { visibleWord() }
        check(calls.toList() == listOf("nihao", "nihaoh"))
        expect(screen.first, "nihaoh", 0)
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.releasingAnOldWordCannotAskForTheEditedSpellingInManualMode() =
    editWhileHoldingAWord { overlapWordAndLetter(it, wordFirst = false) }

internal fun ImeTestSession.releasingAnOldWordAfterTheNewPromptIsReadyStillNeedsAFreshTap() =
    editWhileHoldingAWord { word ->
        val stroke = onMain {
            val (stroke, h) = pressWordAndLetter(word)
            stroke.send(MotionEvent.ACTION_POINTER_UP, word, h, lifted = 1)
            stroke
        }
        await("the new request button before releasing the old word") {
            onMain {
                word === activeView(R.id.smartAction) && word.isClickable && !word.isPressed &&
                    word.contentDescription == captions.getString(R.string.smart_manual)
            }
        }
        onMain { stroke.send(MotionEvent.ACTION_UP, word) }
        instrumentation.waitForIdleSync()
    }

internal fun ImeTestSession.holdingASmartWordThroughTheLongPressOpensReviewOnlyOnce() = withDirectChineseWord { word ->
    val start = SystemClock.uptimeMillis()
    onMain { word.touch(MotionEvent.ACTION_DOWN, pressTime = start) }
    await("a held short conversion opens review") { imeView("fanPreview")?.text?.toString() == "你好" }
    onMain { word.touch(MotionEvent.ACTION_UP, pressTime = start) }
    instrumentation.waitForIdleSync()
    expect(screen.first, "nihao", 0)
    check(imeView("fanPreview")?.text?.toString() == "你好")
    click("fanCancel")
    expect(screen.first, "nihao", 0)
}

internal fun ImeTestSession.liftingOffALocalChoiceKeepsThePinyinUntilAnIntentionalTap() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    await("fully visible local first choice") {
        onMain {
            val word = (activeView(R.id.candidateStrip) as? LinearLayout)?.getChildAt(0) as? TextView
            word?.text?.contains("你好") == true && word.showsWholeLine()
        }
    }
    val word = onMain { ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0) }
    leaveCandidate(word)
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
}

internal fun ImeTestSession.liftingOffAnAiChoiceKeepsThePinyinWithoutResending() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("fully visible AI first choice") {
            onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect() != null }
        }
        leaveCandidate(onMain { ownedPanel().findViewById(R.id.smartAction) })
        click("smartAction")
        expect(screen.first, "你好")
        check(calls.get() == 1)
    }
}

private fun ImeTestSession.leaveCandidate(word: View) {
    // Deliver through the whole dock. A vertical exit can't turn into
    // a page or hide swipe. It may arrive only on UP or in a MOVE batch.
    for (back in listOf(false, true)) {
        onMain {
            val dock = ownedPanel().parent as SuzakuKeyboardDock
            val rect = Rect()
            word.getDrawingRect(rect)
            dock.offsetDescendantRectToMyCoords(word, rect)
            val x = rect.exactCenterX()
            val y = rect.exactCenterY()
            val outside = y + rect.height()
            val time = SystemClock.uptimeMillis()
            fun send(action: Int, at: Float) {
                val event = MotionEvent.obtain(time, time, action, x, at, 0)
                try {
                    if (action == MotionEvent.ACTION_MOVE) event.addBatch(time + 1, x, y, 1f, 1f, 0)
                    check(dock.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
            }
            send(MotionEvent.ACTION_DOWN, y)
            check(word.isPressed) { "The contact missed the intended word" }
            if (back) send(MotionEvent.ACTION_MOVE, outside)
            send(MotionEvent.ACTION_UP, if (back) y else outside)
        }
        instrumentation.waitForIdleSync()
        onMain {
            val text = screen.first.text
            check(text.toString() == "nihao") {
                "A cancelled candidate changed the text (returned=$back, length=${text.length}, " +
                    "composing=${BaseInputConnection.getComposingSpanStart(text)})"
            }
            check(!word.isPressed) { "Candidate stayed pressed after leaving its bounds" }
            check(activeView(R.id.candidateGrid) == null && word.isShown) {
                "Leaving a suggestion without a pull opened the grid (returned=$back)"
            }
        }
        check(imeView("fanPreview") == null)
        expect(screen.first, "nihao", 0)
    }
}

internal fun ImeTestSession.aClippedShortChoiceRequiresReviewBeforeItCanWrite() {
    withSmartModel({ _, _ -> arrayOf("ok", "你好", "你号") }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("unclipped short choices") {
            onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect() != null }
        }
        onMain {
            val panel = ownedPanel()
            val second = panel.findViewById<View>(R.id.smartSecond)
            check(second.isShown && second.width > 1)
            second.clipBounds = Rect(0, 0, second.width / 2, second.height)
            try {
                check(second.performClick())
            } finally {
                second.clipBounds = null
            }
        }
        instrumentation.waitForIdleSync()
        check(onMain { screen.first.text.toString() == "nihao" }) { "A partially visible choice wrote immediately" }
        expect(screen.first, "nihao", 0)
        await("the tapped suggestion can be read in full") { imeView("fanArc") != null }
        click("fanCancel")
        expect(screen.first, "nihao", 0)
        click("smartSecond")
        expect(screen.first, "你号")
    }
}

internal fun ImeTestSession.clickingAPartiallyVisibleLocalWordWithoutTouchStillRequiresReview() {
    type("he")
    expect(screen.first, "he", 0)
    val word = onMain {
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        val chip = strip.getChildAt(2) as TextView
        check(chip.showsWholeLine())
        val prior = chip.clipBounds
        val word = SuzakuNativeBridge.nativeCandidateLabel(1)
        check(word.isNotEmpty() && word != "he")
        try {
            chip.clipBounds = Rect(0, 0, chip.width / 2, chip.height)
            check(!chip.showsWholeLine() && chip.performClick())
        } finally {
            chip.clipBounds = prior
        }
        word
    }
    check(onMain { screen.first.text.toString() == "he" }) { "A clipped non-touch choice wrote immediately" }
    await("preview pending for the current local word") { imeView("fanPreview")?.text?.toString() == word }
    expect(screen.first, "he", 0)
    click("fanCancel")
    expect(screen.first, "he", 0)
    click("candidateStrip", word)
    expect(screen.first, word)
}

internal fun ImeTestSession.tappingTheCutEdgeOfALocalChoicePreviewsItWithoutWriting() {
    type("he")
    expect(screen.first, "he", 0)
    val word = onMain { SuzakuNativeBridge.nativeCandidateLabel(1) }
    check(word.isNotEmpty() && word != "he")
    fun touchWord(clipped: Boolean) {
        onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            val chip = strip.getChildAt(2) as TextView
            check(chip.text.toString().substringAfter(' ') == word)
            scroll.scrollTo(if (clipped) chip.left + chip.width / 2 else 0, 0)
            check(unclipped(chip) != clipped)
            if (!clipped) check(chip.showsWholeLine()) {
                val box = Rect().also { chip.getLocalVisibleRect(it) }
                val line = checkNotNull(chip.layout)
                "Uncut chip $box, width=${chip.width}, height=${chip.height}, " +
                    "padding=${chip.compoundPaddingLeft},${chip.totalPaddingTop}, " +
                    "scroll=${chip.scrollX},${chip.scrollY}, line=${line.getLineLeft(0)}.." +
                    "${line.getLineRight(0)}, width=${line.getLineWidth(0)}, height=${line.height}"
            }
            val x = (maxOf(chip.left - scroll.scrollX, 0) + chip.right - scroll.scrollX) / 2f
            val time = SystemClock.uptimeMillis()
            scroll.touch(MotionEvent.ACTION_DOWN, x, time)
            check(chip.isPressed)
            scroll.touch(MotionEvent.ACTION_UP, x, time)
        }
        instrumentation.waitForIdleSync()
    }
    touchWord(clipped = true)
    check(onMain { screen.first.text.toString() == "he" }) { "A half-visible local answer wrote immediately" }
    await("the complete local word in the preview") { imeView("fanPreview")?.text?.toString() == word }
    expect(screen.first, "he", 0)
    click("fanCancel")
    expect(screen.first, "he", 0)
    touchWord(clipped = false)
    expect(screen.first, word)
    check(imeView("fanArc") == null)
}

internal fun ImeTestSession.aWordRevealedUnderTheFingerStillNeedsAReview() {
    withSmartModel({ _, _ -> arrayOf("ok", "你好", "你号") }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("two short choices before the gesture") {
            onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect() != null }
        }
        onMain {
            val second = ownedPanel().findViewById<View>(R.id.smartSecond)
            check(second.isShown && second.width > 1)
            val x = second.width / 4f
            val down = SystemClock.uptimeMillis()
            second.clipBounds = Rect(0, 0, second.width / 2, second.height)
            try {
                second.touch(MotionEvent.ACTION_DOWN, x, down)
            } finally {
                second.clipBounds = null
            }
            second.touch(MotionEvent.ACTION_UP, x, down)
        }
        instrumentation.waitForIdleSync()
        check(onMain { screen.first.text.toString() == "nihao" }) { "A hidden word appeared under the finger and wrote" }
        await("review the answer that became visible during the tap") {
            imeView("fanPreview")?.text?.toString() == "你号"
        }
        click("fanCancel")
        expect(screen.first, "nihao", 0)
    }
}
