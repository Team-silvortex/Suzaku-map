package dev.suzaku.android.ime

import android.graphics.Rect
import android.os.Build
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry

internal fun ImeTestSession.slidingBackCancelsTheHideWithoutMovingTheKeysOrChoosingAnything() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    val original = bounds(R.id.keyboardRows)
    val strip = bounds(R.id.candidateStrip)
    val drag = dragAcrossKeys("q", "p")
    var released = false
    try {
        check(bounds(R.id.keyboardRows) == original && bounds(R.id.candidateStrip) == strip)
        check(onMain { ownedPanel().findViewById<View>(R.id.toolCollapse).isActivated })
        captureKeyboard("letters-drag")
        onMain {
            drag(MotionEvent.ACTION_MOVE, .2f)
            check(!ownedPanel().findViewById<View>(R.id.toolCollapse).isActivated)
            drag(MotionEvent.ACTION_UP, 0f)
            released = true
        }
    } finally {
        if (!released) onMain { drag(MotionEvent.ACTION_CANCEL, 0f) }
    }
    expect(screen.first, "ni", 0)
    expectPage(1)
    check(bounds(R.id.keyboardRows) == original && bounds(R.id.candidateStrip) == strip)
    click("candidateStrip", "你")
    expect(screen.first, "你")
}

internal fun ImeTestSession.bothHorizontalDirectionsReturnToTheSameSpellingAndPage() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    click("candidateNext")
    expectPage(2)
    captureKeyboard("letters-with-draft")
    hideAndTapEditor { onKeys("w", "o") }
    expect(screen.first, "ni", 0)
    expectPage(2)
    captureKeyboard("letters-return")
    hideAndTapEditor { onKeys("k", "s") }
    expect(screen.first, "ni", 0)
    expectPage(2)
    type("hao")
    expect(screen.first, "nihao", 0)
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
    expect(screen.second, "")
}

// Exercise the actual IME and editor windows on the dedicated guest.
// Resolve every target from this test's own focused activity or keyboard.
internal fun ImeTestSession.windowTouchesCanHideTapTheFieldAndContinueTheSecondPage() {
    fun stroke(start: View, end: View = start) {
        val (from, to) = onMain {
            fun centre(view: View): Pair<Float, Float> {
                check(screen.hasWindowFocus() && screen.currentFocus === screen.first)
                check(view === screen.first || view.rootView === ownedPanel().rootView)
                val visible = Rect()
                check(view.isShown && view.getLocalVisibleRect(visible))
                val xy = IntArray(2).also(view::getLocationOnScreen)
                return (xy[0] + visible.exactCenterX() - view.scrollX) to
                    (xy[1] + visible.exactCenterY() - view.scrollY)
            }
            centre(start) to centre(end)
        }
        val pressed = SystemClock.uptimeMillis()
        fun send(action: Int, fraction: Float) {
            val x = from.first + (to.first - from.first) * fraction
            val y = from.second + (to.second - from.second) * fraction
            val event = MotionEvent.obtain(pressed, SystemClock.uptimeMillis(), action, x, y, 0)
            try {
                instrumentation.sendPointerSync(event)
            } finally {
                event.recycle()
            }
        }
        send(MotionEvent.ACTION_DOWN, 0f)
        if (start !== end) send(MotionEvent.ACTION_MOVE, .6f)
        send(MotionEvent.ACTION_UP, 1f)
    }
    fun tap(label: String) = stroke(onMain { softButton(label) })
    val settled = onMain { trackImeMotion() }
    fun performRoute() {
        await("the keyboard surface at its shown position") { onMain { settled(true) } }
        tap("n")
        tap("i")
        expectPage(1)
        stroke(onMain { ownedPanel().findViewById(R.id.candidateNext) })
        expectPage(2)
        val source = onMain { softButton("s") }
        val destination = onMain { softButton("j") }
        val ime = hideFromEditor { stroke(source, destination) }
        await("the editor surface after the slide out") { onMain { settled(false) } }
        stroke(screen.first)
        await("one tap on the same editor brings back the IME") { onMain { ime.isInputViewShown } }
        expectPage(2)
        check(imeView("compactBubbleButton") == null)
        await("the restored key faces at their screen coordinates") { onMain { settled(true) } }
        for (key in listOf("h", "a", "o")) tap(key)
        expect(screen.first, "nihao", 0)
        fun firstChoice() = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0)
        await("a readable first choice after continuing") {
            onMain {
                val first = firstChoice() as? TextView
                first != null && first.text.toString().substringAfter(' ') == "你好" && unclipped(first)
            }
        }
        val first = onMain { firstChoice() }
        stroke(first)
        expect(screen.first, "你好")
        expect(screen.second, "")
    }
    chooseLanguage("languageChinese")
    try {
        val arguments = InstrumentationRegistry.getArguments()
        val attempts = arguments.getString("routeTrials")?.toInt() ?: 1
        val restart = arguments.getString("routeEditor") != "continuous"
        require(attempts in 1..30)
        repeat(attempts) { iteration ->
            try {
                if (iteration > 0) {
                    // setText() can schedule another asynchronous input restart
                    // after restartInput() has returned. Clear through the IME.
                    tap("Backspace")
                    tap("Backspace")
                    expect(screen.first, "")
                    if (restart) restartFirstEditor()
                }
                performRoute()
            } catch (error: IllegalStateException) {
                throw AssertionError("Keyboard route ${iteration + 1} of $attempts", error)
            }
        }
    } finally {
        onMain {
            if (Build.VERSION.SDK_INT >= 30) screen.window.decorView.setWindowInsetsAnimationCallback(null)
        }
    }
}

