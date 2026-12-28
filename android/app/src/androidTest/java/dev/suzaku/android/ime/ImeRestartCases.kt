package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.os.Build
import android.view.View
import android.view.ViewGroup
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
    click("candidateNext")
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
            val page = root.findViewById<TextView>(R.id.candidatePage)
            check(page.isShown && page.text.toString() == "2/2")
            if (restartFirst) ime.onStartInput(ime.currentInputEditorInfo, true)
            ime.onUpdateSelection(2, 2, 2, 2, -1, -1)
            check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
            if (Build.VERSION.SDK_INT >= 30) {
                check(page.isShown && page.text.toString() == "2/2")
                val strip = root.findViewById<ViewGroup>(R.id.candidateStrip)
                check(strip.getChildAt(0).performClick())
                check(root.findViewById<View>(R.id.candidatePrevious).performClick())
                checkNotNull((strip.parent as SuzakuCandidateScrollView).onPage)(-1)
                check(page.isShown && page.text.toString() == "2/2")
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
                !panel.findViewById<View>(R.id.candidatePage).isShown &&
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
    click("candidateNext")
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
    check(imeView("candidatePage") == null)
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
