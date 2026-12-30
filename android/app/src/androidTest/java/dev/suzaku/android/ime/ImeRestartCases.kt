package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.os.Build
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.widget.TextView

internal fun ImeTestSession.restartingTheSameEditorKeepsThePinyinAndCandidates() {
    click("inputLanguage")
    expectLanguage("中")
    type("ni")
    expect(screen.first, "ni", 0)
    restartFirstEditor()
    if (Build.VERSION.SDK_INT < 30) {
        // No initial spelling to verify. Never adopt or replay the old letters.
        expect(screen.first, "ni")
        check(onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() })
        return
    }
    expect(screen.first, "ni", 0)
    check(onMain { SuzakuNativeBridge.nativeDisplayText() == "ni" })
    type("hao")
    expect(screen.first, "nihao", 0)
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
}

private enum class SpanClose { BEFORE_TURN, AFTER_TURN, AFTER_SECOND_REBUILD, REPLACED_RANGE, CHANGED_DURING_TURN, OTHER_FIELD }

internal fun ImeTestSession.aSpanClosedBeforeRotationRechecksTheOriginalSpelling() = replayClose(SpanClose.BEFORE_TURN)

internal fun ImeTestSession.aSpanClosedAfterRotationRechecksTheOriginalSpelling() = replayClose(SpanClose.AFTER_TURN)

internal fun ImeTestSession.aSecondRebuildKeepsThePendingSpellingCheck() = replayClose(SpanClose.AFTER_SECOND_REBUILD)

internal fun ImeTestSession.aNewRangeRetiresTheRotationDraftEvenAtTheSameCaret() = replayClose(SpanClose.REPLACED_RANGE)

internal fun ImeTestSession.aShorterRangeDuringRotationCannotRecoverTheLongerSpelling() =
    replayClose(SpanClose.CHANGED_DURING_TURN)

internal fun ImeTestSession.aShorterLiveSpanCannotDuplicateTheSpellingOnTheNextKey() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)
    val ime = onMain { inputService() }
    val original = Configuration(ime.resources.configuration)
    try {
        onMain {
            ime.onConfigurationChanged(Configuration(original).apply {
                orientation = if (orientation == Configuration.ORIENTATION_PORTRAIT)
                    Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT
            })
            replaceLiveSpan(ime, start = 2, end = 5)
        }
        instrumentation.waitForIdleSync()
        key("a")
        expect(screen.first, "nihaoa", 5)
        expect(screen.second, "")
    } finally {
        onMain { ime.onConfigurationChanged(original) }
    }
}

internal fun ImeTestSession.aWiderLiveSpanCannotReplaceAcceptedTextOnRelease() {
    chooseLanguage("languageChinese")
    type("ni")
    click("candidateStrip", "你")
    type("hao")
    expect(screen.first, "你hao", 1)
    val held = onMain {
        softButton(finishTyping).apply {
            touch(MotionEvent.ACTION_DOWN)
            check(isPressed)
            replaceLiveSpan(inputService(), start = 0, end = 4)
        }
    }
    instrumentation.waitForIdleSync()
    onMain { held.touch(MotionEvent.ACTION_UP) }
    expect(screen.first, "你hao")
    key("a")
    expect(screen.first, "你haoa", 4)
    expect(screen.second, "")
}

internal fun ImeTestSession.aFreshSpellingCanEndAtTheSameCaretAfterAChoice() {
    chooseLanguage("languageChinese")
    type("nihao")
    expect(screen.first, "nihao", 0)

    // Here the app is reporting our own three new letters. The range is
    // also 2..5, but the old spelling ended when we chose the word.
    onMain { screen.first.beginBatchEdit() }
    try {
        click("candidateStrip", "你好")
        type("hao")
        expect(screen.first, "你好hao", 2)
    } finally {
        onMain { screen.first.endBatchEdit() }
    }
    instrumentation.waitForIdleSync()
    expect(screen.first, "你好hao", 2)
    click("candidateStrip", "好")
    expect(screen.first, "你好好")
    expect(screen.second, "")
}

// Change the actual editor range as well as reporting it. No intervening
// close or restart can clear the previous spelling before the next key.
private fun ImeTestSession.replaceLiveSpan(ime: SuzakuInputMethodService, start: Int, end: Int) {
    val field = screen.first
    val connection = object : BaseInputConnection(field, true) {
        override fun getEditable() = field.editableText
    }
    check(connection.setComposingRegion(start, end))
    check(field.selectionStart == end && field.selectionEnd == end)
    check(BaseInputConnection.getComposingSpanStart(field.text) == start)
    check(BaseInputConnection.getComposingSpanEnd(field.text) == end)
    ime.onUpdateSelection(end, end, end, end, start, end)
}

internal fun ImeTestSession.anEarlyCloseCannotTransferTheSameSpellingToAnotherField() = replayClose(SpanClose.OTHER_FIELD)