internal fun ImeTestSession.aTapOnTheDownArrowHidesWithoutFolding() {
    type("hel")
    expect(screen.first, "hel", 0)
    hideAndTapEditor { click("toolCollapse") }
    expect(screen.first, "hel", 0)
    key("p")
    expect(screen.first, "help", 0)
}

internal fun ImeTestSession.keysAndPageSwipesKeepTheirOwnGestures() {
    chooseLanguage("languageChinese")
    type("ni")
    expectPage(1)
    onKeys("q", "p", MotionEvent.ACTION_CANCEL)
    onKeys("w", "e")
    onKeys("a", "p")
    onKeys("Backspace", "z")
    onKeys("Space", "Show numbers")
    expect(screen.first, "ni", 0)
    expectPage(1)
    swipeFromEdge(true)
    expectPage(2)
    swipeFromEdge(false)
    expectPage(1)
    expect(screen.first, "ni", 0)
}

internal fun ImeTestSession.anotherFieldCannotAcquireTheHiddenSpellingEvenIfItsTextMatches() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    onMain {
        screen.second.setText("ni")
        screen.second.setSelection(2)
    }
    hideFromEditor { onKeys("q", "p") }
    focus(screen.second, R.string.candidate_empty)
    expect(screen.first, "ni")
    expect(screen.second, "ni")
    type("hao")
    expect(screen.second, "nihao", 2)
    expect(screen.first, "ni")
}

internal fun ImeTestSession.movingTheCaretOrRemovingTheUnderlineLeavesTheLettersAlone() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    hideAndTapEditor(atStart = true) { click("toolCollapse") }
    expect(screen.first, "ni")
    check(onMain { screen.first.selectionStart == 0 && SuzakuNativeBridge.nativeDisplayText().isEmpty() })
    type("hao")
    await("a new spelling at the start") { onMain {
        val text = screen.first.text
        text.toString() == "haoni" && BaseInputConnection.getComposingSpanStart(text) == 0 &&
            BaseInputConnection.getComposingSpanEnd(text) == 3
    } }
    hideAndTapEditor(whileHidden = {
        onMain {
            // Identical characters, but the host ended the composition.
            BaseInputConnection.removeComposingSpans(screen.first.text)
            screen.first.setSelection(3)
        }
    }) { onKeys("w", "p") }
    expect(screen.first, "haoni")
    check(onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() })
    expect(screen.second, "")
}

internal fun ImeTestSession.systemBackCanReturnToTheSameSpellingWithoutCreatingABubble() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    click("candidateNext")
    expectPage(2)
    hideAndTapEditor { instrumentation.sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK) }
    expectPage(2)
    expect(screen.first, "ni", 0)
    key("Backspace")
    expect(screen.first, "n", 0)
}

internal fun ImeTestSession.refusingAnAnchorOrNeverAnsweringCannotOverwriteTheOldSpelling() {
    for (accept in listOf(false, true)) {
        val asked = java.util.concurrent.atomic.AtomicInteger()
        val field = onMain { screen.cursorField { flags ->
            if (flags == android.view.inputmethod.InputConnection.CURSOR_UPDATE_IMMEDIATE) asked.incrementAndGet()
            accept
        } }
        focus(field, R.string.candidate_empty)
        type("ni")
        expect(field, "ni", 0)
        hideAndTapEditor { onKeys("w", "o") }
        await("one immediate request, no monitoring") { asked.get() == 1 }
        expect(field, "ni")
        check(onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() })
        key("a")
        expect(field, "nia", 2)
        check(asked.get() == 1)
    }
}

internal fun ImeTestSession.arrivingAfterTheNextLetterCannotReviveAHiddenDraft() {
    val field = onMain { screen.cursorField { true } }
    focus(field, R.string.candidate_empty)
    type("ni")
    expect(field, "ni", 0)
    hideAndTapEditor { click("toolCollapse") }
    onMain {
        check(softButton("h").performClick())
        inputService().onUpdateCursorAnchorInfo(
            android.view.inputmethod.CursorAnchorInfo.Builder()
                .setSelectionRange(2, 2).setComposingText(0, "ni").build(),
        )
    }
    expect(field, "nih", 2)
    check(onMain { SuzakuNativeBridge.nativeDisplayText() == "h" })
    key("a")
    expect(field, "niha", 2)
    expect(screen.first, "")
}

