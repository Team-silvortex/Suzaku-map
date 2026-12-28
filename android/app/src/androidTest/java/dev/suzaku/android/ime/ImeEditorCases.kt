package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.os.Build
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.CompletionInfo
import android.view.inputmethod.InputMethodManager
import android.widget.LinearLayout
import android.widget.TextView

internal fun ImeTestSession.consecutiveTestEditorsWaitForWindowReleaseBeforeRelaunch() {
    fun focusedId() = automation.windows.firstOrNull {
        it.type == AccessibilityWindowInfo.TYPE_APPLICATION && it.isFocused
    }?.id
    repeat(3) {
        val old = screen
        val id = checkNotNull(focusedId())
        closeEditors()
        val attached = onMain { old.window.decorView.isAttachedToWindow }
        val next = focusedId()
        check(!attached && next != null && next != id) {
            "Editor teardown returned before focus transfer (attached=$attached, otherWindow=${next != null && next != id})"
        }
        openEditors()
        check(screen !== old)
        key("a")
        expect(screen.first, "a", 0)
    }
}

internal fun ImeTestSession.aRetiredReleaseCannotFinishTheNextBackspaceAfterChangingLanguage() {
    type("nix")
    expect(screen.first, "nix", 0)
    onMain {
        val first = softButton("Backspace")
        val t = SystemClock.uptimeMillis()
        first.touch(MotionEvent.ACTION_DOWN, pressTime = t - 30)
        check(ownedPanel().findViewById<View>(R.id.inputLanguage).performClick())
        check(!first.isPressed)
        val active = softButton("Backspace")
        active.touch(MotionEvent.ACTION_DOWN, pressTime = t)
        try {
            first.touch(MotionEvent.ACTION_UP, pressTime = t - 30)
            check(active.isPressed) { "A retired Backspace ended the next press" }
            check(SuzakuNativeBridge.nativeDisplayText() == "nix")
            active.touch(MotionEvent.ACTION_UP, pressTime = t)
        } finally {
            active.touch(MotionEvent.ACTION_CANCEL, pressTime = t)
        }
    }
    expectLanguage("中")
    expect(screen.first, "ni", 0)
    swipeFromEdge(true)
    expectPage(2)
    swipeFromEdge(false)
    expectPage(1)
    click("candidateStrip", "你")
    expect(screen.first, "你")
    expect(screen.second, "")
}

internal fun ImeTestSession.aLetterHeldAcrossAnEditorRestartNeedsAFreshTap() {
    chooseLanguage("languageChinese")
    val press = SystemClock.uptimeMillis()
    val previous = onMain {
        softButton("n").also {
            it.touch(MotionEvent.ACTION_DOWN, pressTime = press)
            check(it.isPressed)
        }
    }
    restartFirstEditor()
    onMain {
        check(!previous.isPressed)
        previous.touch(MotionEvent.ACTION_UP, pressTime = press)
    }
    instrumentation.waitForIdleSync()
    expect(screen.first, "")
    expect(screen.second, "")
    for (letter in listOf("n", "i")) {
        val time = SystemClock.uptimeMillis()
        onMain {
            val current = softButton(letter)
            current.touch(MotionEvent.ACTION_DOWN, pressTime = time)
            current.touch(MotionEvent.ACTION_UP, pressTime = time)
        }
    }
    expect(screen.first, "ni", 0)
    expectPage(1)
}

internal fun ImeTestSession.theSameSpellingInAnotherFieldCannotAdoptAReleaseFromBeforeRestart() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    val actions = java.util.concurrent.atomic.AtomicInteger()
    val press = SystemClock.uptimeMillis()
    val previous = onMain {
        screen.second.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true }
        val chip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).getChildAt(0)
        val held = listOf(softButton(finishTyping), chip)
        held.forEach { it.touch(MotionEvent.ACTION_DOWN, pressTime = press) }
        held
    }
    restartFirstEditor()
    if (Build.VERSION.SDK_INT >= 30) {
        expect(screen.first, "ni", 0)
        expectPage(1)
    } else {
        expect(screen.first, "ni")
    }
    focus(screen.second, R.string.candidate_empty)
    type("ni")
    expect(screen.second, "ni", 0)
    onMain {
        previous.forEach { it.touch(MotionEvent.ACTION_UP, pressTime = press) }
    }
    instrumentation.waitForIdleSync()
    expect(screen.first, "ni")
    expect(screen.second, "ni", 0)
    expectPage(1, screen.second)
    click("candidateStrip", "你")
    expect(screen.second, "你")
    check(actions.get() == 0)
}

