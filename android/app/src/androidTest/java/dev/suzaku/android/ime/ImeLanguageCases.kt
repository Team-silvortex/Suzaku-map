package dev.suzaku.android.ime

import android.graphics.Rect
import android.os.Build
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.widget.TextView

internal fun ImeTestSession.languageMenusReturnToTheSameRowAcrossWritingAndAssistant() {
    fun menu(): View {
        openLanguages()
        return onMain { ownedPanel().findViewById(R.id.languageJapanese) }
    }
    fun reject(old: View) {
        onMain {
            check(!old.isAttachedToWindow)
            old.performClick()
        }
        check(imeView("languagePicker") != null && imeView("inputLanguage") == null)
    }
    type("hi")
    expect(screen.first, "hi", 0)
    val quick = menu()
    click("languageCancel")
    click("composePreview")
    val writing = menu()
    reject(quick)
    click("languageChinese")
    expectLanguage("中")
    expectUnclipped(R.id.writingShort, R.id.inputLanguage)
    click("writingShort")
    expectLanguage("EN")
    check(imeView("composePreview")?.contentDescription != captions.getString(R.string.writing_resume))
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    val chat = menu()
    reject(writing)
    click("languageCancel")
    expectLanguage("EN")
    click("toolAssistant")
    openLanguages()
    reject(chat)
    click("languageCancel")
    expectLanguage("EN")
    check(preferences.languages == SuzakuLanguagePair())
    expect(screen.first, "hi", 0)
    click("composePreview")
    expectLanguage("中")
    click("writingShort")
    expectLanguage("EN")
    key("Backspace")
    expect(screen.first, "h", 0)
    click("composePreview")
    expectLanguage("中")
    onMain { check((activeView(R.id.writingText) as? TextView)?.text?.toString() == "h") }
    click("writingShort")
    expectLanguage("EN")
    focus(screen.second, R.string.candidate_empty)
    click("composePreview")
    expectLanguage("EN")
    onMain { check((activeView(R.id.writingText) as? TextView)?.text?.length == 0) }
    click("writingShort")
    expect(screen.first, "h", -1)
    expect(screen.second, "", -1)
}

internal fun ImeTestSession.languageChangesKeepTheDraftAndCancelThePreviousThumb() {
    type("niha")
    expect(screen.first, "niha", 0)
    onMain {
        val language = ownedPanel().findViewById<TextView>(R.id.inputLanguage)
        for (held in listOf("o", "Backspace")) {
            val oldKey = softButton(held)
            oldKey.touch(MotionEvent.ACTION_DOWN)
            check(oldKey.isPressed)
            check(language.performClick())
            check(!oldKey.isPressed)
            oldKey.touch(MotionEvent.ACTION_UP)
        }
        check(language.text.toString() == "EN")
        repeat(15) {
            for (expected in listOf("中", "EN")) {
                check(language.performClick())
                check(language.text.toString() == expected)
            }
        }
        check(language.performClick())
    }
    expectLanguage("中")
    chooseLanguage("languageJapanese")
    expectLanguage("日")
    click("inputLanguage")
    expectLanguage("中")
    chooseLanguage("languageChinese")
    check(preferences.languages.previous == SuzakuInputLanguage.JAPANESE)
    expect(screen.first, "niha", 0)
    key("Backspace")
    expect(screen.first, "nih", 0)
    type("ao")
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
    focus(screen.second, R.string.candidate_empty)
    expectLanguage("中")
    expect(screen.second, "")
    expect(screen.first, "你好")
}

