package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.os.SystemClock
import android.text.Spanned
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.widget.ScrollView
import android.widget.TextView
import org.junit.Before
import java.util.concurrent.TimeUnit

internal fun ImeTestSession.wheelContinuesTheChosenBranchAndBackRestoresSelectionWithoutWritingOrResending() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val release = java.util.concurrent.CountDownLatch(1)
    val selected = "明天下午有空吗？"
    val next = selected + "想一起去散步吗？"
    val finalText = next + "路上还能买杯热可可。"
    val late = next + "还有时间的话去书店吧。"
    withSmartModel({ language, text ->
        check(language == "zh")
        calls.add(text)
        when (text) {
            "mingtianxiawu" -> arrayOf("ok", "明天下午我想去散步。", selected, "明天下午一起吗？")
            selected -> arrayOf("ok", selected + "想去喝咖啡吗？", next, selected + "要不要一起看电影？")
            next -> arrayOf("ok", finalText, late)
            late -> {
                release.await(2, TimeUnit.SECONDS)
                arrayOf("ok", late + "这是迟到的回复。")
            }
            else -> error("unexpected continuation")
        }
    }) {
        try {
            chooseLanguage("languageChinese")
            val keys = bounds(R.id.keyboardRows)
            type("mingtianxiawu")
            await("first smart wheel") { imeView("smartAction")?.contentDescription?.contains("散步") == true }
            click("smartAction")
            scrub(0, 1, rail = true)
            await("selected first round") { imeView("fanPreview")?.text?.toString() == selected }
            val obsolete = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
            click("fanContinue")
            await("second round") { imeView("fanPrevious") != null &&
                imeView("fanPreview")?.text?.contains("咖啡") == true }
            onMain { obsolete.performClick() }
            expect(screen.first, "mingtianxiawu", 0)
            scrub(0, 1, rail = true)
            check(imeView("fanPreview")?.text?.toString() == next)
            if (onMain { ownedPanel().findViewById<View>(R.id.smartText).isShown }) {
                expectUnclipped(R.id.smartText)
            }
            captureKeyboard("smart-second")
            click("fanContinue")
            await("third round") { imeView("fanPreview")?.text?.toString() == finalText }
            check(bounds(R.id.keyboardRows) == keys)
            captureKeyboard("smart-third")
            click("fanPrevious")
            await("return to the chosen second sector") { imeView("fanPreview")?.text?.toString() == next }
            check(calls.toList() == listOf("mingtianxiawu", selected, next))
            click("fanContinue")
            await("third round after an explicit new request") { imeView("fanPreview")?.text?.toString() == finalText }
            scrub(0, 1, rail = true)
            click("fanContinue")
            await("waiting on the selected branch") { imeView("fanStop") != null && calls.last() == late }
            check(imeView("fanApply") == null)
            expect(screen.first, "mingtianxiawu", 0)
            click("fanStop")
            release.countDown()
            await("stop preserves the selected text") { imeView("fanPreview")?.text?.toString() == late }
            scrub(1, 0, rail = true)
            click("fanApply")
            expect(screen.first, finalText)
            check(imeView("fanPreview") == null)
            check(calls.toList() == listOf("mingtianxiawu", selected, next, next, late))
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.singleLongContinuationHighlightsTheNewTextAndKeepsEarlierParagraphsLocal() {
    val prefix = "明天下午有空吗？🎄" + "我想给你讲讲那天的故事。".repeat(24)
    val ending = "如果不方便，改天也可以。"
    val next = prefix + ending
    val tail = prefix.takeLast(256)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        check(language == "zh")
        calls.add(text)
        when (text) {
            "mingtianxiawu" -> arrayOf("ok", prefix)
            tail -> arrayOf("ok", tail + ending)
            else -> error("unexpected context")
        }
    }) {
        chooseLanguage("languageChinese")
        type("mingtianxiawu")
        await("one long option") { imeView("smartAction")?.contentDescription?.contains("故事") == true }
        click("smartAction")
        await("first line of original") { onMain {
            val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
            view.text.toString() == prefix && (view.parent as ScrollView).scrollY == 0
        } }
        click("fanContinue")
        await("show the new sentence, with the complete earlier text above it") { onMain {
            val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
            val text = view.text as? Spanned ?: return@onMain false
            if (text.toString() != next || view.isLayoutRequested) return@onMain false
            val span = text.getSpans(prefix.length, text.length,
                android.text.style.ForegroundColorSpan::class.java).singleOrNull() ?: return@onMain false
            val parent = view.parent as ScrollView
            val line = view.layout.getLineForOffset(prefix.length)
            text.getSpanStart(span) == prefix.length && parent.scrollY > 0 &&
                view.layout.getLineTop(line) >= parent.scrollY &&
                view.layout.getLineBottom(line) <= parent.scrollY + parent.height
        } }
        captureKeyboard("smart-tail")
        check(imeView("fanExpand") == null)
        expect(screen.first, "mingtianxiawu", 0)
        click("fanPrevious")
        await("original preserved") { imeView("fanPreview")?.text?.toString() == prefix }
        click("fanCancel")
        expect(screen.first, "mingtianxiawu", 0)
        check(calls.toList() == listOf("mingtianxiawu", tail))
    }
}

