package dev.suzaku.android.ime

import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit

// Run this method alone in a fresh instrumentation process for first-use timings.
// Wall time on a software emulator is diagnostic only, never a pass criterion.
internal fun ImeTestSession.keyboardStartupAndBurst() {
    fun viewCount(v: View): Int = 1 + if (v is ViewGroup) {
        (0 until v.childCount).sumOf { viewCount(v.getChildAt(it)) }
    } else 0
    val count = onMain { viewCount(ownedPanel()) }
    fun measure(keys: List<String>, expected: String): String = onMain {
        val buttons = keys.map(::softButton)
        val preview = ownedPanel().findViewById<TextView>(R.id.composePreview)
        val start = SystemClock.uptimeMillis()
        val cpu = SystemClock.currentThreadTimeMillis()
        for (button in buttons) check(button.performClick())
        val result = FutureTask {
            check(preview.text.toString() == expected)
            "${SystemClock.uptimeMillis() - start}/${SystemClock.currentThreadTimeMillis() - cpu}"
        }
        if (keys.size == 1) {
            result.run()
        } else {
            // No frame could have drawn the intermediate labels in this batch.
            // Include the final queued binding in the timing and verify it ran.
            check(preview.text.toString() in listOf("h", "he"))
            check(preview.post(result))
        }
        result
    }.get(15, TimeUnit.SECONDS)
    val first = measure(listOf("h"), "h")
    expect(screen.first, "h", 0)
    val burst = measure(
        listOf("e", "l", "l", "o", "Space", "w", "o", "r", "Backspace", "Backspace"),
        "hello w",
    )
    expect(screen.first, "hello w", 0)
    instrumentation.sendStatus(0, android.os.Bundle().apply {
        putString("stream", "editorReadyMs=$editorReadyMs views=$count wall/cpuMs first=$first burst=$burst\n")
    })
}

internal fun ImeTestSession.aDetachedAssistantBackspaceCannotDisarmTheEditorsPress() {
    type("hi")
    expect(screen.first, "hi", 0)
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    val stale = onMain { softButton("Backspace") }
    click("toolAssistant")
    await("assistant closed") { imeView("assistantPanel") == null }
    onMain {
        val current = softButton("Backspace")
        check(current !== stale && !stale.isAttachedToWindow)
        current.touch(MotionEvent.ACTION_DOWN)
        try {
            // Replay a queued event from the previous view, then release
            // the real key in the same turn, before auto-repeat can run.
            stale.touch(MotionEvent.ACTION_DOWN)
            stale.touch(MotionEvent.ACTION_CANCEL)
            check(current.isPressed && !stale.isPressed) {
                "Detached Backspace interrupted the active key"
            }
            current.touch(MotionEvent.ACTION_UP)
        } finally {
            current.touch(MotionEvent.ACTION_CANCEL)
        }
    }
    expect(screen.first, "h", 0)
    expect(screen.second, "")
}

