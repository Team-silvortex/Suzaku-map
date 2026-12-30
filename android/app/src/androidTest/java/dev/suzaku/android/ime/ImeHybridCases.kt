package dev.suzaku.android.ime

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.Handler
import android.os.Looper
import android.view.MotionEvent
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.TextView
import org.json.JSONObject
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.CountDownLatch
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

/** A disposable grant and the actual keyboard action, never a production service. */
internal fun ImeTestSession.withHybrid(
    reply: (String, String) -> Array<String>,
    run: () -> Unit,
) {
    val previous = SmartRequests.hybridSelected(context)
    try {
        onMain { SmartRequests.selectHybrid(context, false) }
        withSmartModel(reply) {
            chooseLanguage("languageChinese")
            holdChoice("smartPause")
            expectMode(R.string.hybrid_auto)
            check(SmartRequests.hybridSelected(context))
            run()
        }
    } finally {
        onMain { SmartRequests.selectHybrid(context, previous) }
    }
}

/** GTK and Android share the response order and intended edit. Each
 * host must still find the choice on its own, including local words. */
private fun ImeTestSession.replayChoices(
    language: String,
    expected: Map<String, String>,
    exercise: (Map<String, List<String>>) -> Unit,
) {
    val cases = instrumentation.context.assets.open("hybrid.json").bufferedReader().use {
        JSONObject(it.readText()).getJSONObject(language)
    }
    val replies = expected.mapValues { (input, target) ->
        val sample = cases.getJSONObject(input)
        check(sample.getString("adopt") == target) { "Unexpected replay target for $input" }
        val words = sample.getJSONArray("replies")
        List(words.length()) { words.getString(it) }
    }
    val calls = ConcurrentLinkedQueue<String>()
    withHybrid({ code, input ->
        calls.add("$code/$input")
        arrayOf("ok", *replies.getValue(input).toTypedArray())
    }) {
        exercise(replies)
        val code = language.substringBefore('-')
        check(calls.toList() == expected.keys.map { "$code/$it" }) { "Unexpected calls: $calls" }
    }
}

// Inspect only the keyboard's synthetic strip. When drawing the child
// directly we have to apply the parent's translation into the viewport.
private fun SuzakuCandidateScrollView.inkRows(from: Int): Int {
    check(from in 0 until width)
    val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
    try {
        draw(Canvas(bitmap).apply { translate(-scrollX.toFloat(), 0f) })
        return (0 until height).count { y ->
            (from until width).any { x -> bitmap.getPixel(x, y) ushr 24 > 24 }
        }
    } finally {
        bitmap.recycle()
    }
}

// A clipped alternative can spell a complete, earlier choice.
private fun ImeTestSession.checkShortEdge(): TextView? = onMain {
    val strip = checkNotNull(activeView(R.id.candidateStrip)) as ViewGroup
    val port = strip.parent as SuzakuCandidateScrollView
    val edge = port.scrollX + port.width - strip.left
    val tail = neighbours().firstOrNull { it.left < edge && it.right > edge } ?: return@onMain null
    val room = edge - tail.left
    if (tail.left == 0 || room >= port.height || tail.showsWholeLine()) return@onMain null
    val density = port.resources.displayMetrics.density
    val ink = port.inkRows(port.width - room)
    check(ink <= 6 * density && (room < 18 * density || ink > 0)) {
        "Truncated neighbour at offset "+port.scrollX+" uses $room/"+tail.width+" px, ink rows=$ink"
    }
    // A third, scrollable word after the two Pinyin steps can be reviewed
    // by tapping its indicator if there is enough room for that gesture.
    tail.takeIf { room >= 18 * density && it === neighbours().getOrNull(2) && it.layout.getEllipsisCount(0) == 0 }
}

// The wait/retry label and the first local word can otherwise read as
// one sentence. Measure the last drawn line edge, including wrapped text.
private fun ImeTestSession.checkHybridStatusSpacing() = onMain {
    val status = activeView(R.id.smartText) as TextView
    val word = neighbours().first()
    check(unclipped(status) && word.showsWholeLine())
    checkCandidateTarget(checkNotNull(activeView(R.id.smartAction)))
    checkCandidateTarget(word)
    val layout = checkNotNull(status.layout)
    val xy = IntArray(2)
    status.getLocationInWindow(xy)
    val right = xy[0] + status.compoundPaddingLeft - status.scrollX +
        (0 until layout.lineCount).maxOf { layout.getLineRight(it) }
    word.getLocationInWindow(xy)
    val gap = (xy[0] - right) / status.resources.displayMetrics.density
    check(gap >= 6f) { "Hybrid status ends only $gap dp before the first local target" }
}

