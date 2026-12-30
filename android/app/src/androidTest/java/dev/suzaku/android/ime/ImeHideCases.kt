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
    turnCandidatePage(forward = true)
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

private enum class WindowSwipe { LEFT, PULL_DOWN, SCROLL_UP }

// Exercise the actual IME and editor windows on the dedicated guest.
// Resolve every target from this test's own focused activity or keyboard.
private fun ImeTestSession.windowStroke(
    start: View, end: View = start, swipe: WindowSwipe? = null,
): Long {
    var firstMoveMs = -1L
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
        val origin = centre(start)
        when (swipe) {
            WindowSwipe.LEFT -> {
                val offset = start.width * 0.32f
                (origin.first + offset to origin.second) to (origin.first - offset to origin.second)
            }
            WindowSwipe.PULL_DOWN -> {
                val dy = 54f * start.resources.displayMetrics.density
                origin to (origin.first to origin.second + dy)
            }
            WindowSwipe.SCROLL_UP -> {
                val dy = start.height * .29f
                (origin.first to origin.second + dy) to (origin.first to origin.second - dy)
            }
            null -> origin to centre(end)
        }
    }
    val pressed = SystemClock.uptimeMillis()
    fun send(action: Int, fraction: Float) {
        val x = from.first + (to.first - from.first) * fraction
        val y = from.second + (to.second - from.second) * fraction
        val event = MotionEvent.obtain(pressed, SystemClock.uptimeMillis(), action, x, y, 0)
        try {
            if (action == MotionEvent.ACTION_MOVE && firstMoveMs < 0) firstMoveMs = event.eventTime - pressed
            instrumentation.sendPointerSync(event)
        } finally {
            event.recycle()
        }
    }
    send(MotionEvent.ACTION_DOWN, 0f)
    if (swipe == WindowSwipe.SCROLL_UP) {
        for (i in 1..5) send(MotionEvent.ACTION_MOVE, i / 5f)
        // Rest the finger at its destination before lifting to avoid a fling.
        SystemClock.sleep(125)
        send(MotionEvent.ACTION_MOVE, 1f)
    } else if (start !== end || swipe != null) send(MotionEvent.ACTION_MOVE, .6f)
    send(MotionEvent.ACTION_UP, 1f)
    return firstMoveMs
}

private fun ImeTestSession.prepareProtectedSpelling() {
    chooseLanguage("languageChinese")
    val typing = AssistantAccess.smart(context)
    val entry = checkNotNull(ModelCredentialStore(context).entry())
    val manual = TypingOptions(5_000, 3, false)
    typing.enable(entry, "fixture", "chat-completions", typing.read(), manual)
    expectMode(R.string.keyboard_tap, R.string.tune_balanced)
    type("ni")
    expect(screen.first, "ni", 0)
    typing.enable(entry, "replacement", "chat-completions", typing.read(), manual)
    await("this spelling belongs to the old profile") {
        imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_start_protected) &&
            imeView("smartAction") == null && imeView("candidateStrip") != null
    }
    expectMode(R.string.keyboard_local)
}

internal fun ImeTestSession.protectedPullStartingJustBeforeLongPressOpensTheGrid() =
    protectedPullAtLongPressBoundary(beforeTimeout = true)

internal fun ImeTestSession.protectedPullStartingAtLongPressLeavesTheStripAlone() =
    protectedPullAtLongPressBoundary(beforeTimeout = false)