internal fun ImeTestSession.sentenceCapsUsesTheEditorsInitialModeAndKeepsTheFirstTwoLetters() {
    val requests = java.util.concurrent.atomic.AtomicInteger()
    val editing = java.util.concurrent.atomic.AtomicBoolean()
    val polledDuringClick = java.util.concurrent.atomic.AtomicBoolean()
    val sentences = android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
    val field = onMain {
        screen.wrappedField { base ->
            object : android.view.inputmethod.InputConnectionWrapper(base, false) {
                override fun getCursorCapsMode(reqModes: Int): Int {
                    if (editing.get()) polledDuringClick.set(true)
                    requests.incrementAndGet()
                    return super.getCursorCapsMode(reqModes)
                }
            }
        }.apply { inputType = android.text.InputType.TYPE_CLASS_TEXT or sentences }
    }
    val started = SystemClock.uptimeMillis()
    focus(field, R.string.candidate_empty)
    val ready = SystemClock.uptimeMillis() - started
    val initialMode = onMain { checkNotNull(inputService().currentInputEditorInfo).initialCapsMode }
    val upper = onMain { softButtonOrNull("H") != null }
    val before = requests.get()
    val duration = onMain {
        val start = SystemClock.uptimeMillis()
        editing.set(true)
        try {
            check(softButton(if (upper) "H" else "h").performClick())
            check(softButton("i").performClick())
        } finally {
            editing.set(false)
        }
        SystemClock.uptimeMillis() - start
    }
    instrumentation.sendStatus(0, android.os.Bundle().apply {
        putString("stream", "sentenceCaps initial=$initialMode upper=$upper pollsAtStart=$before readyMs=$ready pairMs=$duration\n")
    })
    val expected = android.text.TextUtils.getCapsMode("", 0, sentences)
    check(expected != 0 && initialMode == expected)
    check(upper) { "The editor requested an initial capital" }
    expect(field, "Hi", 0)
    check(!polledDuringClick.get()) { "A key waited for a synchronous capitalization query" }
    await("a mode request after the edit") { requests.get() > before }
    expect(screen.first, "")
    // Optional paired diagnostics on the same guest. Each pair starts
    // in an empty editor after a real field change. Time key handling,
    // not focus transfer, view lookup, frame rendering or host delivery.
    val trials = InstrumentationRegistry.getArguments().getString("capsTrials")
        ?.toIntOrNull()?.coerceIn(0, 24) ?: 0
    repeat(trials) { index ->
        for (target in listOf(screen.first, field)) {
            val sentence = target === field
            val first = if (sentence) "H" else "h"
            onMain {
                check(!target.hasFocus())
                target.setText("")
            }
            focus(target, R.string.candidate_empty)
            val timing = onMain {
                val h = softButton(first)
                val i = softButton(if (sentence) "I" else "i")
                val start = SystemClock.elapsedRealtimeNanos()
                val cpu = android.os.Debug.threadCpuTimeNanos()
                check(h.performClick() && i.performClick())
                val used = android.os.Debug.threadCpuTimeNanos() - cpu
                val elapsed = SystemClock.elapsedRealtimeNanos() - start
                "${elapsed / 1000}/${used / 1000}"
            }
            expect(target, first + "i", 0)
            instrumentation.sendStatus(0, android.os.Bundle().apply {
                putString("stream", "keyPair index=$index sentence=$sentence wall/cpuUs=$timing\n")
            })
        }
    }
}

internal fun ImeTestSession.oneTapCanLowercaseTheStartOfASentenceWithoutLockingCaps() {
    onMain {
        screen.first.inputType = android.text.InputType.TYPE_CLASS_TEXT or
            android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
    }
    val service = restartFirstEditor()
    onMain {
        softButton("H")
        check(softButton("Shift once").performClick())
        check(softButtonOrNull("h") != null) { "Tapping automatic Shift should select lowercase" }
        // A second acknowledgment of the same empty editor is not another sentence.
        service.onUpdateSelection(0, 0, 0, 0, -1, -1)
        softButton("h")
    }
    key("h")
    expect(screen.first, "h", 0)
    key(finishTyping)
    key(".")
    key("Space")
    expect(screen.first, "h. ")
    await("automatic Shift at the next sentence") { onMain { softButtonOrNull("H") != null } }
    key("H")
    expect(screen.first, "h. H", 3)
    onMain { softButton("i") }
    expect(screen.second, "")
}

internal fun ImeTestSession.aLateCaretEchoCannotSwallowTheOtherThumbsManualShift() {
    onMain {
        val service = inputService()
        softButton("Shift").performClick()
        softButton("K")
        service.onUpdateSelection(0, 0, 0, 0, -1, -1)
        check(softButtonOrNull("K") != null) { "An unchanged caret reset a manual Shift" }
        val k = softButton("K")
        val i = softButton("I")
        k.touch(MotionEvent.ACTION_DOWN)
        i.touch(MotionEvent.ACTION_DOWN)
        k.touch(MotionEvent.ACTION_UP)
        i.touch(MotionEvent.ACTION_UP)
    }
    expect(screen.first, "Ki", 0)
    key("Shift")
    key("Shift once")
    key("M")
    key("A")
    expect(screen.first, "KiMA", 0)
    key("Caps lock")
    key("p")
    expect(screen.first, "KiMAp", 0)
}