internal fun ImeTestSession.hybridShowsLocalWordsWhileWaitingAndEnterKeepsItsOriginalChoice() {
    val release = CountDownLatch(1)
    val started = CountDownLatch(1)
    val calls = AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        started.countDown()
        release.await(10, TimeUnit.SECONDS)
        arrayOf("ok", "拟好", "你好")
    }) {
        try {
            type("nihao")
            check(started.await(3, TimeUnit.SECONDS))
            waitForHybrid(captions.getString(R.string.hybrid_wait), "你好")
            captureKeyboard("hybrid-pending")
            val (stroke, key) = onMain {
                val key = softButton(finishTyping)
                val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
                stroke.send(MotionEvent.ACTION_DOWN, key)
                stroke to key
            }
            drainTyping(release)
            check(onMain { leadText() == captions.getString(R.string.hybrid_wait) })
            onMain { stroke.send(MotionEvent.ACTION_UP, key) }
            expect(screen.first, "你好")
            expect(screen.second, "")
            check(calls.get() == 1)
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.hybridPrefersOneModelLeadAndPreservesLocalStepsAndUndo() {
    val spelling = "mingtianxiawuqu"
    replayChoices("zh-Hans", mapOf(spelling to "明天下午取")) {
        val assistant = bounds(R.id.toolAssistant)
        type(spelling)
        waitForHybrid("明天下午去", "明天")
        check(onMain { neighbours().none { it.text.toString() == "明天下午去" } })
        check(onMain { neighbours()[1].text.toString() == "明天下午" && neighbours()[1].showsWholeLine() })
        onMain { neighbours().take(2).forEach(::checkCandidateTarget) }
        val height = bounds(R.id.imePanel)
        check(bounds(R.id.toolAssistant) == assistant)
        val density = context.resources.displayMetrics.density
        if (height.width() >= 400 * density && onMain { (ownedPanel().parent as SuzakuKeyboardDock).geometry.foldTools }) {
            onMain {
                val expand = checkNotNull(activeView(R.id.candidateExpand)) {
                    "Expansion hidden in More on a ${height.width()}px panel with a ${assistant.width()}px assistant"
                }
                checkCandidateTarget(expand)
            }
            expectUnclipped(R.id.toolAssistant, R.id.composePreview)
            check(bounds(R.id.composePreview).width() >= (48 * density).toInt())
        }
        val tail = checkShortEdge()
        captureKeyboard("hybrid-pinyin")
        if (tail != null) {
            val scroll = onMain { (tail.parent as ViewGroup).parent as SuzakuCandidateScrollView }
            // Pause with both shorter choices still readable. A clipped word
            // remains a preview, without moving the scroll to a page boundary.
            val offset = onMain {
                val dx = minOf(density.toInt().coerceAtLeast(1), scroll.height - (scroll.width - tail.left) - 1)
                if (dx > 0) {
                    // Move the viewport under a held finger. This tests an
                    // exact sub-touch-slop offset, not a physical fling.
                    scroll.touch(MotionEvent.ACTION_DOWN)
                    try {
                        scroll.scrollTo(dx, 0)
                        val from = tail.left - scroll.scrollX
                        if (scroll.width - from >= tail.compoundPaddingLeft + tail.paint.measureText("明")) {
                            repeat(2) { check(scroll.inkRows(from) > 6 * density) }
                        }
                    } finally {
                        scroll.touch(MotionEvent.ACTION_CANCEL)
                    }
                    check(scroll.scrollX == dx)
                }
                scroll.scrollX
            }
            if (offset > 0) {
                instrumentation.waitForIdleSync()
                captureKeyboard("hybrid-pause")
                onMain {
                    check(scroll.scrollX == offset && !tail.showsWholeLine())
                    check(neighbours().take(2).all { it.showsWholeLine() })
                }
                check(checkShortEdge() === tail)
                onMain {
                    // Cropping a single pixel of padding must reveal the word.
                    scroll.scrollTo(tail.right - scroll.width - 1, 0)
                    check(tail.showsWholeLine())
                    check(scroll.inkRows(tail.left - scroll.scrollX) > 6 * density)
                    scroll.scrollTo(0, 0)
                }
            }
            val keys = bounds(R.id.keyboardRows)
            val full = onMain {
                val x = (tail.left + scroll.width) / 2f
                scroll.touch(MotionEvent.ACTION_DOWN, x)
                scroll.touch(MotionEvent.ACTION_UP, x)
                tail.text.toString()
            }
            await("the cut word opens its full preview") { imeView("fanPreview")?.text?.toString() == full }
            expect(screen.first, spelling, 0)
            checkShortReview(keys)
            captureKeyboard("hybrid-edge-review")
            click("fanCancel")
            waitForHybrid("明天下午去", "明天")
            onMain {
                val same = neighbours().first { it.text.toString() == full }
                val scroll = (same.parent as ViewGroup).parent as SuzakuCandidateScrollView
                scroll.scrollTo(same.left, 0)
                check(same.showsWholeLine())
                scroll.scrollTo(0, 0)
            }
        }
        click("candidateStrip", "明天")
        expect(screen.first, "明天xiawuqu", 0)
        waitForHybrid("下午去", "下午")
        key("Backspace")
        expect(screen.first, spelling, 0)
        waitForHybrid("明天下午去", "明天")
        expandCandidates(pull = false)
        check(bounds(R.id.toolAssistant) == assistant)
        click("candidateReturn")
        waitForHybrid("明天下午去", "明天")
        check(bounds(R.id.toolAssistant) == assistant && bounds(R.id.imePanel) == height)
        expandCandidates()
        val words = onMain { gridWords().map { it.text.toString() } }
        check(words.take(4) == listOf("明天下午去", "明天", "明天下午", "明天下午取"))
        check(onMain { gridWords().first().showsWholeLine() }) { "First model answer was clipped in the grid" }
        check(words.count { it == "明天" } == 1 && words.count { it == "明天下午去" } == 1)
        captureKeyboard("hybrid-grid")
        chooseGridWord("明天下午取")
        expect(screen.first, "明天下午取")
        check(bounds(R.id.imePanel) == height)
    }
}

internal fun ImeTestSession.hybridPinyinHandoffRestoresTheGridWithoutReplayingTheRequest() {
    replayChoices("zh-Hans", mapOf("mingtianxiawuqu" to "明天下午取")) {
        type("mingtianxiawuqu")
        waitForHybrid("明天下午去", "明天")
        click("candidateStrip", "明天")
        waitForHybrid("下午去", "下午")
        fun grid() = onMain { gridWords().map { it.text.toString() to it.contentDescription?.toString() } }
        expandCandidates()
        val before = grid()
        // As in the folded strip, the AI lead leaves room for two local neighbours.
        check(before.take(4).map { it.first } == listOf("下午去", "下午", "下午确实", "下午取"))
        check(before[3].second == captions.getString(R.string.hybrid_item, "下午取"))
        click("candidateReturn")
        hideAndTapEditor { click("toolCollapse") }
        expect(screen.first, "明天xiawuqu", 0)
        waitForHybrid("下午去", "下午")
        expandCandidates()
        check(grid() == before) { "Restoring the spelling changed a choice, rank or source" }
        chooseGridWord("下午取")
        expect(screen.first, "明天下午取")
    }
}

internal fun ImeTestSession.hybridPinyinHandoffAfterRotationSendsOnlyAnExplicitlyEditedTail() {
    val sent = ConcurrentLinkedQueue<String>()
    withHybrid({ _, input ->
        sent.add(input)
        if (sent.size == 1) arrayOf("ok", "明天下午去") else arrayOf("ok", "下午去哪")
    }) {
        type("mingtianxiawuqu")
        waitForHybrid("明天下午去", "明天")
        click("candidateStrip", "明天")
        waitForHybrid("下午去", "下午")
        turnWithDraft("明天xiawuqu", finishTyping)
        expectMode(R.string.hybrid_tap)
        type("na")
        expect(screen.first, "明天xiawuquna", 0)
        waitForHybrid(captions.getString(R.string.hybrid_ask))
        check(sent.size == 1)
        click("smartAction")
        await("one explicit request for the rest of the spelling") { sent.size >= 2 }
        check(sent.toList() == listOf("mingtianxiawuqu", "xiawuquna")) { "Unexpected readings: $sent" }
        waitForHybrid("下午去哪")
        key(finishTyping)
        expect(screen.first, "明天下午去哪")
    }
}

internal fun ImeTestSession.hybridPinyinHandoffRejectsTheOldModelWhenTheSourceChangedWhileHidden() {
    val calls = AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "明天下午去", "明天下午取")
    }) {
        type("mingtianxiawuqu")
        waitForHybrid("明天下午去", "明天")
        click("candidateStrip", "明天")
        waitForHybrid("下午去", "下午")
        hideAndTapEditor(whileHidden = {
            onMain {
                SmartRequests.selectHybrid(context, false)
                SmartRequests.selectHybrid(context, true)
            }
        }) { click("toolCollapse") }
        expect(screen.first, "明天xiawuqu", 0)
        waitForHybrid(captions.getString(R.string.hybrid_ask), "下午去")
        key("Backspace")
        expect(screen.first, "明天xiawuq", 0)
        expectMode(R.string.hybrid_tap)
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.hybridLanguageRoundTripKeepsTheAcceptedWordsOffTheWire() {
    val sent = ConcurrentLinkedQueue<String>()
    withHybrid({ language, input ->
        sent.add("$language/$input")
        if (sent.size == 1) arrayOf("ok", "明天下午去") else arrayOf("ok", "去哪")
    }) {
        type("mingtianxiawuqu")
        waitForHybrid("明天下午去", "明天")
        click("candidateStrip", "明天下午")
        waitForHybrid("去")
        chooseLanguage("languageJapanese")
        click("inputLanguage")
        expectLanguage("中")
        expect(screen.first, "明天下午qu", 0)
        type("na")
        await("request after a language round trip") { sent.size >= 2 }
        check(sent.toList() == listOf("zh/mingtianxiawuqu", "zh/quna")) { "Unexpected readings: $sent" }
        waitForHybrid("去哪")
        key(finishTyping)
        expect(screen.first, "明天下午去哪")
    }
}

internal fun ImeTestSession.hybridLanguageSwitchRejoinsAnEnglishEndingOnlyInTheKeyboard() {
    val sent = ConcurrentLinkedQueue<String>()
    withHybrid({ language, input ->
        sent.add("$language/$input")
        if (language == "zh") arrayOf("ok", "明天下午去") else arrayOf("ok", "quick call")
    }) {
        type("mingtianxiawuqu")
        waitForHybrid("明天下午去", "明天")
        click("candidateStrip", "明天下午")
        waitForHybrid("去")
        chooseLanguage("languageEnglish")
        expect(screen.first, "明天下午qu", 0)
        check(sent.size == 1)
        click("smartAction")
        await("explicit English request for the tail") { sent.size >= 2 }
        check(sent.toList() == listOf("zh/mingtianxiawuqu", "en/qu")) { "Unexpected readings: $sent" }
        val whole = "明天下午quick call"
        waitForHybrid("quick call")
        expandCandidates()
        chooseGridWord(whole)
        await("the English ending with the accepted Chinese prefix") {
            imeView("fanPreview")?.text?.toString() == whole
        }
        expect(screen.first, "明天下午qu", 0)
        click("fanApply")
        expect(screen.first, whole)
        check(sent.size == 2)
    }
}

private enum class StopRelease { TAP, CANCEL, SLIDE_OFF }

private fun ImeTestSession.stopOnArrival(
    release: StopRelease = StopRelease.TAP, hybrid: Boolean = true, timeout: Boolean = false,
) {
    val calls = AtomicInteger()
    val start = CountDownLatch(1)
    val reply = CountDownLatch(1)
    val answer: (String, String) -> Array<String> = { _, _ ->
        if (calls.incrementAndGet() == 1) {
            start.countDown()
            check(reply.await(10, TimeUnit.SECONDS))
            if (timeout) arrayOf("timeout") else arrayOf("ok", "拟好")
        } else arrayOf("ok", "你号")
    }
    val waiting = captions.getString(if (hybrid) R.string.hybrid_wait else R.string.smart_wait)
    fun checkLead(text: String) {
        if (hybrid) waitForHybrid(text, "你好") else {
            await("AI status or choice", {
                onMain { "expected=$text, lead=${leadText()}, provider calls=${calls.get()}" }
            }) { onMain { leadText() == text } }
            instrumentation.waitForIdleSync()
            check(imeView("candidateStrip") == null)
        }
    }
    val exercise = {
        try {
            type("nihao")
            check(start.await(3, TimeUnit.SECONDS))
            checkLead(waiting)
            val (stroke, stop) = onMain {
                val button = checkNotNull(activeView(R.id.smartAction))
                val touch = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
                touch.send(MotionEvent.ACTION_DOWN, button)
                check(button.isPressed)
                touch to button
            }
            drainTyping(reply)
            onMain {
                if (!timeout) check(leadText() == waiting) { "Answer replaced Stop during a press" }
                when (release) {
                    StopRelease.TAP -> stroke.send(MotionEvent.ACTION_UP, stop)
                    StopRelease.CANCEL -> stroke.send(MotionEvent.ACTION_CANCEL, stop)
                    StopRelease.SLIDE_OFF -> stroke.send(MotionEvent.ACTION_UP, stop, drift = 0.8f)
                }
            }
            instrumentation.waitForIdleSync()
            expect(screen.first, "nihao", 0)
            check(calls.get() == 1)
            if (release != StopRelease.TAP) {
                checkLead("拟好")
                key(finishTyping)
                expect(screen.first, "拟好")
            } else {
                checkLead(captions.getString(when {
                    timeout -> R.string.hybrid_retry
                    hybrid -> R.string.hybrid_ask
                    else -> R.string.smart_now
                }))
                click("smartAction")
                checkLead("你号")
                key(finishTyping)
                expect(screen.first, "你号")
                check(calls.get() == 2)
            }
        } finally {
            reply.countDown()
        }
    }
    if (hybrid) withHybrid(answer, exercise) else withSmartModel(answer) {
        chooseLanguage("languageChinese")
        exercise()
    }
}

internal fun ImeTestSession.hybridStopWinsWhenAnAnswerArrivesUnderThePress() {
    stopOnArrival()
}

internal fun ImeTestSession.aCancelledHybridStopLeavesTheAnswerAvailable() {
    stopOnArrival(StopRelease.CANCEL)
}

internal fun ImeTestSession.aiStopWinsWhenAnAnswerArrivesUnderThePress() {
    stopOnArrival(hybrid = false)
}

internal fun ImeTestSession.slidingOffAiStopKeepsTheOriginalAnswer() {
    stopOnArrival(StopRelease.SLIDE_OFF, hybrid = false)
}

internal fun ImeTestSession.hybridStopDoesNotBecomeRetryOnTimeout() {
    stopOnArrival(timeout = true)
}

// Binding Retry or an answer and painting it are different events. A
// click delivered between them still belongs to the Stop the user saw.
private fun ImeTestSession.stopBeforeNextFrame(accessibility: Boolean, timeout: Boolean = true) {
    val calls = AtomicInteger()
    val release = CountDownLatch(1)
    withHybrid({ _, _ ->
        if (calls.incrementAndGet() == 1) {
            check(release.await(10, TimeUnit.SECONDS))
            if (timeout) arrayOf("timeout") else arrayOf("ok", "拟好")
        } else arrayOf("ok", "拟好")
    }) {
        val previous = onMain { checkNotNull(SmartRequests.onWorkerReturned) }
        try {
            type("nihao")
            waitForHybrid(captions.getString(R.string.hybrid_wait), "你好")
            val retry = captions.getString(R.string.hybrid_retry)
            val stop = onMain { checkNotNull(activeView(R.id.smartAction)) }
            val beforeDraw = FutureTask<TwoThumbStroke?> {
                check(leadText() == (if (timeout) retry else "拟好") && activeView(R.id.smartAction) === stop)
                if (accessibility) {
                    check(!stop.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, null)) {
                        "Accessibility acknowledged a tap before the replacement action was visible"
                    }
                    null
                } else {
                    TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock).apply {
                        send(MotionEvent.ACTION_DOWN, stop)
                    }
                }
            }
            onMain {
                SmartRequests.onWorkerReturned = {
                    SmartRequests.onWorkerReturned = previous
                    previous()
                    Handler(Looper.getMainLooper()).postAtFrontOfQueue(beforeDraw)
                }
            }
            release.countDown()
            val held = beforeDraw.get(3, TimeUnit.SECONDS)
            await("replacement painted before release") {
                onMain { stop.isClickable && (timeout || (stop.parent as? SmartCandidateRail)?.drawn != null) }
            }
            instrumentation.waitForIdleSync()
            if (held != null) onMain { held.send(MotionEvent.ACTION_UP, stop) }
            instrumentation.waitForIdleSync()
            if (!timeout) {
                expect(screen.first, "nihao", 0)
                waitForHybrid("拟好", "你好")
                click("smartAction")
                expect(screen.first, "拟好")
                check(calls.get() == 1)
                return@withHybrid
            }
            // A worker may not yet have reached the provider when we see
            // the unexpected loading label. Count actual fixture calls.
            if (onMain { leadText() != retry }) waitForHybrid("拟好", "你好")
            check(calls.get() == 1 && onMain { leadText() == retry }) {
                "Unexpected action before Retry was painted. Calls=${calls.get()}, lead=${onMain { leadText() }}"
            }
            expect(screen.first, "nihao", 0)
            click("smartAction")
            waitForHybrid("拟好", "你好")
            check(calls.get() == 2)
        } finally {
            release.countDown()
            onMain { SmartRequests.onWorkerReturned = previous }
        }
    }
}