private fun ImeTestSession.protectedPullAtLongPressBoundary(beforeTimeout: Boolean) {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你好")
    }) {
        prepareProtectedSpelling()
        expectPage(1)
        val panel = bounds(R.id.imePanel)
        val timeout = android.view.ViewConfiguration.getLongPressTimeout().toLong()
        val move = if (beforeTimeout) timeout - 1 else timeout
        val lift = timeout + 100
        onMain {
            val dock = ownedPanel().parent as SuzakuKeyboardDock
            val first = dock.findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0)
            checkCandidateTarget(first)
            val rect = Rect().also {
                first.getDrawingRect(it)
                dock.offsetDescendantRectToMyCoords(first, it)
            }
            // Match the window stroke's single MOVE at 60% of a 54 dp pull.
            // Only MotionEvent times vary. No long-press callback runs here.
            val down = SystemClock.uptimeMillis() - lift
            fun send(action: Int, dp: Float, elapsed: Long) {
                val event = MotionEvent.obtain(down, down + elapsed, action, rect.exactCenterX(),
                    rect.exactCenterY() + dp * dock.resources.displayMetrics.density, 0)
                try {
                    check(dock.dispatchTouchEvent(event)) { "Unhandled action=$action at +${elapsed}ms" }
                } finally {
                    event.recycle()
                }
            }
            send(MotionEvent.ACTION_DOWN, 0f, 0)
            check(first.isPressed)
            send(MotionEvent.ACTION_MOVE, 32.4f, move)
            check(dock.findViewById<View>(R.id.candidateGrid) == null)
            send(MotionEvent.ACTION_UP, 54f, lift)
            check(!first.isPressed)
            // The drawer attaches on UP. Wait for its layout separately below.
            val opened = dock.findViewById<View>(R.id.candidateGrid) != null
            check(opened == beforeTimeout) {
                "Grid=$opened for MOVE=+${move}ms, UP=+${lift}ms, long press=${timeout}ms"
            }
        }
        instrumentation.waitForIdleSync()
        expect(screen.first, "ni", 0)
        check(imeView("fanPreview") == null)
        if (beforeTimeout) {
            bounds(R.id.candidateGrid)
            check(onMain { gridWords().any { it.text.toString() == "你们" } })
            click("candidateReturn")
        }
        expectPage(1)
        check(bounds(R.id.imePanel) == panel && imeView("candidateGrid") == null)
        bounds(R.id.keyboardRows)
        check(imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_start_protected))
        check(imeView("smartAction") == null)
    }
    check(calls.get() == 0) { "Protected spelling reached the model fixture" }
}

// Replacing the recipient while composing must not turn an old spelling into
// a request, nor hide the local words when the user checks the source key.
internal fun ImeTestSession.aProtectedSpellingStillOpensOnTheFirstPull() {
    val requests = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        requests.add(spelling)
        arrayOf("ok", "你好")
    }) {
        prepareProtectedSpelling()
        val notice = checkNotNull(imeView("smartPause"))
        check(notice.text == captions.getString(R.string.smart_next_spelling))
        check(!notice.isClickable && !notice.isEnabled && !notice.isLongClickable)
        check(notice.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE)
        val source = bounds(R.id.smartPause)
        expectUnclipped(R.id.smartPause)
        captureKeyboard("next-spelling")
        windowStroke(onMain { checkNotNull(activeView(R.id.smartPause)) })
        expect(screen.first, "ni", 0)
        pullAndChooseNi("pull-protected")
        check(requests.isEmpty())
        type("nihao")
        expect(screen.first, "你们nihao", 2)
        await("manual completion available on the next spelling") { imeView("smartAction")?.isClickable == true }
        val action = checkNotNull(imeView("smartPause"))
        check(action.isClickable && action.isEnabled && action.isLongClickable)
        check(action.liveRegion == View.ACCESSIBILITY_LIVE_REGION_NONE)
        check(bounds(R.id.smartPause) == source)
        expectUnclipped(R.id.smartPause)
        captureKeyboard("new-spelling")
        click("smartAction")
        await("only the new spelling reached the fixture") { requests.toList() == listOf("nihao") }
        expect(screen.first, "你们nihao", 2)
    }
}

internal fun ImeTestSession.protectedSpellingInWriteKeepsLocalChoicesAcrossWords() {
    val requests = java.util.concurrent.ConcurrentLinkedQueue<Triple<String, String, Boolean>>()
    withSmartModel({ _, _ -> arrayOf("ok", "在") }, { _, text, before, full ->
        requests.add(Triple(text, before, full))
    }) {
        prepareProtectedSpelling()
        click("composePreview")
        expectWriting("ni")
        val notice = checkNotNull(imeView("smartPause"))
        check(notice.text == captions.getString(R.string.smart_local_now))
        check(notice.contentDescription == captions.getString(R.string.smart_write_local))
        check(!notice.isEnabled && !notice.isClickable && !notice.isLongClickable)
        check(notice.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE)
        expectUnclipped(R.id.smartPause)
        captureKeyboard("write-local")
        click("candidateStrip", "你")
        expectWriting("你")
        type("hao")
        expectWriting("你hao")
        check(imeView("smartAction") == null)
        check(imeView("smartPause")?.contentDescription == notice.contentDescription)
        expect(screen.first, "ni", 0)
        check(requests.isEmpty())
        click("writingExpand")
        click("writingClear")
        expectWriting("")
        click("writingExpand")
        type("zai")
        expectWriting("zai")
        await("manual completion in a new workspace draft") { imeView("smartAction")?.isClickable == true }
        check(requests.isEmpty())
        click("smartAction")
        await("only the fresh reading with no prior context") {
            requests.toList() == listOf(Triple("zai", "", false))
        }
        expectWriting("zai")
        expect(screen.first, "ni", 0)
    }
}

