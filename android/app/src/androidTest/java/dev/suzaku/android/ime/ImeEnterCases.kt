package dev.suzaku.android.ime

import android.graphics.Rect
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inputmethod.EditorInfo
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit

internal fun ImeTestSession.enterChoosesOnlyTheFullyDisplayedFirstConversionAndNeverSends() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    onMain { screen.first.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true } }
    withSmartModel({ _, text ->
        when (text) {
            "nihao" -> arrayOf("ok", "你好", "你号", "你好啊")
            "mingtianxiawu" -> arrayOf("ok", "明天下午我们去公园散步吧。")
            else -> arrayOf("empty")
        }
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("displayed short conversion") { imeView("smartThird") != null }
        key(finishTyping)
        expect(screen.first, "你好")
        type("nihao")
        await("new display of short options") { imeView("smartSecond") != null }
        click("smartSecond")
        expect(screen.first, "你好你号")
        type("mingtianxiawu")
        await("long review only") { imeView("smartCount") != null }
        key(finishTyping)
        expect(screen.first, "你好你号mingtianxiawu")
        type("ni")
        key(finishTyping)
        expect(screen.first, "你好你号mingtianxiawuni")
        check(actions.get() == 0 && imeView("fanArc") == null)
    }
}

internal fun ImeTestSession.aRetiredEnterCannotAdoptAnAnswerThatArrivedAfterPress() {
    val release = java.util.concurrent.CountDownLatch(1)
    val received = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, _ ->
        received.countDown()
        release.await(4, TimeUnit.SECONDS)
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        val stale = onMain { softButton("Done") }
        click("toolAssistant")
        expectChat(captions.getString(R.string.assistant_compose))
        click("toolAssistant")
        await("assistant closed") { imeView("assistantPanel") == null }
        type("nihao")
        check(received.await(3, TimeUnit.SECONDS))
        val enter = onMain {
            val current = softButton(finishTyping)
            check(current !== stale && !stale.isAttachedToWindow)
            check(!ownedPanel().findViewById<View>(R.id.smartSecond).isShown)
            current.touch(MotionEvent.ACTION_DOWN)
            current
        }
        release.countDown()
        await("answer after press") { imeView("smartSecond") != null }
        onMain {
            // Neither event may replace the live Enter's snapshot.
            stale.touch(MotionEvent.ACTION_DOWN)
            stale.touch(MotionEvent.ACTION_CANCEL)
            enter.touch(MotionEvent.ACTION_UP)
        }
        expect(screen.first, "nihao")
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.heldEnterCannotFollowIdenticalAnswersAcrossSourcesOrEditors() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, spelling ->
        if (spelling == "nihao") {
            calls.incrementAndGet()
            arrayOf("ok", "你好", "你号")
        } else arrayOf("empty")
    }) {
        fun displayed(round: Int) {
            await("the same visible conversion on round $round") {
                calls.get() == round && onMain {
                    (activeView(R.id.smartBar) as? SmartCandidateRail)
                        ?.firstDirect()?.labels?.firstOrNull() == "你好"
                }
            }
        }
        chooseLanguage("languageChinese")
        type("nihao")
        displayed(1)
        val switch = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        click("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        click("smartAction")
        displayed(2)
        onMain { switch.touch(MotionEvent.ACTION_UP) }
        expect(screen.first, "nihao", 0)
        displayed(2)

        val move = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
        focus(screen.second, R.string.smart_idle)
        type("nihao")
        displayed(3)
        onMain { move.touch(MotionEvent.ACTION_UP) }
        expect(screen.second, "nihao", 0)
        check(onMain { screen.first.text.toString() == "nihao" })
        displayed(3)
        click("smartAction")
        expect(screen.second, "你好")
        check(calls.get() == 3)
    }
}

internal fun ImeTestSession.lateAnswerBetweenPressAndReleaseCannotBecomeATapOrAnEnterChoice() {
    val release = java.util.concurrent.CountDownLatch(1)
    val received = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, _ ->
        received.countDown()
        release.await(4, TimeUnit.SECONDS)
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        check(received.await(3, TimeUnit.SECONDS))
        val (enter, stop) = onMain {
            val enter = softButton(finishTyping)
            val stop = ownedPanel().findViewById<View>(R.id.smartAction)
            enter.touch(MotionEvent.ACTION_DOWN)
            stop.touch(MotionEvent.ACTION_DOWN)
            enter to stop
        }
        release.countDown()
        await("new answer while both thumbs are down") { imeView("smartSecond") != null }
        onMain { stop.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        expect(screen.first, "nihao", 0)
        check(imeView("fanArc") == null && imeView("smartSecond") != null)
        onMain { enter.touch(MotionEvent.ACTION_UP) }
        expect(screen.first, "nihao")
        check(imeView("smartSecond") == null)
    }
}