private fun ImeTestSession.exerciseHostCompletions(moveCaret: Boolean) {
    val chosen = java.util.concurrent.ConcurrentLinkedQueue<Long>()
    val field = completionField(chosen, "ab")
    fun publish(id: Long, text: String): TextView {
        val (strip, previous) = onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val before = strip.getChildAt(0)
            field.context.getSystemService(InputMethodManager::class.java)
                .displayCompletions(field, arrayOf(CompletionInfo(id, 0, text, "Desk")))
            strip to before
        }
        var word: TextView? = null
        await("fresh host completion $id") {
            onMain {
                word = strip.getChildAt(0) as? TextView
                word?.let { it !== previous && it.text.toString() == "Desk" && it.showsWholeLine() } == true
            }
        }
        return checkNotNull(word)
    }

    val old = publish(1, "old")
    val down = SystemClock.uptimeMillis()
    onMain {
        old.touch(MotionEvent.ACTION_DOWN, pressTime = down)
        if (moveCaret) {
            field.setSelection(0)
        } else {
            check(softButton("c").performClick())
            check(!old.isAttachedToWindow) { "A second thumb can still select the previous host batch" }
        }
    }
    instrumentation.waitForIdleSync()
    onMain { old.touch(MotionEvent.ACTION_UP, pressTime = down) }
    instrumentation.waitForIdleSync()
    check(chosen.isEmpty()) { "The old completion reached the editor after the target changed" }
    expect(field, if (moveCaret) "ab" else "abc")
    check(onMain { !old.isAttachedToWindow }) { "Stale host choice remains tappable" }

    val replaced = publish(2, "second")
    val fresh = publish(3, "chosen")
    onMain { replaced.performClick() }
    instrumentation.waitForIdleSync()
    check(chosen.isEmpty())
    onMain {
        check(softButton("Show numbers").performClick())
        check(fresh.isShown && fresh.performClick())
    }
    expect(field, if (moveCaret) "chosenab" else "abcchosen")
    check(chosen.toList() == listOf(3L))
    focus(screen.second, R.string.candidate_empty)
    onMain { fresh.performClick() }
    instrumentation.waitForIdleSync()
    check(chosen.toList() == listOf(3L))
    expect(screen.second, "")
}

internal fun ImeTestSession.typingWithTheOtherThumbRetiresTheHostsPreviousCompletion() = exerciseHostCompletions(false)

internal fun ImeTestSession.movingTheCaretRetiresTheHostsPreviousCompletion() = exerciseHostCompletions(true)

internal fun ImeTestSession.aFreshHostSuggestionPublishedDuringAnEditCanStillBeSelected() {
    val chosen = java.util.concurrent.ConcurrentLinkedQueue<Long>()
    val field = completionField(chosen, "")
    val delivered = java.util.concurrent.atomic.AtomicInteger()
    onMain {
        val manager = field.context.getSystemService(InputMethodManager::class.java)
        field.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: android.text.Editable?) {
                if (s?.toString() == "b") {
                    delivered.incrementAndGet()
                    manager.displayCompletions(field, arrayOf(CompletionInfo(8, 0, "ook", "Book")))
                }
            }
        })
    }
    key("b")
    expect(field, "b")
    instrumentation.waitForIdleSync()
    check(delivered.get() == 1)
    click("candidateStrip", "Book")
    expect(field, "book")
    check(chosen.toList() == listOf(8L))
}