private fun ImeTestSession.replayClose(order: SpanClose) {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("ok", "你好", "你号")
    }) {
        fun expectChoices(stage: String) {
            await("visible choices $stage for $order") {
                imeView("smartSecond")?.text?.toString() == "你号" && onMain {
                    (activeView(R.id.smartBar) as? SmartCandidateRail)
                        ?.firstDirect()?.labels?.firstOrNull() == "你好"
                }
            }
        }
        chooseLanguage("languageChinese")
        type("nihao")
        expect(screen.first, "nihao", 0)
        expectChoices("before the close")

        // Only the queued-close case needs a synchronous restart with real
        // initial text. The other restarts use Android's new connection.
        val queued = order == SpanClose.AFTER_SECOND_REBUILD
        val canCheck = Build.VERSION.SDK_INT >= 30
        val ime = if (queued && canCheck) restartFirstEditor() else onMain { inputService() }
        if (queued && canCheck) {
            expect(screen.first, "nihao", 0)
            expectChoices("before the second rebuild")
        }
        val original = Configuration(ime.resources.configuration)
        val turned = Configuration(original).apply {
            orientation = if (orientation == Configuration.ORIENTATION_PORTRAIT)
                Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT
        }
        fun close() {
            BaseInputConnection.removeComposingSpans(screen.first.text)
            check(BaseInputConnection.getComposingSpanStart(screen.first.text) == -1)
            ime.onUpdateSelection(5, 5, 5, 5, -1, -1)
            check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
        }
        try {
            val held = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
            when (order) {
                SpanClose.OTHER_FIELD -> {
                    onMain {
                        close()
                        ime.onConfigurationChanged(turned)
                        screen.second.imeOptions = screen.first.imeOptions
                        screen.second.setText("nihao")
                        screen.second.setSelection(5)
                        check(screen.second.requestFocus())
                    }
                    focus(screen.second, R.string.smart_idle)
                }
                SpanClose.BEFORE_TURN, SpanClose.REPLACED_RANGE -> restartFirstEditor {
                    close()
                    if (order == SpanClose.REPLACED_RANGE) ime.onUpdateSelection(5, 5, 5, 5, 2, 5)
                    ime.onConfigurationChanged(turned)
                }
                SpanClose.AFTER_TURN, SpanClose.CHANGED_DURING_TURN -> restartFirstEditor {
                    ime.onConfigurationChanged(turned)
                    val start = if (order == SpanClose.AFTER_TURN) 0 else 2
                    ime.onUpdateSelection(5, 5, 5, 5, start, 5)
                    close()
                }
                SpanClose.AFTER_SECOND_REBUILD -> onMain {
                    ime.onConfigurationChanged(turned)
                    ime.onStartInput(ime.currentInputEditorInfo, true)
                    ime.onConfigurationChanged(Configuration(turned))
                    close()
                }
            }
            instrumentation.waitForIdleSync()
            val same = order == SpanClose.BEFORE_TURN || order == SpanClose.AFTER_TURN || queued
            val restore = canCheck && same
            val start = if (restore) 0 else -1
            expect(screen.first, "nihao", start)
            if (restore) expectChoices("before release")
            onMain { held.touch(MotionEvent.ACTION_UP) }
            expect(screen.first, "nihao", start)
            if (restore) {
                expectChoices("after release")
                key(finishTyping)
                expect(screen.first, "你好")
            } else {
                check(onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() })
                check(imeView("smartSecond") == null)
            }
            expect(screen.second, if (order == SpanClose.OTHER_FIELD) "nihao" else "")
            check(calls.toList() == listOf("nihao"))
        } finally {
            onMain { ime.onConfigurationChanged(original) }
        }
    }
}

internal fun ImeTestSession.theRetiringPageIsReadOnlyAndExpiresIfThereIsNoReplacement() = retiringPage(restartFirst = false)

internal fun ImeTestSession.aLateCloseKeepsTheReadOnlyPageUntilTheEditorIsVerified() = retiringPage(restartFirst = true)

internal fun ImeTestSession.finishingTheReadOnlyPageMustNeverDispatchSend() = retiringPage(restartFirst = false, finish = true)