internal fun ImeTestSession.shiftFirstKeepsTheCapitalOnTheIntendedLetterInEitherReleaseOrder() {
    for (liftShiftFirst in listOf(true, false)) {
        onMain {
            val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
            val shift = softButton("Shift")
            val h = softButton("h")
            if (liftShiftFirst) stroke.type(shift, h, false, .1f)
            else stroke.type(h, shift, true, .1f)
            val i = softButtonOrNull("i") ?: softButton("I")
            i.touch(MotionEvent.ACTION_DOWN)
            i.touch(MotionEvent.ACTION_UP)
        }
        val expected = if (liftShiftFirst) "Hi" else "HiHi"
        await("the two typed letters") { onMain { screen.first.length() == expected.length } }
        check(onMain { screen.first.text.toString() == expected }) {
            val capitals = onMain { screen.first.text.map { it.isUpperCase() } }
            "Shift first, liftShiftFirst=$liftShiftFirst, capitals=$capitals"
        }
        expect(screen.first, expected, 0)
        onMain { softButton("Shift") }
    }
    expect(screen.second, "")
}

internal fun ImeTestSession.holdingShiftWithTheOtherThumbDoesNotLatchOrUnlockCaps() {
    onMain {
        val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
        val shift = softButton("Shift")
        val a = softButton("a")
        val b = softButton("b")
        stroke.send(MotionEvent.ACTION_DOWN, shift)
        stroke.send(MotionEvent.ACTION_POINTER_DOWN, shift, a)
        stroke.send(MotionEvent.ACTION_POINTER_UP, shift, a)
        stroke.send(MotionEvent.ACTION_POINTER_DOWN, shift, b)
        stroke.send(MotionEvent.ACTION_POINTER_UP, shift, b, lifted = 0)
        stroke.send(MotionEvent.ACTION_UP, b, lifted = 0)
        check(softButton("c").performClick())
    }
    expect(screen.first, "ABc", 0)
    key("Shift")
    key("Shift once")
    onMain {
        val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
        stroke.type(softButton("D"), softButton("Caps lock"), true, .1f)
        check(softButton("E").performClick())
        val lock = softButton("Caps lock")
        val f = softButton("F")
        val down = SystemClock.uptimeMillis()
        lock.touch(MotionEvent.ACTION_DOWN, pressTime = down)
        f.touch(MotionEvent.ACTION_DOWN, pressTime = down)
        lock.touch(MotionEvent.ACTION_MOVE, -lock.width.toFloat(), down)
        lock.touch(MotionEvent.ACTION_UP, pressTime = down)
        f.touch(MotionEvent.ACTION_UP, pressTime = down)
    }
    expect(screen.first, "ABcdEF", 0)
    key("Caps lock")
    key("g")
    expect(screen.first, "ABcdEFg", 0)
    expect(screen.second, "")
}

internal fun ImeTestSession.overlappingThumbsAndAnImmediateBackspaceFollowReleaseOrder() {
    onMain {
        fun tap(label: String) = softButton(label).run {
            touch(MotionEvent.ACTION_DOWN)
            touch(MotionEvent.ACTION_UP)
        }
        tap("Shift")
        val h = softButton("H")
        val e = softButton("E")
        h.touch(MotionEvent.ACTION_DOWN)
        e.touch(MotionEvent.ACTION_DOWN)
        h.touch(MotionEvent.ACTION_UP)
        check(!h.isPressed && e.isPressed && e.contentDescription == "e")
        e.touch(MotionEvent.ACTION_UP)
        tap("x")
        tap("Backspace")
        tap("l")
        val backspace = softButton("Backspace")
        backspace.touch(MotionEvent.ACTION_DOWN)
        backspace.touch(MotionEvent.ACTION_MOVE, -backspace.width.toFloat())
        check(!backspace.isPressed)
        backspace.touch(MotionEvent.ACTION_UP)
    }
    expect(screen.first, "Hel", 0)
    val oldPress = onMain { softButton("z").apply { touch(MotionEvent.ACTION_DOWN) } }
    focus(screen.second, R.string.candidate_empty)
    onMain {
        check(!oldPress.isPressed)
        oldPress.touch(MotionEvent.ACTION_UP)
    }
    key("b")
    expect(screen.second, "b", 0)
}