internal fun ImeTestSession.finishingTheDraftWithTheOtherThumbDisarmsAHeldEditorAction() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    onMain { screen.first.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true } }

    fun holdEnter(label: String = finishTyping) = onMain { softButton(label).apply { touch(MotionEvent.ACTION_DOWN) } }
    fun releaseWithoutSending(enter: View) {
        onMain { enter.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        check(actions.get() == 0) { "A draft Enter turned into an editor action" }
    }

    chooseLanguage("languageChinese")
    type("ni")
    val selecting = holdEnter()
    click("candidateStrip", "你")
    expect(screen.first, "你")
    releaseWithoutSending(selecting)
    type("a")
    val deleting = holdEnter()
    key("Backspace")
    expect(screen.first, "你")
    releaseWithoutSending(deleting)
    val editing = holdEnter("Done")
    type("ni")
    releaseWithoutSending(editing)
    expect(screen.first, "你ni", 1)
    key(finishTyping)
    expect(screen.first, "你ni")
    check(actions.get() == 0)
    key("Done")
    await("a fresh editor action") { actions.get() == 1 }
}

internal fun ImeTestSession.sendOnlyAppearsAfterTheDraftIsFinished() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    onMain {
        screen.first.imeOptions = EditorInfo.IME_ACTION_SEND
        screen.first.setOnEditorActionListener { _, action, _ ->
            check(action == EditorInfo.IME_ACTION_SEND)
            actions.incrementAndGet()
            true
        }
    }
    restartFirstEditor()
    val send = onMain { softButton("Send") }
    val finish = captions.getString(R.string.confirm_spelling)
    captureKeyboard("letters-send")
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    onMain {
        check(softButton(finish) === send)
        check((send as TextView).text.isEmpty())
        send.touch(MotionEvent.ACTION_DOWN)
    }
    click("candidateStrip", "你")
    expect(screen.first, "你")
    onMain {
        check(softButton("Send") === send)
        send.touch(MotionEvent.ACTION_UP)
    }
    instrumentation.waitForIdleSync()
    check(actions.get() == 0)
    type("hao")
    key(finish)
    expect(screen.first, "你hao")
    check(actions.get() == 0)
    key("Send")
    await("fresh, explicit Send") { actions.get() == 1 }
}

internal fun ImeTestSession.enterWhileTheEditorIsVerifyingSpellingMustNotSend() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    val attempt = FutureTask {
        val rows = ownedPanel().findViewById<LinearLayout>(R.id.keyboardRows)
        val last = rows.getChildAt(rows.childCount - 1) as LinearLayout
        val enter = last.getChildAt(last.childCount - 1)
        val confirms = enter.contentDescription == finishTyping
        enter.touch(MotionEvent.ACTION_DOWN)
        enter.touch(MotionEvent.ACTION_UP)
        confirms
    }
    val field = onMain {
        screen.cursorField {
            screen.first.post(attempt)
            true
        }.apply {
            imeOptions = EditorInfo.IME_ACTION_SEND
            setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true }
        }
    }
    focus(field, R.string.candidate_empty)
    type("ni")
    expect(field, "ni", 0)
    hideAndTapEditor { onKeys("q", "p") }
    val confirms = attempt.get(3, TimeUnit.SECONDS)
    expect(field, "ni")
    instrumentation.waitForIdleSync()
    check(actions.get() == 0 && confirms) { "Pending draft exposed Send, submissions=${actions.get()}" }
    key("Send")
    await("one fresh Send after a deliberate confirmation") { actions.get() == 1 }
}

internal fun ImeTestSession.enterRequiresAnUnclippedAnswerAtBothEdgesOfThePress() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    onMain { screen.first.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true } }
    withSmartModel({ _, _ -> arrayOf("ok", "你好", "你号") }) {
        chooseLanguage("languageChinese")
        fun ready() {
            type("nihao")
            await("a complete answer in the live rail") {
                onMain { (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect() != null }
            }
        }
        for (clipFirst in listOf(false, true)) {
            ready()
            onMain {
                val enter = softButton(finishTyping)
                val bar = ownedPanel().findViewById<View>(R.id.smartBar)
                val crop = Rect(0, 0, 1, bar.height)
                try {
                    if (clipFirst) bar.clipBounds = crop
                    enter.touch(MotionEvent.ACTION_DOWN)
                    bar.clipBounds = if (clipFirst) null else crop
                    enter.touch(MotionEvent.ACTION_UP)
                } finally {
                    bar.clipBounds = null
                    enter.touch(MotionEvent.ACTION_CANCEL)
                }
            }
            instrumentation.waitForIdleSync()
            val original = if (clipFirst) "nihaonihao" else "nihao"
            check(onMain { screen.first.text.toString() == original }) { "A clipped AI answer replaced the spelling" }
            expect(screen.first, original)
        }
        ready()
        key(finishTyping)
        expect(screen.first, "nihaonihao你好")
        check(actions.get() == 0)
    }
}