internal fun ImeTestSession.stoppingAContinuationNeverSharesTheUseTargetAcrossDifferentAnswerCounts() {
    val input = "mingtianxiawu"
    val first = "明天下午三点线上碰面。"
    val second = "明天下午三点线下碰面。"
    val reply = second + "就在地铁站门口见吧。"
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val release = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, text ->
        calls.add(text)
        when (text) {
            input -> arrayOf("ok", first, second)
            second -> {
                check(release.await(8, TimeUnit.SECONDS))
                arrayOf("ok", reply)
            }
            else -> error("Unexpected continuation")
        }
    }) {
        try {
            chooseLanguage("languageChinese")
            type(input)
            await("two similar answers") { imeView("smartAction")?.contentDescription?.contains("线上") == true }
            click("smartAction")
            scrub(0, 1, rail = true)
            await("the second complete branch") { imeView("fanPreview")?.text?.toString() == second }
            val use = bounds(R.id.fanApply)
            val next = bounds(R.id.fanContinue)
            captureKeyboard("continuations-pair")
            expectUnclipped(R.id.fanApply, R.id.fanContinue, R.id.fanCancel, R.id.fanExpand)
            leaveAction(R.id.fanContinue, true)
            check(calls.size == 1 && imeView("fanContinue") != null)
            click("fanContinue")
            await("only the selected branch") { calls.size == 2 && calls.last() == second }
            val stop = bounds(R.id.fanStop)
            check(imeView("fanApply") == null)
            captureKeyboard("continuations-busy")
            val held = onMain {
                val button = checkNotNull(activeView(R.id.fanStop))
                check(unclipped(button)) { "Clipped Stop at $stop" }
                checkCandidateTarget(button)
                button.touch(MotionEvent.ACTION_DOWN)
                button
            }
            release.countDown()
            await("single continuation") { imeView("fanPreview")?.text?.toString() == reply }
            val after = bounds(R.id.fanApply)
            onMain {
                check(!held.isAttachedToWindow)
                held.touch(MotionEvent.ACTION_UP)
                checkCandidateTarget(checkNotNull(activeView(R.id.fanApply)))
            }
            check(bounds(R.id.fanContinue) == next && after == use)
            captureKeyboard("continuations-one")
            expectUnclipped(R.id.fanApply, R.id.fanContinue, R.id.fanPrevious)
            expect(screen.first, input, 0)
            click("fanPrevious")
            await("second branch stays selected") { imeView("fanPreview")?.text?.toString() == second }
            check(bounds(R.id.fanApply) == use)
            click("fanCancel")
            expect(screen.first, input, 0)
            expect(screen.second, "")
            check(calls.toList() == listOf(input, second))
            check(stop == next && !Rect.intersects(stop, use) && !Rect.intersects(stop, after)) {
                "Before request: Continue=$next, Use=$use. Waiting: Stop=$stop. Single answer: Use=$after"
            }
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.slidingOffUseNeverCommitsEvenIfTheThumbReturns() {
    click("inputLanguage")
    type("mingtianxiawu")
    openWheel(2)
    scrub(0, 1, rail = true)
    for (back in listOf(false, true)) {
        leaveAction(R.id.fanApply, back)
        check(imeView("fanPreview")?.text?.toString() == "明天下午我会提前到。") {
            "Used an ending after leaving its button, return=$back"
        }
        expect(screen.first, "mingtianxiawu", 0)
    }
    onMain {
        val apply = checkNotNull(activeView(R.id.fanApply))
        apply.touch(MotionEvent.ACTION_DOWN)
        apply.touch(MotionEvent.ACTION_UP)
    }
    expect(screen.first, "明天下午我会提前到。")
}

internal fun ImeTestSession.wheelPreviewsTheWholeReplacementAndOnlyApplyCommits() {
    click("inputLanguage")
    type("mingtianxiawu")
    expect(screen.first, "mingtianxiawu", 0)
    val keys = bounds(R.id.keyboardRows)
    val originalHeight = onMain { screen.first.rootView.height }
    openWheel(2)
    check(bounds(R.id.keyboardRows) == keys)
    check(bounds(R.id.fanArc).bottom <= bounds(R.id.composeBar).top)
    scrub(0, 1, cancel = true, rail = true)
    check(onMain { ownedPanel().findViewById<TextView>(R.id.fanPreview).text.toString() } == "明天下午可以安排。")
    scrub(0, 1, rail = true)
    await("selected sector enlarges after scrubbing the inner guide") { onMain {
        val arc = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
        arc.getChildAt(1).scaleX > 1.14f && arc.getChildAt(0).scaleX < 1.02f
    } }
    await("second complete sentence in the hub") {
        imeView("fanPreview")?.text?.toString() == "明天下午我会提前到。"
    }
    captureKeyboard("continuations-zh")
    check(onMain { screen.first.rootView.height == originalHeight && screen.password.height > 0 })
    expect(screen.first, "mingtianxiawu", 0)
    click("fanExpand")
    expect(screen.first, "mingtianxiawu", 0)
    click("fanExpand")
    click("fanApply")
    expect(screen.first, "明天下午我会提前到。")
    await("wheel dismissed after adopting one candidate") { imeView("fanArc") == null }
}

private fun ImeTestSession.expectWheelOpening(
    expected: String, offset: Int, scene: String? = null, characters: Int = 1, open: () -> Unit,
) {
    val root = onMain { ownedPanel().rootView }
    val fullText = captions.getString(R.string.fan_full)
    // An accessibility click can return after the reader starts moving.
    // Record only the first drawn wheel, never a later matching frame.
    var opening: Pair<IntRange, IntRange>? = null
    val observer = ViewTreeObserver.OnDrawListener {
        if (opening != null) return@OnDrawListener
        val view = root.findViewById<TextView>(R.id.fanPreview) ?: return@OnDrawListener
        if (!view.isShown || view.text.toString() != expected ||
            root.findViewById<TextView>(R.id.fanExpand)?.text?.toString() != fullText
        ) return@OnDrawListener
        val hub = view.parent as ScrollView
        val layout = view.layout ?: return@OnDrawListener
        val first = layout.getLineForOffset(offset)
        val last = layout.getLineForOffset(offset + characters - 1)
        val top = view.totalPaddingTop + layout.getLineTop(first)
        val bottom = view.totalPaddingTop + layout.getLineBottom(last)
        opening = (top until bottom) to (hub.scrollY until hub.scrollY + hub.height)
    }
    onMain { root.viewTreeObserver.addOnDrawListener(observer) }
    try {
        open()
        await("first frame of the selected ending") { onMain { opening != null } }
    } finally {
        onMain { root.viewTreeObserver.removeOnDrawListener(observer) }
    }
    val (line, viewport) = checkNotNull(opening)
    if (scene != null) captureKeyboard(scene)
    check(line.first in viewport && line.last in viewport) { "First new line $line outside hub $viewport" }
}

internal fun ImeTestSession.switchingEndingsShowsTheNewWordsBeforeTheWheelScrolls() {
    val seed = "please do not send it until "
    val first = seed + "we have reviewed it"
    val second = seed + "further notice"
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, spelling ->
        check(spelling == seed && calls.incrementAndGet() == 1)
        arrayOf("ok", first, second)
    }) {
        type(seed)
        await("two continuations") { imeView("smartAction")?.contentDescription?.contains(first) == true }
        fun checkOpening(expected: String, open: () -> Unit) {
            expectWheelOpening(expected, seed.length, open = open)
            expect(screen.first, seed, 0)
        }
        checkOpening(first) { click("smartAction") }
        checkOpening(second) { scrub(0, 1, rail = true) }
        captureKeyboard("smart-selected-ending")
        click("fanExpand")
        await("read the same choice from the start") { onMain {
            val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
            val hub = view.parent as ScrollView
            view.text.toString() == second && !hub.isLayoutRequested && hub.scrollY == 0
        } }
        expect(screen.first, seed, 0)
        checkOpening(second) { click("fanExpand") }
        click("fanApply")
        expect(screen.first, second)
        expect(screen.second, "")
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.mixedWheelComparesSimilarTimesWithoutLosingTheThirdOption() {
    val start = "周六见，"
    val shared = start + "我们在 Central Station 北口的「みどりの窓口」旁边集合，时间是 "
    val early = shared + "14:00，记得带票。"
    val late = shared + "16:00，记得带票。"
    val other = start + "先到駅前のカフェ喝杯咖啡。"
    withLocalWheel(listOf(early, "周六", late, other), slot = 2) {
        expectWheelOpening(late, shared.length, "mixed-wheel-time", 5) { scrub(0, 1, rail = true) }
        click("fanExpand")
        await("compare with the complete message") { onMain {
            val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
            view.text.toString() == late && (view.parent as ScrollView).scrollY == 0
        } }
        expectWheelOpening(late, shared.length, characters = 5) { click("fanExpand") }
        expectWheelOpening(other, start.length) { click("fanArc", other) }
        expectWheelOpening(early, shared.length, characters = 5) { scrub(2, 0) }
        expectWheelOpening(late, shared.length, characters = 5) { scrub(0, 1) }
    }
}

internal fun ImeTestSession.englishOpeningKeepsTheTallerJapaneseEndingVisible() {
    val start = "We can meet at Central Station just before lunch. The exit is "
    val east = start + "東口（ひがしぐち）。"
    val west = start + "西口（にしぐち）。"
    withLocalWheel(listOf(east, west), slot = 1) {
        expectWheelOpening(west, start.length, "mixed-wheel-kanji", 2) { scrub(0, 1, rail = true) }
    }
}

internal fun ImeTestSession.oneHandWheelKeepsTheHourBesideTheChangedMinutes() {
    val full = bounds(R.id.imePanel)
    click("toolHand")
    awaitPanel("one-handed keyboard at left") { it.left == full.left && it.width() < full.width() }
    val start = "明天在 Central Station 北口见，集合时间："
    val earlier = start + "14:15，别忘了带票。"
    val later = start + "14:45，别忘了带票。"
    withLocalWheel(listOf(earlier, later), slot = 1) {
        expectWheelOpening(later, start.length, "mixed-wheel-minutes", 5) { scrub(0, 1) }
        onMain {
            val ring = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
            for ((i, time) in listOf("14:15", "14:45").withIndex()) {
                val cue = ring.getChildAt(i) as TextView
                check(cue.lineCount == 1 && unclipped(cue) && cue.text.toString() == time) {
                    "Sector $i cannot show the complete time in ${cue.width} x ${cue.height}"
                }
                check(cue.contentDescription.toString() == if (i == 0) earlier else later)
            }
        }
    }
}

private fun ImeTestSession.withLocalWheel(labels: List<String>, slot: Int, compare: () -> Unit) {
    val seed = "plan"
    val page = CandidateRenderState(
        CandidateRenderMode.NATIVE, 1, "zh", labels, seed, 0, 0, 1,
    )
    val item = page.items.single { it.grouped }
    check(item.slots.contains(slot))
    type(seed)
    expect(screen.first, seed, 0)
    // Mount the real control on the test keyboard. Synthetic labels are
    // independent of pack revisions and cannot be sent to the editor.
    val picked = mutableListOf<Int>()
    val panel = onMain { ownedPanel() as ViewGroup }
    val wheel = onMain {
        SuzakuContinuationFan(panel.context, page, item, null, {}, null, {}, {}) { picked.add(it) }.also {
            val height = (210 * panel.resources.displayMetrics.density).toInt()
            panel.addView(it.root, 0, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, height))
        }
    }
    try {
        await("mixed-script preview") { imeView("fanPreview")?.text?.toString() == labels.first() }
        compare()
        check(onMain { picked.isEmpty() })
        click("fanApply")
        check(onMain { picked == listOf(slot) })
        expect(screen.first, seed, 0)
        expect(screen.second, "")
    } finally {
        onMain {
            wheel.close()
            panel.removeView(wheel.root)
        }
    }
}

internal fun ImeTestSession.longWheelSelectionReadsOnceAndPausesForManualReview() {
    // This phrase fits without scrolling on a wide, full-size phone.
    // Exercise genuine overflow in the narrower one-handed layout.
    val full = bounds(R.id.imePanel)
    click("toolHand")
    awaitPanel("one-handed keyboard for long endings") { it.width() < full.width() }
    click("inputLanguage")
    type("qingwenxianzai")
    turnCandidatePage(forward = true)
    openWheel(4)
    scrub(0, 1)
    val hub = onMain { ownedPanel().findViewById<TextView>(R.id.fanPreview).parent as ScrollView }
    val ring = onMain { ownedPanel().findViewById<ViewGroup>(R.id.fanArc) }
    await("only the selected ending and center move") { onMain {
        hub.scrollY > 0 && ring.getChildAt(1).scrollY > 0 && ring.getChildAt(0).scrollY == 0
    } }
    val paused = onMain {
        val end = hub.getChildAt(0).height - hub.height
        check(hub.scrollY in 1 until end)
        hub.touch(MotionEvent.ACTION_DOWN)
        hub.touch(MotionEvent.ACTION_UP)
        hub.scrollY
    }
    val cuePause = onMain { ring.getChildAt(1).scrollY }
    captureKeyboard("continuations-zh-long")
    SystemClock.sleep(950)
    check(onMain { hub.scrollY == paused && ring.getChildAt(1).scrollY == cuePause })
    scrub(1, 3)
    check(onMain { ring.getChildAt(1).scrollY == 0 })
    await("new ending reaches its final line", { onMain {
        val cue = ring.getChildAt(3) as TextView
        "preview=${hub.scrollY}+${hub.height}/${hub.getChildAt(0).height} " +
            "cue=${cue.scrollY}+${cue.height}/${cue.layout?.height} width=${cue.width} " +
            "size=${cue.textSize} lines=${cue.lineCount}"
    } }) {
        onMain { hub.scrollY > 0 && hub.scrollY + hub.height == hub.getChildAt(0).height }
    }
    expect(screen.first, "qingwenxianzai", 0)
    click("fanExpand")
    check(onMain { hub.scrollY == 0 })
    click("fanApply")
    expect(screen.first, "请问现在能上车吗？不能的话就再等一会儿。")
}

internal fun ImeTestSession.aClosedOrStaleWheelNeverWritesToAnEditor() {
    chooseLanguage("languageJapanese")
    type("nihongo")
    expect(screen.first, "nihongo", 0)
    openWheel(2)
    val stale = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
    click("fanCancel")
    expect(screen.first, "nihongo", 0)
    openWheel(2)
    key("x")
    key("Backspace")
    expect(screen.first, "nihongo", 0)
    check(imeView("fanArc") == null)
    openWheel(2)
    onMain {
        check(!stale.isAttachedToWindow)
        stale.performClick()
    }
    expect(screen.first, "nihongo", 0)
    click("inputLanguage")
    expectLanguage("EN")
    check(imeView("fanArc") == null)
    click("inputLanguage")
    expectLanguage("日")
    openWheel(2)
    val previous = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
    focus(screen.password, R.string.candidate_secure_input)
    onMain {
        check(!previous.isAttachedToWindow)
        previous.performClick()
    }
    expect(screen.password, "")
    check(imeView("fanArc") == null)
}

internal fun ImeTestSession.theSecondPageWheelFollowsTheHandAndRestoresAfterRotation() {
    val initial = bounds(R.id.imePanel)
    val landscape = landscapeFrom(initial)
    click("toolHand")
    awaitPanel("one-handed keyboard at left") { it.left == initial.left && it.width() < initial.width() }
    type("please send")
    expect(screen.first, "please send", 0)
    turnCandidatePage(forward = true)
    openWheel(3)
    scrub(0, 2)
    captureKeyboard("continuations-en-left")
    expect(screen.first, "please send", 0)
    turnCandidatePage(forward = false)
    check(imeView("fanArc") == null)
    turnCandidatePage(forward = true)
    openWheel(3)
    val previous = onMain {
        val button = ownedPanel().findViewById<View>(R.id.fanApply)
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        button
    }
    awaitPanel("new landscape dock with no stale preview") {
        !previous.isAttachedToWindow && landscape(it)
    }
    onMain { previous.performClick() }
    expect(screen.first, "please send", 0)
    check(imeView("fanArc") == null)
    openWheel(3)
    check(imeView("keyboardRows") == null)
    check(bounds(R.id.fanApply).right <= bounds(R.id.fanArc).left)
    captureKeyboard("continuations-en-landscape")
    click("fanCancel")
    await("keyboard restored after cancel") { imeView("keyboardRows") != null }
    openWheel(3)
    scrub(0, 2)
    click("fanApply")
    expect(screen.first, "please send me your number.")
}