internal fun ImeTestSession.choosingLanguagesNeverMovesTheAssistantOrTheDraft() {
    val assistant = bounds(R.id.toolAssistant)
    val typing = bounds(R.id.keyboardRows)
    captureKeyboard("stable-before")
    click("inputLanguage")
    type("ni")
    expectPage(1)
    turnCandidatePage(forward = true)
    expectPage(2)
    check(assistant == bounds(R.id.toolAssistant))
    captureKeyboard("stable-edit")
    openLanguages()
    check(typing == bounds(R.id.keyboardRows))
    expectUnclipped(R.id.languageEnglish, R.id.languageChinese, R.id.languageJapanese, R.id.languageCancel)
    captureKeyboard("language-choice")
    click("languageCancel")
    expectPage(2)
    check(assistant == bounds(R.id.toolAssistant))
    chooseLanguage("languageChinese")
    expectPage(2)
    click("inputLanguage")
    expectLanguage("EN")
    click("inputLanguage")
    expectLanguage("中")
    repeat(2) { key("Backspace") }
    expect(screen.first, "")
    check(typing == bounds(R.id.keyboardRows))
    check(assistant == bounds(R.id.toolAssistant))
    openLanguages()
    val stale = onMain { ownedPanel().findViewById<View>(R.id.languageJapanese) }
    focus(screen.second, R.string.candidate_empty)
    onMain {
        check(!stale.isAttachedToWindow)
        stale.performClick()
    }
    expectLanguage("中")
    expect(screen.second, "")
    check(preferences.languages == SuzakuLanguagePair(SuzakuInputLanguage.CHINESE))
    focus(screen.password, R.string.candidate_secure_input)
    check(imeView("inputLanguage") == null && imeView("languagePicker") == null)
}

private data class PickerWindow(val id: Int, val row: Rect)

private fun ImeTestSession.pickerWindow(name: String, expectedId: Int? = null): PickerWindow? {
    val window = automation.windows.singleOrNull { it.isFocused && it.isActive } ?: return null
    check(expectedId == null || window.id == expectedId) { "Another window took focus before Back" }
    val root = window.root?.takeIf { it.packageName == "android" } ?: return null
    val row = root.findAccessibilityNodeInfosByText(name).firstOrNull {
        it.isVisibleToUser && it.text?.toString() == name
    } ?: return null
    val bounds = Rect().also(row::getBoundsInScreen)
    return if (bounds.isEmpty) null else PickerWindow(window.id, bounds)
}

// The system dialog temporarily owns window focus. Send Back only to
// Android's active picker for this keyboard, never select another IME.
private fun ImeTestSession.cancelKeyboardPicker(changeTarget: () -> Unit = {}) {
    val name = captions.getString(R.string.ime_name)
    onMain {
        check(screen.hasWindowFocus() && screen.currentFocus === screen.first)
        check(softButton(captions.getString(R.string.globe_hint)).performLongClick())
    }
    // The row can move as Android finishes opening the picker. Its position
    // must settle separately before and after the editor change. The window
    // ID must stay the same. Both phases share one deadline and one Back.
    var ownerId: Int? = null
    var previous: PickerWindow? = null
    await("stable Android picker over the test editor", { "changed=${ownerId != null}, row=${previous != null}" }) {
        val editorFocused = onMain { screen.hasWindowFocus() }
        check(!editorFocused || ownerId == null) { "The editor regained focus before Back" }
        val current = if (editorFocused) null else pickerWindow(name, ownerId)
        val last = previous
        previous = current
        if (current == null || current != last) return@await false
        if (ownerId != null) return@await true
        ownerId = current.id
        previous = null
        onMain {
            check(!screen.hasWindowFocus())
            changeTarget()
        }
        false
    }
    check(automation.performGlobalAction(android.accessibilityservice.AccessibilityService.GLOBAL_ACTION_BACK))
    await("the original test window after cancelling the picker") {
        onMain { screen.hasWindowFocus() } && pickerWindow(name) == null
    }
}

internal fun ImeTestSession.cancellingTheKeyboardPickerDoesNotTransferPageTwoToAnIdenticalField() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    turnCandidatePage(forward = true)
    expectPage(2)
    if (Build.VERSION.SDK_INT >= 30) {
        // The initial suffix of a new connection is available from R.
        cancelKeyboardPicker()
        expect(screen.first, "ni", 0)
        expectPage(2)
        check(onMain { screen.first.selectionStart == 2 && screen.first.selectionEnd == 2 })
    }
    cancelKeyboardPicker {
        screen.second.setText("ni")
        screen.second.setSelection(2)
        check(screen.second.requestFocus())
    }
    focus(screen.second, R.string.candidate_empty)
    expect(screen.second, "ni")
    check(!hasPageActions() && imeView("candidatePage") == null)
    key("h")
    expect(screen.second, "nih", 2)
    expect(screen.first, "ni")
}