internal fun ImeTestSession.repeatingAnAccessibilityClickBeforeSendPaintsOnlyFinishesTheSpelling() {
    val sent = prepareSend()
    type("hi")
    expect(screen.first, "abcdehi", 5)
    onMain {
        val finish = softButton(finishTyping)
        check(finish.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, null))
        // The accessibility node can be reused before its next draw.
        finish.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, null)
    }
    expect(screen.first, "abcdehi")
    instrumentation.waitForIdleSync()
    check(sent.get() == 0) { "A repeated accessibility action submitted the field" }
    key("Send")
    await("one fresh accessibility action after repaint") { sent.get() == 1 }
}

internal fun ImeTestSession.aSecondTapBeforeTheCheckMarkHasRepaintedCannotSend() {
    val sent = java.util.concurrent.atomic.AtomicInteger()
    onMain {
        screen.first.imeOptions = EditorInfo.IME_ACTION_SEND
        screen.first.setOnEditorActionListener { _, _, _ -> sent.incrementAndGet(); true }
    }
    restartFirstEditor()
    for (defer in listOf(false, true)) {
        type("hi")
        val original = if (defer) "hihi" else "hi"
        expect(screen.first, original, original.length - 2)
        onMain {
            val finish = softButton(finishTyping)
            if (defer) ownedPanel().findViewById<View>(R.id.candidateStrip).requestLayout()
            repeat(2) {
                finish.touch(MotionEvent.ACTION_DOWN)
                finish.touch(MotionEvent.ACTION_UP)
            }
        }
        expect(screen.first, original)
        instrumentation.waitForIdleSync()
        check(sent.get() == 0) { "Send ran before its first frame (deferred=$defer)" }
    }
    key("Send")
    await("one explicit Send after showing the action") { sent.get() == 1 }
}

private fun ImeTestSession.prepareSend(): java.util.concurrent.atomic.AtomicInteger {
    val sent = java.util.concurrent.atomic.AtomicInteger()
    onMain {
        screen.first.setText("abcde")
        screen.first.setSelection(5)
        screen.first.imeOptions = EditorInfo.IME_ACTION_SEND
        screen.first.setOnEditorActionListener { _, action, _ ->
            check(action == EditorInfo.IME_ACTION_SEND)
            sent.incrementAndGet()
            true
        }
    }
    restartFirstEditor()
    expect(screen.first, "abcde")
    await("a visible Send key before either thumb lands") {
        onMain {
            val button = softButtonOrNull("Send") as? TextView
            button != null && unclipped(button) && button.isShown
        }
    }
    return sent
}

internal fun ImeTestSession.movingOnlyTheCaretDisarmsAHeldSend() {
    val sent = prepareSend()
    val old = onMain {
        softButton("Send").apply {
            touch(MotionEvent.ACTION_DOWN)
            check(isPressed)
            screen.first.setSelection(2)
        }
    }
    instrumentation.waitForIdleSync()
    onMain { old.touch(MotionEvent.ACTION_UP) }
    instrumentation.waitForIdleSync()
    check(sent.get() == 0) { "Send followed the caret to a different position" }
    check(onMain { screen.first.selectionStart == 2 })
    key("Send")
    await("a fresh Send at the new caret") { sent.get() == 1 }
}

internal fun ImeTestSession.anImmediateEditByTheOtherThumbCannotSubmitAChangedField() {
    val sent = prepareSend()
    fun editBeforeRelease(label: String, expected: String) {
        onMain {
            val submit = softButton("Send")
            submit.touch(MotionEvent.ACTION_DOWN)
            check(submit.isPressed)
            val edit = softButton(label)
            edit.touch(MotionEvent.ACTION_DOWN)
            edit.touch(MotionEvent.ACTION_UP)
            // Both thumbs have lifted before the editor can report its new caret.
            submit.touch(MotionEvent.ACTION_UP)
        }
        expect(screen.first, expected)
        instrumentation.waitForIdleSync()
        check(sent.get() == 0) { "Send survived the other thumb's $label edit" }
    }
    editBeforeRelease("Space", "abcde ")
    editBeforeRelease("Backspace", "abcde")
    key("Send")
    await("a fresh Send after changing the field") { sent.get() == 1 }
}

internal fun ImeTestSession.aPlainLineBreakAfterTheOtherThumbsSpaceStillFollowsReleaseOrder() {
    val count = InstrumentationRegistry.getArguments().getString("lineBreakTrials")?.toInt() ?: 1
    check(count in 1..60)
    repeat(count) { index ->
        onMain {
            screen.first.inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE
            screen.first.imeOptions = EditorInfo.IME_ACTION_NONE
        }
        restartFirstEditor()
        onMain {
            val newline = softButton("Enter")
            newline.touch(MotionEvent.ACTION_DOWN)
            check(newline.isPressed)
            val space = softButton("Space")
            space.touch(MotionEvent.ACTION_DOWN)
            space.touch(MotionEvent.ACTION_UP)
            newline.touch(MotionEvent.ACTION_UP)
        }
        expect(screen.first, " \n".repeat(index + 1))
    }
}