internal fun ImeTestSession.noSuggestionsKeepsPinyinAndRomajiConversionWithoutPrediction() {
    // Reproduce a multiline editor on the K50 without opening a real conversation.
    onMain {
        screen.second.inputType = 0x000ac001
        screen.second.imeOptions = 0x40000006
    }
    focus(screen.second, R.string.candidate_switch_to_convert)
    expectLanguage("EN")
    check(imeView("toolAssistant") == null)
    click("inputLanguage")
    expectLanguage("中")
    type("ni")
    expect(screen.second, "ni", 0)
    val labels = onMain {
        List(SuzakuNativeBridge.nativeCandidateCount()) { SuzakuNativeBridge.nativeCandidateLabel(it) }
    }
    check("你" in labels && "你好" !in labels && "你们" !in labels)
    type("hao")
    expect(screen.second, "nihao", 0)
    val portrait = bounds(R.id.imePanel)
    val landscape = landscapeFrom(portrait)
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
    awaitPanel("landscape Pinyin conversion", landscape)
    expect(screen.second, "nihao", 0)
    expectLanguage("中")
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
    awaitPanel("portrait Pinyin conversion") { it == portrait }
    expect(screen.second, "nihao", 0)
    repeat(5) { key("Backspace") }
    expect(screen.second, "")
    type("nihao")
    click("candidateStrip", "你好")
    expect(screen.second, "你好")
    check(onMain { SuzakuNativeBridge.nativeCandidateCount() } == 0)

    chooseLanguage("languageJapanese")
    expectLanguage("日")
    type("nihongo")
    expect(screen.second, "你好nihongo", 2)
    click("candidateStrip", "日本語")
    expect(screen.second, "你好日本語")
    chooseLanguage("languageEnglish")
    expectLanguage("EN")
    type("hel")
    expect(screen.second, "你好日本語hel")
    check(onMain { SuzakuNativeBridge.nativeCandidateCount() } == 0)
    focus(screen.password, R.string.candidate_secure_input)
    check(imeView("inputLanguage") == null)
    focus(screen.first, R.string.candidate_empty)
    type("hel")
    click("candidateStrip", "hello")
    expect(screen.first, "hello")
}

internal fun ImeTestSession.softKeysReplaceCompositionAndRespectEditorBoundaries() {
    expectLanguage("EN")
    val restingStrip = bounds(R.id.candidateStrip)
    val restingKeys = bounds(R.id.keyboardRows)
    if (Build.VERSION.SDK_INT >= 30) onMain {
        val panel = ownedPanel()
        val bars = panel.rootWindowInsets.getInsets(WindowInsets.Type.navigationBars())
        val rows = panel.findViewById<View>(R.id.keyboardRows)
        val location = IntArray(2)
        rows.getLocationInWindow(location)
        check(location[1] + rows.height <= panel.rootView.height - bars.bottom)
    }
    key("a")
    expect(screen.first, "a", 0)
    key("Backspace")
    expect(screen.first, "")
    type("hello w")
    expect(screen.first, "hello w", 0)
    key(finishTyping)
    expect(screen.first, "hello w")
    key("Space")
    type("hel")
    expect(screen.first, "hello w hel", 8)
    click("candidateStrip", "hello")
    expect(screen.first, "hello w hello")

    focus(screen.second, R.string.candidate_empty)
    type("nihao")
    expect(screen.second, "nihao", 0)
    click("inputLanguage")
    expectLanguage("中")
    expect(screen.second, "nihao", 0)
    check(bounds(R.id.candidateStrip).height() == restingStrip.height())
    check(bounds(R.id.keyboardRows) == restingKeys)
    click("candidateStrip", "你好")
    expect(screen.second, "你好")
    chooseLanguage("languageJapanese")
    expectLanguage("日")
    type("arigatou")
    expect(screen.second, "你好arigatou", 2)
    click("candidateStrip", "ありがとう")
    expect(screen.second, "你好ありがとう")
    click("inputLanguage")
    expectLanguage("中")
    chooseLanguage("languageEnglish")
    expectLanguage("EN")

    key("x")
    expect(screen.second, "你好ありがとうx", "你好ありがとう".length)
    focus(screen.password, R.string.candidate_secure_input)
    key("p")
    expect(screen.password, "p")
    focus(screen.number, R.string.candidate_direct_input)
    key("7")
    expect(screen.number, "7")
}