internal fun ImeTestSession.aSecondThumbDisarmsASwipeEvenAfterItLifts() {
    onMain {
        val gesture = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
        val q = softButton("q")
        val n = softButton("n")
        gesture.send(MotionEvent.ACTION_DOWN, q)
        gesture.send(MotionEvent.ACTION_POINTER_DOWN, q, n)
        gesture.send(MotionEvent.ACTION_POINTER_UP, q, n)
        gesture.send(MotionEvent.ACTION_MOVE, softButton("u"))
        gesture.send(MotionEvent.ACTION_UP, softButton("p"))
    }
    expect(screen.first, "n", 0)
    key("i")
    expect(screen.first, "ni", 0)
    expect(screen.second, "")
}

internal fun ImeTestSession.overlappingFingersKeepReleaseOrderAndTheOriginalPrefixInAllThreeLayouts() {
    type("ok")
    key(finishTyping)
    key("Space")
    expect(screen.first, "ok ")
    val spelling = "helpdesk"
    val initial = bounds(R.id.keyboardRows)
    for (grip in listOf(SuzakuHand.FULL, SuzakuHand.LEFT, SuzakuHand.RIGHT)) {
        if (grip != SuzakuHand.FULL) {
            showTool(R.id.toolHand)
            click("toolHand")
            await("layout $grip before the next two-thumb burst") {
                preferences.hand == grip && visibleBounds(R.id.keyboardRows) != null
            }
        }
        val start = bounds(R.id.keyboardRows)
        check(start.width() <= initial.width())
        onMain {
            val dock = ownedPanel().parent as SuzakuKeyboardDock
            // Queue all five pairs without an intervening render. Both
            // release orders reach the key row via the real view tree.
            fun pair(a: String, b: String, secondFirst: Boolean, drift: Float) {
                TwoThumbStroke(dock).type(softButton(a), softButton(b), secondFirst, drift)
            }
            pair("h", "e", false, 0f)
            pair("l", "p", true, .22f)
            pair("d", "e", false, -.29f)
            pair("s", "k", true, -.29f)
            pair("x", "Backspace", false, .19f)
        }
        expect(screen.first, "ok " + spelling, 3)
        check(bounds(R.id.keyboardRows) == start)
        check(onMain { screen.first.selectionStart == 11 && screen.first.selectionEnd == 11 })
        repeat(spelling.length) { key("Backspace") }
        expect(screen.first, "ok ")
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.riskyKeysRequireAReleaseOnTheSameKeyEvenWithBatchedMoves() {
    val actions = java.util.concurrent.atomic.AtomicInteger()
    onMain { screen.first.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true } }
    val switched = java.util.concurrent.atomic.AtomicInteger()
    onMain {
        val globe = softButton(captions.getString(R.string.globe_hint))
        globe.setOnClickListener { switched.incrementAndGet() }
        for (button in listOf(softButton("Done"), globe)) {
            button.touch(MotionEvent.ACTION_DOWN)
            button.touch(MotionEvent.ACTION_UP, -1f)
            button.touch(MotionEvent.ACTION_DOWN)
            val time = SystemClock.uptimeMillis()
            val y = button.height / 2f
            val batched = MotionEvent.obtain(time, time, MotionEvent.ACTION_MOVE, -button.width.toFloat(), y, 0)
            try {
                batched.addBatch(time + 2, button.width / 2f, y, 1f, 1f, 0)
                check(batched.historySize == 1)
                button.dispatchTouchEvent(batched)
            } finally {
                batched.recycle()
            }
            button.touch(MotionEvent.ACTION_UP)
        }
    }
    instrumentation.waitForIdleSync()
    check(actions.get() == 0 && switched.get() == 0) { "A drag-off fired a host action or a keyboard switch" }
    type("hi")
    onMain {
        val backspace = softButton("Backspace")
        backspace.touch(MotionEvent.ACTION_DOWN)
        backspace.touch(MotionEvent.ACTION_UP, backspace.width + 1f)
    }
    expect(screen.first, "hi", 0)
    onMain {
        val globe = softButton(captions.getString(R.string.globe_hint))
        globe.touch(MotionEvent.ACTION_DOWN)
        globe.touch(MotionEvent.ACTION_UP)
    }
    await("an intentional keyboard switch") { switched.get() == 1 }
    expect(screen.first, "hi", 0)
}