internal fun ImeTestSession.aPrivateEditorGetsNoRestoreRequestAndKeepsItsLiteralText() {
    val asked = java.util.concurrent.atomic.AtomicInteger()
    val privateField = onMain {
        screen.cursorField { asked.incrementAndGet(); false }.apply {
            imeOptions = EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING or EditorInfo.IME_ACTION_DONE
        }
    }
    focus(privateField, R.string.candidate_empty)
    type("ni")
    expect(privateField, "ni", 0)
    hideAndTapEditor { onKeys("p", "q") }
    expect(privateField, "ni")
    key("x")
    expect(privateField, "nix", 2)
    check(asked.get() == 0)
    expect(screen.first, "")
}

internal fun ImeTestSession.anUnsolicitedAnchorWhileHiddenCannotEndTheSavedSpelling() {
    chooseLanguage("languageChinese")
    type("ni")
    expectPage(1)
    click("candidateNext")
    expectPage(2)
    val service = onMain { inputService() }
    hideAndTapEditor(whileHidden = {
        onMain {
            // Delivered out of order, before we have asked for a fresh anchor.
            service.onUpdateCursorAnchorInfo(
                android.view.inputmethod.CursorAnchorInfo.Builder()
                    .setSelectionRange(1, 1).setComposingText(0, "n").build(),
            )
        }
    }) { onKeys("x", "m") }
    expect(screen.first, "ni", 0)
    expectPage(2)
    key("h")
    expect(screen.first, "nih", 0)
}

internal fun ImeTestSession.rapidContinuationOnTheRestoredKeyboardNeedsNoAnimationDelay() {
    chooseLanguage("languageChinese")
    type("ni")
    click("candidateNext")
    expectPage(2)
    val ime = hideFromEditor { onKeys("j", "s") }
    onMain {
        val editor = screen.first
        val end = editor.width - editor.paddingRight - 1f
        editor.touch(MotionEvent.ACTION_DOWN, end)
        editor.touch(MotionEvent.ACTION_UP, end)
    }
    // Don't wait for an accessibility traversal or an animation. Use
    // coordinates local to the moving dock as soon as the span returns.
    await("restored composition ready for a burst in the same UI turn") {
        onMain {
            val panel = activePanel() ?: return@onMain false
            if (!ime.isInputViewShown || SuzakuNativeBridge.nativeDisplayText() != "ni") return@onMain false
            val dock = panel.parent as SuzakuKeyboardDock
            val origin = IntArray(2).also(dock::getLocationInWindow)
            for (letter in listOf("h", "a", "o")) {
                val key = softButton(letter)
                val xy = IntArray(2).also(key::getLocationInWindow)
                val x = xy[0] - origin[0] + key.width / 2f
                val y = xy[1] - origin[1] + key.height / 2f
                val time = SystemClock.uptimeMillis()
                for (action in listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP)) {
                    val event = MotionEvent.obtain(time, time, action, x, y, 0)
                    try {
                        check(dock.dispatchTouchEvent(event))
                    } finally {
                        event.recycle()
                    }
                }
            }
            check(SuzakuNativeBridge.nativeDisplayText() == "nihao")
            true
        }
    }
    expect(screen.first, "nihao", 0)
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
    expect(screen.second, "")
}

internal fun ImeTestSession.aPendingDialogCannotShowTheImeAndReopeningKeepsTheAttachedWindow() {
    fun ready() = onMain {
        val service = inputService()
        check(hasImeWindowToken(service.window.window))
        check(service.onShowInputRequested(android.view.inputmethod.InputMethod.SHOW_EXPLICIT, false))
    }
    onMain {
        check(!hasImeWindowToken(null))
        check(!hasImeWindowToken(android.app.Dialog(screen).window))
    }
    ready()
    hideAndTapEditor { click("toolCollapse") }
    ready()
    type("hi")
    expect(screen.first, "hi", 0)
}

internal fun ImeTestSession.slidingAwayFromHideOrTheLayoutShortcutLeavesTheDraftAndKeyboardInPlace() {
    type("hi")
    expect(screen.first, "hi", 0)
    val original = bounds(R.id.imePanel)
    val foldedHand = onMain { !ownedPanel().findViewById<View>(R.id.toolHand).isShown }
    showTool(R.id.toolHand)
    // Below 300 dp the hand lives in More. Opening that row is a
    // deliberate resize. Leaving the button must not move either row.
    val ready = bounds(R.id.imePanel)
    val letters = bounds(R.id.keyboardRows)
    leaveAction(R.id.toolHand, returnInside = true)
    check(preferences.hand == SuzakuHand.FULL && bounds(R.id.imePanel) == ready)
    check(bounds(R.id.keyboardRows) == letters)
    if (foldedHand) {
        check(imeView("toolMore")?.isSelected == true && ready.height() > original.height())
        click("toolMore")
        await("the extra row closes") { imeView("toolHand") == null }
    }
    check(bounds(R.id.imePanel) == original)
    leaveAction(R.id.toolCollapse, returnInside = false)
    check(bounds(R.id.imePanel) == original)
    await("keyboard stays on the original editor") {
        imeView("keyboardRows") != null && onMain { inputService().isInputViewShown }
    }
    expect(screen.first, "hi", 0)
    key("s")
    expect(screen.first, "his", 0)
}