internal fun ImeTestSession.theKeyboardPickerCannotReplayARequestOrOfferAnAnswerInTheNextField() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        expect(screen.first, "nihao", 0)
        await("both fixture choices") { imeView("smartSecond")?.text?.toString() == "你号" }
        if (Build.VERSION.SDK_INT >= 30) {
            cancelKeyboardPicker()
            expect(screen.first, "nihao", 0)
            await("verified same answer after picker") { imeView("smartSecond")?.text?.toString() == "你号" }
            check(calls.toList() == listOf("nihao"))
        }
        cancelKeyboardPicker {
            screen.second.setText("nihao")
            screen.second.setSelection(5)
            check(screen.second.requestFocus())
        }
        focus(screen.second, R.string.smart_idle)
        check(imeView("smartSecond") == null && imeView("smartText")?.text?.toString() != "你好")
        expect(screen.first, "nihao")
        expect(screen.second, "nihao")
        check(calls.toList() == listOf("nihao"))
    }
}

internal fun ImeTestSession.holdingTheGlobeOpensOnlyThePickerAndIsCancelledOnLayoutChange() {
    val picked = java.util.concurrent.atomic.AtomicInteger()
    val switched = java.util.concurrent.atomic.AtomicInteger()
    val globe = onMain {
        softButton(captions.getString(R.string.globe_hint)).apply {
            setOnClickListener { switched.incrementAndGet() }
            setOnLongClickListener { picked.incrementAndGet(); true }
            touch(MotionEvent.ACTION_DOWN)
        }
    }
    await("keyboard picker long press") { picked.get() == 1 }
    onMain {
        globe.touch(MotionEvent.ACTION_UP)
        globe.touch(MotionEvent.ACTION_DOWN)
        softButton("Show numbers").performClick()
        globe.touch(MotionEvent.ACTION_UP)
    }
    instrumentation.waitForIdleSync()
    check(picked.get() == 1 && switched.get() == 0) { "A retired globe press switched the keyboard" }
    expect(screen.first, "")
}

internal fun ImeTestSession.aHeldSourceSwitchCannotFollowTheUserIntoAnotherEditor() {
    withSmartModel({ _, _ -> error("No generation expected") }) {
        val time = SystemClock.uptimeMillis()
        val held = onMain {
            checkNotNull(activeView(R.id.smartPause)).apply {
                touch(MotionEvent.ACTION_DOWN, pressTime = time)
                check(isPressed)
            }
        }
        focus(screen.second, R.string.smart_idle)
        onMain { held.touch(MotionEvent.ACTION_UP, pressTime = time) }
        instrumentation.waitForIdleSync()
        check(!SmartRequests.localSelected(context) && imeView("smartAction") != null) {
            "A release from the previous field changed sources"
        }
        click("smartPause")
        expectMode(R.string.keyboard_local)
        expect(screen.first, "")
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.slidingOffTheLanguageKeyOrAnOptionKeepsTheCurrentPageAndPreferredPair() {
    chooseLanguage("languageChinese")
    type("ni")
    expectPage(1)
    turnCandidatePage(forward = true)
    expectPage(2)
    val current = preferences.languages
    leaveAction(R.id.inputLanguage, returnInside = true)
    check(preferences.languages == current)
    expectLanguage("中")
    expectPage(2)
    holdChoice("inputLanguage")
    expectUnclipped(R.id.languageEnglish, R.id.languageChinese, R.id.languageJapanese)
    captureKeyboard("languages")
    leaveAction(R.id.languageJapanese, returnInside = false)
    check(preferences.languages == current && imeView("languagePicker") != null)
    click("languageCancel")
    expectPage(2)
    expect(screen.first, "ni", 0)
    click("inputLanguage")
    expectLanguage("EN")
    expect(screen.first, "ni", 0)
}