internal fun ImeTestSession.windowPullReachesALaterWordWithoutChangingPages() =
    pullAndChooseFromWindow("pull-before-choice")

internal fun ImeTestSession.pullAndChooseFromWindow(frame: String) {
    chooseLanguage("languageChinese")
    type("ni")
    pullAndChooseNi(frame)
}

private fun ImeTestSession.pullAndChooseNi(frame: String) {
    expectPage(1)
    val original = bounds(R.id.imePanel)
    val first = onMain {
        ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0).also {
            checkCandidateTarget(it)
        }
    }
    val firstMove = windowStroke(first, swipe = WindowSwipe.PULL_DOWN)
    try {
        bounds(R.id.candidateGrid)
    } catch (error: IllegalStateException) {
        val threshold = android.view.ViewConfiguration.getLongPressTimeout()
        throw IllegalStateException("${error.message}, first MOVE=+${firstMove}ms, long press=${threshold}ms", error)
    }
    check(bounds(R.id.imePanel) == original)
    expect(screen.first, "ni", 0)
    val (pane, later) = onMain {
        checkNotNull(activeView(R.id.candidateGrid)) to gridWords().single { it.text.toString() == "你们" }
    }
    // A short screen needs a second gesture. Never scroll the view directly
    // or tap a clipped word through its accessibility node.
    while (!onMain { unclipped(later) }) {
        val before = onMain {
            check(pane.canScrollVertically(1)) { "Could not reveal the later word at the end of the list" }
            pane.scrollY
        }
        windowStroke(pane, swipe = WindowSwipe.SCROLL_UP)
        await("an upward swipe scrolls the words", {
            onMain { "offset=$before to ${pane.scrollY}, current=${activeView(R.id.candidateGrid) === pane}" }
        }) { onMain { pane.scrollY > before } }
        expect(screen.first, "ni", 0)
        check(bounds(R.id.imePanel) == original)
    }
    onMain { checkCandidateTarget(later) }
    captureKeyboard(frame)
    windowStroke(later)
    expect(screen.first, "你们")
    expect(screen.second, "")
    check(bounds(R.id.imePanel) == original)
    check(imeView("keyboardRows") != null && imeView("candidateGrid") == null)
}

internal fun ImeTestSession.windowTouchesCanHideTapTheFieldAndContinueTheSecondPage() {
    fun tap(label: String) = windowStroke(onMain { softButton(label) })
    val settled = onMain { trackImeMotion() }
    fun performRoute() {
        await("the keyboard surface at its shown position") { onMain { settled(true) } }
        tap("n")
        tap("i")
        expectPage(1)
        val words = onMain {
            ownedPanel().findViewById<SuzakuCandidateScrollView>(R.id.candidateScroll).apply {
                scrollTo(getChildAt(0).width, 0)
            }
        }
        windowStroke(words, swipe = WindowSwipe.LEFT)
        expectPage(2)
        val source = onMain { softButton("s") }
        val destination = onMain { softButton("j") }
        val ime = hideFromEditor { windowStroke(source, destination) }
        await("the editor surface after the slide out") { onMain { settled(false) } }
        windowStroke(screen.first)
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
        windowStroke(first)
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

internal fun ImeTestSession.hideInSameEdit(change: () -> Unit) {
    onMain {
        // Some hosts coalesce edits until the end of the current UI turn.
        // Release the real EditText notifications without forging a caret.
        val field = focusedEditor
        field.beginBatchEdit()
        try {
            change()
            check(ownedPanel().findViewById<View>(R.id.toolCollapse).performClick())
        } finally {
            field.endBatchEdit()
        }
    }
}

private fun ImeTestSession.hideWithFirstBurst(reading: String) = hideInSameEdit {
    for (letter in reading) check(softButton(letter.toString()).performClick())
    check(SuzakuNativeBridge.nativeDisplayText() == reading)
}

// When a user taps while the app is processing a burst, Android can
// deliver all key actions and Hide before its first selection callback.
internal fun ImeTestSession.hidingInTheFirstTypingBurstRetainsTheVerifiedReading() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    hideAndTapEditor { click("toolCollapse") }
    click("candidateStrip", "你好")
    expect(screen.first, "你好")

    hideAndTapEditor { hideWithFirstBurst("mingtian") }
    expect(screen.first, "你好mingtian", 2)
    await("verified reading after the burst") { onMain {
        SuzakuNativeBridge.nativeDisplayText() == "mingtian"
    } }
    key("Backspace")
    expect(screen.first, "你好mingtia", 2)
    key("n")
    click("candidateStrip", "明天")
    expect(screen.first, "你好明天")
    expect(screen.second, "")
}

internal fun ImeTestSession.identicalFieldsCannotBorrowTheAnswerAndADeclinedAnchorKeepsTheText() {
    val sent = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val asked = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, spelling ->
        sent.add(spelling)
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        val other = onMain {
            screen.cursorField { flags ->
                check(flags == android.view.inputmethod.InputConnection.CURSOR_UPDATE_IMMEDIATE)
                asked.incrementAndGet()
                false
            }.apply {
                setText("nihao")
                setSelection(5)
            }
        }
        type("nihao")
        await("two original suggestions") { imeView("smartSecond")?.text?.toString() == "你号" }
        val old = onMain { ownedPanel().findViewById<View>(R.id.smartSecond) }
        hideFromEditor { click("toolCollapse") }
        focus(other, R.string.smart_idle)
        onMain { old.performClick() }
        expect(screen.first, "nihao")
        expect(other, "nihao")
        check(imeView("smartSecond") == null && asked.get() == 0)

        hideAndTapEditor { hideWithFirstBurst("mingtian") }
        await("one immediate check of the new spelling only", {
            "checks=${asked.get()}, replies=${sent.size}"
        }) { asked.get() == 1 }
        expect(other, "nihaomingtian")
        await("declining the anchor retires the new composition") {
            onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() }
        }
        check(imeView("smartSecond") == null)
        onMain { old.performClick() }
        key("x")
        expect(other, "nihaomingtianx", 13)
        expect(screen.first, "nihao")
        check(asked.get() == 1 && sent.toList() == listOf("nihao"))
    }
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
    turnCandidatePage(forward = true)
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