private fun ImeTestSession.retiringPage(restartFirst: Boolean, finish: Boolean = false) {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    if (finish) {
        onMain {
            screen.first.imeOptions = EditorInfo.IME_ACTION_SEND
            screen.first.setOnEditorActionListener { _, action, _ ->
                check(action == EditorInfo.IME_ACTION_SEND)
                actions.incrementAndGet()
                true
            }
        }
        restartFirstEditor()
    }
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
    expectPage(2)
    val canRestore = restartFirst && Build.VERSION.SDK_INT >= 30
    // Obtain real initial text for the restart case. Then deliver the
    // IME callbacks in a fixed order, leaving Android's display alone.
    val ime = if (canRestore) restartFirstEditor() else onMain { inputService() }
    expectPage(2)
    val original = Configuration(ime.resources.configuration)
    try {
        onMain {
            ime.onConfigurationChanged(Configuration(original).apply {
                orientation = if (orientation == Configuration.ORIENTATION_PORTRAIT)
                    Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT
            })
            val root = checkNotNull(ime.window.window).decorView
            val page = root.findViewById<ViewGroup>(R.id.candidateStrip).getChildAt(0) as TextView
            check(page.isShown && page.text.toString().endsWith("你们"))
            if (restartFirst) ime.onStartInput(ime.currentInputEditorInfo, true)
            ime.onUpdateSelection(2, 2, 2, 2, -1, -1)
            check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
            if (Build.VERSION.SDK_INT >= 30) {
                check(page.isShown && page.text.toString().endsWith("你们"))
                val strip = root.findViewById<ViewGroup>(R.id.candidateStrip)
                check(strip.getChildAt(0).performClick())
                check(!root.findViewById<View>(R.id.candidateScroll).performAccessibilityAction(R.id.candidatePrevious, null))
                checkNotNull((strip.parent as SuzakuCandidateScrollView).onPage)(-1)
                check(page.isShown && page.text.toString().endsWith("你们"))
                check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
                if (finish) {
                    val keys = root.findViewById<ViewGroup>(R.id.keyboardRows)
                    val row = keys.getChildAt(keys.childCount - 1) as ViewGroup
                    val confirm = row.getChildAt(row.childCount - 1)
                    check(confirm.contentDescription == confirm.context.getString(R.string.confirm_spelling))
                    check(confirm.performClick())
                }
            } else {
                check(!page.isShown)
            }
        }
        if (canRestore) {
            instrumentation.waitForIdleSync()
            expectPage(2)
            click("candidateStrip", "你们")
            expect(screen.first, "你们")
        } else {
            expect(screen.first, "ni")
            await("retiring spelling and page cleared without another connection") { onMain {
                val panel = activePanel() ?: return@onMain false
                (panel.findViewById<ViewGroup>(R.id.candidateStrip).getChildAt(0) as? TextView)
                    ?.let { it.isShown && it.text.toString().endsWith("你们") } != true &&
                    panel.findViewById<TextView>(R.id.composePreview).text.toString() != "ni"
            } }
            expect(screen.first, "ni")
            if (finish) {
                key("a")
                expect(screen.first, "nia", 2)
                check(actions.get() == 0) { "The last confirm action submitted the field" }
                key(finishTyping)
                expect(screen.first, "nia")
                key("Send")
                await("one deliberately submitted action") { actions.get() == 1 }
            }
        }
        expect(screen.second, "")
    } finally {
        onMain { ime.onConfigurationChanged(original) }
    }
}

internal fun ImeTestSession.rotationCannotAdoptIdenticalTextFromAnotherField() {
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
    expectPage(2)
    onMain {
        screen.second.setText("ni")
        screen.second.setSelection(2)
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        check(screen.second.requestFocus())
    }
    focus(screen.second, R.string.candidate_empty)
    awaitPanel("new field in landscape") {
        screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
    }
    expect(screen.second, "ni")
    check(!hasPageActions() && imeView("candidatePage") == null)
    key("a")
    expect(screen.second, "nia", 2)
    check(onMain { screen.first.text.toString() == "ni" })
}

internal fun ImeTestSession.repeatedTurnsKeepTheJapaneseDraftEditable() {
    chooseLanguage("languageJapanese")
    type("daijoubu")
    expect(screen.first, "daijoubu", 0)
    val portrait = bounds(R.id.imePanel)
    repeat(2) {
        val landscape = landscapeFrom(portrait)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape Japanese keyboard", landscape)
        expect(screen.first, "daijoubu", 0)
        key("Backspace")
        expect(screen.first, "daijoub", 0)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
        awaitPanel("portrait Japanese keyboard") { it == portrait }
        expect(screen.first, "daijoub", 0)
        key("u")
        expect(screen.first, "daijoubu", 0)
    }
    check(onMain { screen.first.selectionStart == 8 && screen.first.selectionEnd == 8 })
}

internal fun ImeTestSession.rotationCanContinueAnExistingSpellingWithoutDuplicatingThePrefix() {
    onMain {
        screen.first.setText("一 ")
        screen.first.setSelection(2)
    }
    type("hi")
    expect(screen.first, "一 hi", 2)
    val initial = bounds(R.id.imePanel)
    val landscape = landscapeFrom(initial)
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
    awaitPanel("landscape with a prefix", landscape)
    expect(screen.first, "一 hi", 2)
    key("t")
    expect(screen.first, "一 hit", 2)
    key("Backspace")
    expect(screen.first, "一 hi", 2)
    onMain { screen.first.setSelection(3) }
    expect(screen.first, "一 hi")
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
    awaitPanel("portrait after moving the caret") { it == initial }
    expect(screen.first, "一 hi")
    check(onMain { screen.first.selectionStart == 3 && screen.first.selectionEnd == 3 })
}