internal fun ImeTestSession.aHybridStopClickBeforeRetryDrawCannotStartAnotherRequest() {
    stopBeforeNextFrame(accessibility = true)
}

internal fun ImeTestSession.aHybridStopPressSpanningTheRetryDrawCannotStartAnotherRequest() {
    stopBeforeNextFrame(accessibility = false)
}

internal fun ImeTestSession.aHybridStopPressBeforeTheAnswerIsPaintedCannotChooseIt() {
    stopBeforeNextFrame(accessibility = false, timeout = false)
}

private fun ImeTestSession.takeLocalStepDuringReply(choose: (CountDownLatch) -> Unit) {
    val pending = CountDownLatch(1)
    val release = CountDownLatch(1)
    val calls = ConcurrentLinkedQueue<String>()
    withHybrid({ _, input ->
        calls.add(input)
        pending.countDown()
        check(release.await(10, TimeUnit.SECONDS))
        arrayOf("ok", "明天下午取")
    }) {
        try {
            val spelling = "mingtianxiawuqu"
            type(spelling)
            check(pending.await(3, TimeUnit.SECONDS))
            val wait = captions.getString(R.string.hybrid_wait)
            waitForHybrid(wait, "明天下午去")
            choose(release)
            expect(screen.first, "明天xiawuqu", 0)
            val ask = captions.getString(R.string.hybrid_ask)
            waitForHybrid(ask, "下午去")
            key("Backspace")
            expect(screen.first, spelling, 0)
            waitForHybrid(ask, "明天下午去")
            key(finishTyping)
            expect(screen.first, "明天下午去")
            check(calls.toList() == listOf(spelling))
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.hybridPinyinStepCannotTakeAnUndisplayedAnswerIntoUndo() {
    takeLocalStepDuringReply { release ->
        checkHybridStatusSpacing()
        captureKeyboard("hybrid-first-word-waiting")
        val (stroke, word) = onMain {
            val step = neighbours().first { it.text.toString() == "明天" }
            check(step.showsWholeLine()) {
                val row = step.parent as ViewGroup
                val viewport = row.parent as ViewGroup
                "Pending step clipped: right=${step.right}, viewport=${viewport.width}, scroll=${viewport.scrollX}"
            }
            checkCandidateTarget(step)
            val touch = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
            touch.send(MotionEvent.ACTION_DOWN, step)
            check(step.isPressed) { "The visible step did not take the press" }
            touch to step
        }
        drainTyping(release)
        onMain {
            check(leadText() == captions.getString(R.string.hybrid_wait) && word.isPressed)
            stroke.send(MotionEvent.ACTION_UP, word)
        }
    }
}

internal fun ImeTestSession.hybridPinyinStepCanHideImmediatelyAndUndoAfterALateReply() {
    takeLocalStepDuringReply { release ->
        hideAndTapEditor {
            hideInSameEdit {
                val first = neighbours().first { it.text.toString() == "明天" }
                check(first.showsWholeLine() && first.performClick())
                check(SuzakuNativeBridge.nativeDisplayText() == "明天xiawuqu")
            }
        }
        expect(screen.first, "明天xiawuqu", 0)
        waitForHybrid(captions.getString(R.string.hybrid_ask), "下午去")
        hideAndTapEditor { click("toolCollapse") }
        expect(screen.first, "明天xiawuqu", 0)
        waitForHybrid(captions.getString(R.string.hybrid_ask), "下午去")
        // An answer for the whole reading cannot replace the prefix, even
        // when the user later undoes that choice to the same spelling.
        drainTyping(release)
    }
}

internal fun ImeTestSession.hybridPinyinStepInTheGridOnlyKeepsPreviouslyOfferedChoices() {
    takeLocalStepDuringReply { release ->
        expandCandidates()
        val before = onMain { gridWords() }
        check(onMain { before.any { it.text.toString() == "明天" } })
        drainTyping(release)
        check(onMain { gridWords() == before })
        chooseGridWord("明天")
    }
}

internal fun ImeTestSession.hybridGridKeepsItsPageAndTapWhileTheModelAnswers() {
    val release = CountDownLatch(1)
    val started = CountDownLatch(1)
    withHybrid({ _, _ ->
        started.countDown()
        release.await(10, TimeUnit.SECONDS)
        arrayOf("ok", "拟", "你")
    }) {
        try {
            type("ni")
            check(started.await(3, TimeUnit.SECONDS))
            waitForHybrid(captions.getString(R.string.hybrid_wait), "你")
            val position = bounds(R.id.smartAction)
            expandCandidates()
            val before = onMain { gridWords() }
            check(before.size > 6)
            drainTyping(release)
            check(onMain { gridWords() == before })
            click("candidateReturn")
            waitForHybrid("拟", "你")
            check(bounds(R.id.smartAction) == position)
            captureKeyboard("hybrid-ready")
            expandCandidates()
            captureKeyboard("hybrid-more")
            check(onMain { gridWords().first().showsWholeLine() }) { "Even a one-letter model answer was clipped" }
            check(onMain { gridWords().count { it.text.toString() == "你" } == 1 })
            chooseGridWord("你们")
            expect(screen.first, "你们")
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.hybridRetryDoesNotHideLocalChoicesAndLongAnswersNeedReview() {
    val calls = AtomicInteger()
    val long = "你好，今天下午一起去喝杯茶吧。"
    withHybrid({ _, _ ->
        if (calls.incrementAndGet() == 1) arrayOf("timeout") else arrayOf("ok", long)
    }) {
        type("nihao")
        waitForHybrid(captions.getString(R.string.hybrid_retry), "你好")
        checkHybridStatusSpacing()
        expect(screen.first, "nihao", 0)
        captureKeyboard("hybrid-timeout")
        click("smartAction")
        waitForHybrid(long, "你好")
        click("smartAction")
        await("long lead opens review") { imeView("fanPreview")?.text?.toString() == long }
        expect(screen.first, "nihao", 0)
        instrumentation.sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
        waitForHybrid(long, "你好")
        key(finishTyping)
        expect(screen.first, "你好")
        check(calls.get() == 2)
    }
}

internal fun ImeTestSession.hybridSourceChangesRetireTouchesAndDoNotSendTheDraftAgain() {
    val calls = AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "拟好", "你好")
    }) {
        type("nihao")
        waitForHybrid("拟好", "你好")
        val held = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        check(SmartRequests.localSelected(context) && SmartRequests.hybridSelected(context))
        check(imeView("smartAction") == null)
        click("smartPause")
        expectMode(R.string.hybrid_tap)
        onMain { held.touch(MotionEvent.ACTION_UP) }
        expect(screen.first, "nihao", 0)
        waitForHybrid(captions.getString(R.string.hybrid_ask), "你好")
        check(calls.get() == 1)
        click("smartAction")
        waitForHybrid("拟好", "你好")
        holdChoice("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(imeView("candidateStrip") == null && !SmartRequests.hybridSelected(context))
        holdChoice("smartPause")
        waitForHybrid("拟好", "你好")
        key(finishTyping)
        expect(screen.first, "拟好")
        check(calls.get() == 2)
    }
}

// Synthetic inputs and the exact ranked outputs accepted by the mobile
// adapter. No provider, authentication or elapsed-time assumption in replay.
internal fun ImeTestSession.hybridKeepsBothLocalInitialReadingsWhenTheModelMisses() {
    replayChoices("zh-Hans", mapOf("wyzg" to "无欲则刚")) {
        type("wyzg")
        waitForHybrid("我有资格", "我要这个")
        val local = onMain { neighbours().map { it.text.toString() } }
        check(local.take(2) == listOf("我要这个", "无欲则刚"))
        check(onMain { neighbours()[1].showsWholeLine() }) { "Second local reading clipped" }
        onMain { neighbours().take(2).forEach(::checkCandidateTarget) }
        captureKeyboard("hybrid-initials")
        expandCandidates()
        val choices = onMain { gridWords().map { it.text.toString() } }
        check(choices.take(5) == listOf("我有资格", "我要这个", "无欲则刚", "我用这个", "我有这个"))
        captureKeyboard("hybrid-initials-grid")
        chooseGridWord("无欲则刚")
        expect(screen.first, "无欲则刚")
    }
}

internal fun ImeTestSession.hybridReplaysShortAndMisspelledReadingsWithoutExtraCalls() {
    val samples = linkedMapOf("nihao" to "你好", "yuanzeshangbuxing" to "原则上不行", "mingtianxiauw" to "明天下午")
    replayChoices("zh-Hans", samples) {
        var previous = ""
        for ((input, label) in samples) {
            type(input)
            waitForHybrid(label)
            expect(screen.first, previous + input, previous.length)
            check(onMain { neighbours().none { it.text.toString() == label } })
            if (input == "yuanzeshangbuxing") {
                onMain {
                    val raw = neighbours().single { it.text.toString() == input }
                    val scroller = (raw.parent as ViewGroup).parent as ViewGroup
                    check(raw.width <= scroller.width)
                    check(raw.showsWholeLine() || raw.layout.getEllipsisCount(0) > 0)
                }
                captureKeyboard("hybrid-policy")
            }
            click("smartAction")
            expect(screen.first, previous + label)
            check(imeView("fanPreview") == null)
            previous += label
        }
    }
}

internal fun ImeTestSession.hybridReplaysJapaneseConversionAlternativesAndReview() {
    val expected = linkedMapOf(
        "ashitaha" to "あしたは",
        "ohayou" to "おはよう",
        "arigatougozaimasu" to "ありがとうございます",
    )
    replayChoices("ja", expected) { samples ->
        chooseLanguage("languageJapanese")
        type("ashitaha")
        waitForHybrid("明日は")
        checkShortEdge()
        captureKeyboard("hybrid-japanese")
        expandCandidates()
        check(onMain { gridWords().take(2).map { it.text.toString() } } == samples.getValue("ashitaha"))
        chooseGridWord("あしたは")
        expect(screen.first, "あしたは")
        type("ohayou")
        waitForHybrid("おはよう")
        key(finishTyping)
        expect(screen.first, "あしたはおはよう")
        type("arigatougozaimasu")
        waitForHybrid("ありがとうございます")
        click("smartAction")
        await("Japanese phrase held for review") { imeView("fanPreview")?.text?.toString() == "ありがとうございます" }
        expect(screen.first, "あしたはおはようarigatougozaimasu", 8)
        click("fanApply")
        expect(screen.first, "あしたはおはようありがとうございます")
    }
}

internal fun ImeTestSession.hybridReplaysEnglishContinuationsAndWritesOnlyAfterReview() {
    val expected = linkedMapOf(
        "we can meet" to "we can meet to discuss the details.",
        "could you send" to "could you send me a copy?",
    )
    replayChoices("en", expected) { samples ->
        chooseLanguage("languageEnglish")
        var previous = ""
        for ((input, results) in samples) {
            type(input)
            val lead = results.first().removePrefix(input).trimStart()
            waitForHybrid(lead)
            check(onMain {
                val text = activeView(R.id.smartText) as TextView
                val line = text.layout
                line.getLineVisibleEnd(0) - line.getEllipsisCount(0) >= 5
            }) { "An English continuation needs at least one readable word" }
            val direct = input == "we can meet"
            val output = if (direct) results.first() else results.last()
            check(output == expected.getValue(input))
            if (direct) {
                captureKeyboard("hybrid-english")
                click("smartAction")
            } else {
                expandCandidates()
                captureKeyboard("hybrid-english-grid")
                chooseGridWord(output)
            }
            await("preview before English adoption") { imeView("fanPreview")?.text?.toString() == output }
            expect(screen.first, previous + input, previous.length)
            click("fanApply")
            previous += output
            expect(screen.first, previous)
        }
    }
}

// A reply must not retire a native choice or cause the next key to be lost.
internal fun ImeTestSession.hybridLocalTapStillWinsWhenTheSameWordArrivesUnderTheThumb() {
    val pending = CountDownLatch(1)
    val resume = CountDownLatch(1)
    val calls = AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        pending.countDown()
        resume.await(10, TimeUnit.SECONDS)
        arrayOf("ok", "你好")
    }) {
        try {
            type("nihao")
            check(pending.await(3, TimeUnit.SECONDS))
            waitForHybrid(captions.getString(R.string.hybrid_wait), "你好")
            val (gesture, word) = onMain {
                val first = neighbours().first()
                val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
                stroke.send(MotionEvent.ACTION_DOWN, first)
                check(first.isPressed)
                stroke to first
            }
            drainTyping(resume)
            onMain {
                check(word === neighbours().first() && word.text.toString() == "你好")
                check(leadText() == captions.getString(R.string.hybrid_wait))
                gesture.send(MotionEvent.ACTION_UP, word)
            }
            expect(screen.first, "你好")
            type("h")
            expect(screen.first, "你好h", 2)
            check(calls.get() == 1)
        } finally {
            resume.countDown()
        }
    }
}

internal fun ImeTestSession.hybridEnterDoesNotChooseAScrolledAwayRankOrAnEditablePrefix() {
    withHybrid({ _, _ -> arrayOf("timeout") }) {
        type("ni")
        waitForHybrid(captions.getString(R.string.hybrid_retry), "你")
        onMain {
            val strip = activeView(R.id.candidateStrip) as ViewGroup
            val viewport = strip.parent as SuzakuCandidateScrollView
            viewport.scrollTo(strip.width, 0)
            check(!neighbours().first().showsWholeLine())
        }
        key(finishTyping)
        expect(screen.first, "ni")
        type("mingtianxiawuq")
        await("only opening words, no complete conversion") {
            onMain { neighbours().firstOrNull()?.text?.toString() == "明天" }
        }
        key(finishTyping)
        expect(screen.first, "nimingtianxiawuq")
        check(imeView("fanPreview") == null)
    }
}

internal fun ImeTestSession.hybridDoesNotReuseAnAnswerOrPressAcrossEditors() {
    val count = AtomicInteger()
    val started = CountDownLatch(1)
    val finish = CountDownLatch(1)
    withHybrid({ _, _ ->
        if (count.incrementAndGet() == 1) {
            started.countDown()
            finish.await(10, TimeUnit.SECONDS)
            arrayOf("ok", "旧答复")
        } else arrayOf("ok", "你好")
    }) {
        try {
            type("nihao")
            check(started.await(3, TimeUnit.SECONDS))
            waitForHybrid(captions.getString(R.string.hybrid_wait), "你好")
            val enter = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
            focus(screen.second, R.string.smart_idle)
            drainTyping(finish)
            expect(screen.second, "")
            type("nihao")
            waitForHybrid("你好")
            onMain { enter.touch(MotionEvent.ACTION_UP) }
            expect(screen.second, "nihao", 0)
            check(onMain { screen.first.text.toString() == "nihao" })
            key(finishTyping)
            expect(screen.second, "你好")
            check(count.get() == 2)
            focus(screen.password, R.string.candidate_secure_input)
            check(imeView("smartAction") == null && imeView("smartPause") == null)
        } finally {
            finish.countDown()
        }
    }
}