internal fun ImeTestSession.aBatchedCloseCannotCancelTheLetterTypedBeforeAnchorConfirmation() {
    // A single unmarked callback can acknowledge both the old edit and
    // its closure. It may name either the old or the final caret.
    for (from in listOf(2, 10)) {
        val field = onMain {
            screen.cursorField { true }.apply {
                setText("你好")
                setSelection(2)
            }
        }
        focus(field, R.string.candidate_empty)
        onMain { field.beginBatchEdit() }
        try {
            hideAndTapEditor { hideWithFirstBurst("mingtian") }
            onMain {
                val ime = inputService()
                check(field.selectionStart == 10 && field.selectionEnd == 10)
                check(softButton("x").performClick())
                check(SuzakuNativeBridge.nativeDisplayText() == "x")
                ime.onUpdateSelection(from, from, 10, 10, -1, -1)
                check(SuzakuNativeBridge.nativeDisplayText() == "x") {
                    "Closing a draft from offset $from cleared a newer letter"
                }
            }
        } finally {
            onMain { field.endBatchEdit() }
        }
        expect(field, "你好mingtianx", 10)
        key("y")
        expect(field, "你好mingtianxy", 10)
    }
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
    turnCandidatePage(forward = true)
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
    turnCandidatePage(forward = true)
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
    val foldedHand = onMain { !ownedPanel().findViewById<View>(R.id.toolHand).isShown }
    if (foldedHand) {
        // No candidate grid to open. More still adds the ordinary tools
        // row and keeps the mode controls available beside the empty hint.
        val idle = bounds(R.id.imePanel)
        showTool(R.id.toolHand)
        check(imeView("toolMore")?.isSelected == true && bounds(R.id.imePanel).height() > idle.height())
        check(imeView("candidateArea") != null)
        click("toolMore")
        await("empty keyboard returns") { imeView("toolHand") == null && visibleBounds(R.id.imePanel) == idle }
    }
    type("hi")
    expect(screen.first, "hi", 0)
    val original = bounds(R.id.imePanel)
    showTool(R.id.toolHand)
    // With choices, More shares the strip. The shortcut must stay
    // under the same finger until the gesture ends.
    val ready = bounds(R.id.imePanel)
    val letters = bounds(R.id.keyboardRows)
    leaveAction(R.id.toolHand, returnInside = true)
    check(preferences.hand == SuzakuHand.FULL && bounds(R.id.imePanel) == ready)
    check(bounds(R.id.keyboardRows) == letters)
    if (foldedHand) {
        check(imeView("toolMore")?.isSelected == true && ready == original)
        check(imeView("candidateExpandMore") != null && imeView("candidateArea") == null)
        click("toolMore")
        await("the spelling regains its choices") { imeView("toolHand") == null && imeView("candidateArea") != null }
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
