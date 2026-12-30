package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.os.SystemClock
import android.text.Spanned
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.ScrollView
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.TimeUnit

internal fun ImeTestSession.expectWriting(value: String) = await("workspace preview of length ${value.length}") {
    onMain { activeView(R.id.writingText)?.let { (it as TextView).text.toString() == value } == true }
}

private fun ImeTestSession.expectShortDraftFits() {
    bounds(R.id.writingText)
    onMain {
        val reader = ownedPanel().findViewById<ScrollView>(R.id.writingScroll)
        val body = reader.getChildAt(0) as TextView
        check(body.lineCount == 1 && reader.scrollY == 0 &&
            !reader.canScrollVertically(1) && !reader.canScrollVertically(-1)) {
            "One-line preview has ${body.lineCount} lines, content=${body.height}, " +
                "viewport=${reader.height}, offset=${reader.scrollY}"
        }
    }
}

internal fun ImeTestSession.everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor() {
    // Exercise real controls. Optional tools may already be unfolded on
    // a wider dock. Never record audio, request a grant or send text.
    fun route(target: String, gestures: Int, vararg actions: String) {
        check(actions.size <= gestures) { "Too many gestures to $target" }
        actions.forEach { click(it) }
        await("reach $target with at most $gestures gestures") { imeView(target) != null }
        expect(screen.first, "hi", 0)
    }
    type("hi")
    route("assistantMic", 1, "toolAssistant")
    route("assistantChoices", 1, "assistantCommands")
    route("assistantCommandHelp", 0)
    click("toolAssistant")
    route("writingInsert", 1, "composePreview")
    route("writingClear", 1, "writingExpand")
    route("keyboardRows", 1, "writingExpand")
    route("toolAssistant", 1, "writingShort")
    for ((tool, visible) in listOf(
        "toolVoice" to "voiceDrawer", "toolHandwrite" to "handwriteCanvas",
        "toolStickers" to "stickerGrid",
    )) {
        val path = if (imeView(tool) != null) arrayOf(tool) else arrayOf("toolMore", tool)
        route(visible, 2, *path)
        if (tool == "toolStickers") route("stickerGrid", 1, "stickerEmoji")
        route("keyboardRows", 1, "toolKeyboard")
    }
    val gear = if (imeView("toolSettings") != null) emptyArray() else arrayOf("toolMore")
    route("toolSettings", 1, *gear)
    check(imeView("toolSettings")?.isClickable == true)
    check(imeView("toolPanel")?.isClickable == true)
    expect(screen.first, "hi", 0)
}


// Deliver both contacts through Android's real split dispatch. The other thumb
// may finish more than one edit before the first thumb lifts or the next draw.
private fun ImeTestSession.holdWritingAction(id: Int, vararg edits: View) {
    val held = checkNotNull(activeView(id))
    val stroke = TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock)
    stroke.send(MotionEvent.ACTION_DOWN, held)
    check(held.isPressed)
    for (edit in edits) {
        stroke.send(MotionEvent.ACTION_POINTER_DOWN, held, edit)
        check(edit.isPressed)
        stroke.send(MotionEvent.ACTION_POINTER_UP, held, edit)
    }
    stroke.send(MotionEvent.ACTION_UP, held)
}

internal fun ImeTestSession.writingPressCannotInsertAnEditByTheOtherThumb() {
    click("composePreview")
    type("go")
    onMain { holdWritingAction(R.id.writingInsert, softButton("x")) }
    instrumentation.waitForIdleSync()
    check(onMain { activeView(R.id.writingWorkspace) != null }) { "Old press inserted a changed draft" }
    expectWriting("gox")
    expect(screen.first, "")
    onMain { holdWritingAction(R.id.writingInsert) }
    expect(screen.first, "gox")
}

internal fun ImeTestSession.writingPressRetiresEvenWhenTheTextReturnsToItsOriginalValue() {
    click("composePreview")
    type("go")
    onMain { holdWritingAction(R.id.writingInsert, softButton("x"), softButton("Backspace")) }
    instrumentation.waitForIdleSync()
    check(onMain { activeView(R.id.writingWorkspace) != null }) { "Old press survived editing back to the same text" }
    expectWriting("go")
    expect(screen.first, "")
    click("writingUndo")
    expectWriting("gox")
    click("writingInsert")
    expect(screen.first, "gox")
}

internal fun ImeTestSession.writingPressCannotUndoOrClearANewerDraft() {
    click("composePreview")
    type("abc")
    key("Backspace")
    onMain { holdWritingAction(R.id.writingUndo, softButton("x")) }
    instrumentation.waitForIdleSync()
    expectWriting("abx")
    click("writingUndo")
    expectWriting("ab")
    click("writingExpand")
    bounds(R.id.writingClear)
    onMain { holdWritingAction(R.id.writingClear, checkNotNull(activeView(R.id.writingUndo))) }
    instrumentation.waitForIdleSync()
    expectWriting("abc")
    click("writingClear")
    expectWriting("")
    click("writingUndo")
    expectWriting("abc")
    expect(screen.first, "")
}

internal fun ImeTestSession.writingKeepsTheLocalPinyinChoiceAndQuickUndo() {
    chooseLanguage("languageChinese")
    type("mingtianxiawuqu")
    click("candidateStrip", "明天")
    expect(screen.first, "明天xiawuqu", 0)
    click("composePreview")
    expectWriting("明天xiawuqu")
    click("candidateStrip", "下午去")
    expectWriting("明天下午去")
    expect(screen.first, "明天xiawuqu", 0)
    click("writingUndo")
    expectWriting("明天xiawuqu")
    click("writingShort")
    expect(screen.first, "明天xiawuqu", 0)
    key("Backspace")
    expect(screen.first, "mingtianxiawuqu", 0)
}

internal fun ImeTestSession.writingKeepsTheHybridPinyinChoiceDuringAnExplicitConversion() {
    val spelling = "mingtianxiawuqu"
    val sent = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withHybrid({ _, input ->
        sent.add(input)
        if (input == spelling) arrayOf("ok", "明天下午去") else arrayOf("ok", "下午取")
    }) {
        type(spelling)
        await("first conversion") { imeView("smartText")?.text?.toString() == "明天下午去" }
        click("candidateStrip", "明天")
        expect(screen.first, "明天xiawuqu", 0)
        click("composePreview")
        expectWriting("明天xiawuqu")
        check(sent.toList() == listOf(spelling))
        click("smartAction")
        await("new ending") { imeView("smartAction")?.contentDescription?.contains("下午取") == true }
        click("smartAction")
        expect(screen.first, "明天xiawuqu", 0)
        check(sent.toList() == listOf(spelling, "xiawuqu")) { "Editable readings: $sent" }
        expectWriting("明天下午取")
        click("writingShort")
        expect(screen.first, "明天xiawuqu", 0)
        click("composePreview")
        expectWriting("明天下午取")
        click("writingInsert")
        expect(screen.first, "明天下午取")
        check(sent.size == 2)
    }
}

internal fun ImeTestSession.writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping() {
    chooseLanguage("languageChinese")
    type("ni")
    expect(screen.first, "ni", 0)
    click("composePreview")
    expectWriting("ni")
    check(imeView("toolAssistant") == null && imeView("toolMore") == null)
    type("hao")
    click("candidateStrip", "你好")
    expectWriting("你好")
    expect(screen.first, "ni", 0)
    chooseLanguage("languageEnglish")
    expectLanguage("EN")
    type("abc")
    expectWriting("你好abc")
    click("writingUndo")
    expectWriting("你好")
    click("writingExpand")
    await("expanded draft") { imeView("keyboardRows") == null }
    click("writingExpand")
    await("typing again") { imeView("keyboardRows") != null }
    click("writingShort")
    expect(screen.first, "ni", 0)
    expectLanguage("中")
    check(imeView("writingWorkspace") == null)
    click("composePreview")
    expectLanguage("EN")
    expectWriting("你好")
    leaveAction(R.id.writingInsert, true)
    expectWriting("你好")
    expect(screen.first, "ni", 0)
    click("writingExpand")
    leaveAction(R.id.writingClear, false)
    expectWriting("你好")
    click("writingClear")
    expectWriting("")
    click("writingUndo")
    expectWriting("你好")
    click("writingShort")
    expectLanguage("中")
    expect(screen.first, "ni", 0)
    check(imeView("writingWorkspace") == null)
    type("hao")
    click("candidateStrip", "你好")
    expect(screen.first, "你好")
}

internal fun ImeTestSession.writingGoalKeepsTheNewDateThroughAnotherRoundAndUndo() {
    val thursday = "join us on thursday"
    val friday = "join us on friday"
    val old = "$thursday for lunch."
    val closing = "$friday for lunch."
    val first = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text ->
        if (text == thursday) {
            first.countDown()
            check(release.await(4, TimeUnit.SECONDS))
            arrayOf("ok", old)
        } else {
            // The new reply also contains an outdated version first.
            arrayOf("ok", old, closing)
        }
    }, { language, text, before, full -> calls.add("$language/$text/$before/$full") }) {
        try {
            click("composePreview")
            type(thursday)
            expectWriting(thursday)
            click("smartAction")
            check(first.await(3, TimeUnit.SECONDS))
            repeat("thursday".length) { key("Backspace") }
            type("friday")
            expectWriting(friday)
            drainTyping(release)
            await("the revised invitation is ready for a new request") {
                imeView("smartAction")?.contentDescription?.toString() ==
                    captions.getQuantityString(R.plurals.writing_continue, friday.length, friday.length)
            }
            check(calls.toList() == listOf("en/$thursday//false"))
            expect(screen.first, "")
            captureKeyboard("write-friday")
            click("smartAction")
            await("a closing for Friday") {
                imeView("smartAction")?.contentDescription?.contains(closing) == true
            }
            click("smartAction")
            await("review only the new invitation") { imeView("fanPreview")?.text?.toString() == closing }
            expect(screen.first, "")
            captureKeyboard("write-closing")
            click("fanApply")
            expectWriting(closing)
            expect(screen.first, "")
            click("writingUndo")
            expectWriting(friday)
            click("writingInsert")
            expect(screen.first, friday)
            expect(screen.second, "")
            check(calls.toList() == listOf("en/$thursday//false", "en/$friday//false"))
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.writingRunsOnlyOnTapAndAdoptsEachRoundLocallyUntilExplicitInsert() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        when (text) {
            "nihoa" -> arrayOf("ok", "你好", "你好吗")
            "你好" -> arrayOf("ok", "不应改写", "你好，很高兴认识你。")
            else -> error("Unexpected task")
        }
    }) {
        chooseLanguage("languageChinese")
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        expectUnclipped(R.id.composePreview, R.id.smartText)
        captureKeyboard("quick-start")
        type("ni")
        expect(screen.first, "ni", 0)
        click("composePreview")
        expectWriting("ni")
        type("hoa")
        expectWriting("nihoa")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        expectUnclipped(R.id.writingShort, R.id.writingUndo, R.id.writingInsert, R.id.writingTitle)
        SystemClock.sleep(850)
        check(calls.isEmpty())
        expect(screen.first, "ni", 0)
        fun adopt(value: String, review: Boolean) {
            click("smartAction")
            await("suggested text in the smart rail") {
                imeView("smartAction")?.contentDescription?.contains(value) == true
            }
            click("smartAction")
            if (review) {
                await("the writing wheel") { imeView("fanPreview")?.text?.toString() == value }
                click("fanApply")
            } else check(imeView("fanArc") == null)
            expectWriting(value)
            expect(screen.first, "ni", 0)
        }
        val keys = bounds(R.id.keyboardRows)
        adopt("你好", review = false)
        check(bounds(R.id.keyboardRows) == keys)
        captureKeyboard("writing-first")
        expectShortDraftFits()
        adopt("你好，很高兴认识你。", review = true)
        captureKeyboard("writing-adopted")
        click("writingShort")
        expect(screen.first, "ni", 0)
        click("composePreview")
        expectWriting("你好，很高兴认识你。")
        check(calls.toList() == listOf("zh/nihoa", "zh/你好"))
        click("writingUndo")
        expectWriting("你好")
        expect(screen.first, "ni", 0)
        click("writingInsert")
        expect(screen.first, "你好")
        await("quick typing restored") { imeView("writingWorkspace") == null && imeView("toolAssistant") != null }
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        check(calls.size == 2)
    }
}

internal fun ImeTestSession.writingSwitchRestoresBothRankedListsWithoutAnotherRequest() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text ->
        calls.add(text)
        arrayOf("ok", text + " together", text + " tonight")
    }) {
        type("we can")
        expect(screen.first, "we can", 0)
        fun ready(prefix: String) = await("retained $prefix choices") {
            imeView("smartAction")?.contentDescription?.contains(prefix + " together") == true
        }
        ready("we can")
        click("composePreview")
        type(" go")
        expectWriting("we can go")
        click("smartAction")
        ready("we can go")
        click("writingShort")
        expect(screen.first, "we can", 0)
        ready("we can")
        click("composePreview")
        ready("we can go")
        click("smartAction")
        click("fanApply")
        expectWriting("we can go together")
        click("writingShort")
        ready("we can")
        focus(screen.second, R.string.smart_idle)
        click("composePreview")
        expectWriting("")
        check(calls.toList() == listOf("we can", "we can go"))
    }
}

internal fun ImeTestSession.writingLimitKeepsEveryAdoptedRoundAndExplainsOversizedSuggestions() {
    val start = "明天的读书会，欢迎大家带上自己喜欢的书。".repeat(5).take(95)
    val more = "我们会一起分享最喜欢的一段，再聊聊各自的感受。".repeat(8).take(160)
    val almost = start + more.repeat(25)
    check(almost.length == 4095)
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, spelling ->
        when (calls.incrementAndGet()) {
            1 -> arrayOf("ok", start)
            in 2..26 -> arrayOf("ok", spelling + more)
            27 -> arrayOf("ok", spelling + "到时见。")
            28 -> arrayOf("ok", spelling + "到时见。", spelling + "好")
            else -> error("Unexpected request at the draft limit")
        }
    }) {
        chooseLanguage("languageChinese")
        click("composePreview")
        type("mingtian")
        val keys = bounds(R.id.keyboardRows)
        click("smartAction")
        await("first writing choice") { imeView("smartAction")?.contentDescription?.contains("读书会") == true }
        click("smartAction")
        fun expectRound(text: String) = await("continuation of length ${text.length}") {
            onMain { (activeView(R.id.fanPreview) as? TextView)?.text?.toString() == text }
        }
        expectRound(start)
        repeat(25) {
            click("fanContinue")
            expectRound(start + more.repeat(it + 1))
        }
        click("fanApply")
        fun room(left: Int) {
            val title = captions.getString(R.string.writing_title) + "\n" +
                captions.getQuantityString(R.plurals.writing_room, left, left)
            await("remaining capacity $left") { imeView("writingTitle")?.text?.toString() == title }
            expectUnclipped(R.id.writingTitle)
            check(bounds(R.id.keyboardRows) == keys)
            expect(screen.first, "")
        }
        expectWriting(almost)
        room(1)
        click("smartAction")
        await("accurate capacity feedback") {
            imeView("smartAction")?.contentDescription?.toString() == captions.getString(R.string.writing_no_room)
        }
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        expectUnclipped(R.id.smartText)
        captureKeyboard("writing-room")
        click("smartAction")
        await("only the fitting suggestion") { imeView("smartAction")?.contentDescription?.contains("好") == true }
        click("smartAction")
        expectRound(almost.takeLast(256) + "好")
        click("fanApply")
        val complete = almost + "好"
        expectWriting(complete)
        room(0)
        type("x")
        expectWriting(complete)
        key("Backspace")
        expectWriting(almost)
        room(1)
        click("writingUndo")
        expectWriting(complete)
        room(0)
        click("writingInsert")
        expect(screen.first, complete)
        check(calls.get() == 28)
    }
}

internal fun ImeTestSession.writingSharesOnlyTheHighlightedPartAndTheChosenBranch() {
    val first = "明天的读书会，我们先用半小时交流最近读过的书。每个人可以挑一段喜欢的文字，" +
        "讲讲为什么想把它分享给大家。没有提前准备也没关系，带着一个问题来听就好。" +
        "不用做幻灯片，也不用带电脑，现场会有纸笔和一些空白书签。" +
        "如果时间充裕，我们就一起选下个月的书。请在周五前把书名发给我，我会把书单放进活动通知里。"
    val paragraph = first + "这次场地换到了图书馆二楼的小会议室，走楼梯上去，看到蓝色的指示牌再向左转。" +
        "一楼服务台可以借到临时通行证。大家尽量提前十分钟到，留点时间找位置、倒杯水。" +
        "结束以后想留下来聊的朋友，可以去旁边的咖啡馆。需要线上参加的同学，我会单独发会议链接。" +
        "最后，请大家再确认一下活动开始的"
    check(first.length <= 160 && paragraph.length - first.length <= 160 && paragraph.length > 256)
    checkWritingContext(first, paragraph, paragraph.takeLast(249))
}

internal fun ImeTestSession.writingHighlightAndRequestSkipTheSameDividedAccent() {
    // The naive 256-scalar tail with "shijian" starts on the accent.
    // Skip the entire cluster. The next scalar itself spans two UTF-16 units.
    val heading = "明天的读书会在 Cafe\u0301"
    val excerpt = "📚" + "可带纸质书或电子书。".repeat(24) + "预留分享时间。"
    check(excerpt.codePointCount(0, excerpt.length) == 248)
    val paragraph = heading + excerpt
    checkWritingContext(paragraph.take(132), paragraph, excerpt, rotate = true)
}

internal fun ImeTestSession.writingHighlightAndUndoKeepTheWholeJoinedEmojiAcrossAFieldChange() {
    // The naive start falls on the ZWJ inside the four-scalar emoji.
    val heading = "明天的读书会有技术分享 👩🏽‍💻"
    val excerpt = "📚" + "可带纸质书或电子书。".repeat(24) + "欢迎来分享。"
    check(excerpt.codePointCount(0, excerpt.length) == 247)
    val paragraph = heading + excerpt
    checkWritingContext(paragraph.take(132), paragraph, excerpt, rotate = true, park = true)
}

internal fun ImeTestSession.recentWritingAcrossANewlineOmitsTheWholeFlagInMixedDirectionText() {
    onMain {
        screen.first.inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE
        screen.first.imeOptions = EditorInfo.IME_ACTION_NONE
    }
    restartFirstEditor()
    val heading = "明天的读书会 里约 🇧🇷"
    val excerpt = "الساعة " + "可带纸质书或电子书。".repeat(24) + "\n"
    check(excerpt.codePointCount(0, excerpt.length) == 248)
    val paragraph = heading + excerpt
    checkWritingContext(paragraph.take(132), paragraph, excerpt, rotate = true, park = true)
}

internal fun ImeTestSession.backspaceAndUndoRespectWholeTextElementsInAnOwnedDraft() {
    val parts = listOf(
        "ok" to "한", "a\u200D" to "b", "や\u200D" to "中",
        "文" to "🇨🇳\uFE0F", "文" to "👩🏽‍💻", "文" to "🇯🇵", "文🇯🇵" to "🇨",
        "項" to "\u0600٢", "項" to "か\u3099", "文" to "\r\n",
        "x" to "🧑🏿‍🚀", "x" to "👨‍👩‍👧‍👦", "x\n" to "\u0301",
        "x" to "☔️", "x" to "1️⃣",
    )
    for ((before, unit) in parts) {
        val draft = WritingDraft(9, SuzakuLanguagePair(), false, before + unit, false) { _, _, _ -> null }
        check(draft.backspace() && draft.text == before) { "Unexpected draft boundary for $unit" }
        check(draft.undo() && draft.text == before + unit)
        check(draft.finishSegment(false))
        check(draft.backspace() && draft.text == before) { "Unexpected accepted boundary for $unit" }
        check(draft.undo() && draft.text == before + unit)
    }
    val limit = WritingContext.LIMIT
    for ((before, unit) in listOf(
        "漢".repeat(limit - 1) to "文",
        "a" to "か" + "\u3099".repeat(limit - 2),
        "👩🏽‍💻".repeat(limit / 4 - 1) to "👩🏽‍💻",
    )) {
        val elapsed = SystemClock.elapsedRealtimeNanos()
        repeat(12) { check(dropLastTextElement(before + unit) == before) }
        if (InstrumentationRegistry.getArguments().getString("capsTrials") != null) {
            instrumentation.sendStatus(0, android.os.Bundle().apply {
                putLong("elementNs", SystemClock.elapsedRealtimeNanos() - elapsed)
            })
        }
    }
    expect(screen.first, "")
}

internal fun ImeTestSession.recentWorkspaceCutsRespectWholeEmojiOnThisAndroidVersion() {
    // Exercise Android's break iterator. Host JDKs ship a different
    // character database. At a cut, no half emoji or extra prefix goes out.
    for (cluster in listOf("👩🏽‍💻", "🇯🇵", "🎅🏻", "1\uFE0F\u20E3", "☕️", "👨‍👩‍👧‍👦")) {
        val count = cluster.codePointCount(0, cluster.length)
        for (cut in 0..count) {
            val rest = "文".repeat(WritingContext.RECENT - count + cut)
            val text = "外" + cluster + rest
            val tail = SmartRounds.contextTail(text, text.codePointCount(0, text.length))
            check(tail == if (cut == 0) cluster + rest else rest) { "Incorrect cut $cut of $count" }
            val suffix = rest.takeLast(3)
            val window = WritingContext.excerpt(text, suffix, null)
            check(window.before + suffix == tail && window.allows(suffix))
        }
    }
}

private fun ImeTestSession.checkWritingContext(
    first: String,
    paragraph: String,
    recentBefore: String,
    rotate: Boolean = false,
    park: Boolean = false,
) {
    val host = "outside the workspace "
    onMain {
        screen.first.setText(host)
        screen.first.setSelection(host.length)
    }
    val calls = java.util.concurrent.ConcurrentLinkedQueue<Triple<String, String, Boolean>>()
    // A line break is an explicit key press. Model answers cannot supply it.
    val answer = paragraph.removeSuffix("\n")
    withSmartModel({ language, spelling ->
        check(language == "zh")
        when (spelling) {
            "mingtian" -> arrayOf("ok", first)
            first -> arrayOf("ok", answer)
            "shijian" -> arrayOf("ok", "时间", "事件")
            "时间" -> arrayOf("ok", "时间。我们明天见！")
            else -> error("Unexpected writing suffix")
        }
    }, { _, spelling, before, full -> calls.add(Triple(spelling, before, full)) }) {
        chooseLanguage("languageChinese")
        click("composePreview")
        type("mingtian")
        click("smartAction")
        await("first writing choice") { imeView("smartAction")?.contentDescription?.contains("读书会") == true }
        click("smartAction")
        await("first paragraph") { imeView("fanPreview")?.text?.toString() == first }
        click("fanContinue")
        await("a longer paragraph") { imeView("fanPreview")?.text?.toString() == answer }
        click("fanApply")
        if (answer != paragraph) key("Enter")
        expectWriting(paragraph)
        type("shijian")
        val composed = paragraph + "shijian"
        expectWriting(composed)
        var keyboard = bounds(R.id.imePanel)
        click("writingExpand")
        fun selected(id: String, start: Int) {
            await("visible excerpt in the draft") {
                imeView(id)?.isSelected == true && onMain {
                    val value = (activeView(R.id.writingText) as? TextView)?.text as? Spanned ?: return@onMain false
                    val color = value.getSpans(0, value.length, android.text.style.BackgroundColorSpan::class.java)
                        .singleOrNull() ?: return@onMain false
                    value.getSpanStart(color) == start && value.getSpanEnd(color) == value.length
                }
            }
            expectUnclipped(R.id.writingRecent, R.id.writingWhole, R.id.writingShort,
                R.id.writingUndo, R.id.writingClear, R.id.writingInsert)
            val expanded = bounds(R.id.imePanel)
            check(expanded == keyboard) { "Draft reader moved the keyboard from $keyboard to $expanded" }
        }
        selected("writingRecent", paragraph.length - recentBefore.length)
        onMain {
            val reader = ownedPanel().findViewById<ScrollView>(R.id.writingScroll)
            check(reader.scrollY > 0)
            reader.scrollTo(0, 0)
        }
        instrumentation.waitForIdleSync()
        captureKeyboard(when {
            answer != paragraph -> "writing-two-lines"
            park -> "writing-joined"
            rotate -> "writing-accent"
            else -> "writing-recent"
        })
        check(calls.size == 2)
        click("smartAction")
        await("recent preview") { imeView("smartAction")?.contentDescription?.contains("时间") == true }
        check(calls.last() == Triple("shijian", recentBefore, false))
        click("writingWhole")
        selected("writingWhole", 0)
        check(onMain { ownedPanel().findViewById<ScrollView>(R.id.writingScroll).scrollY == 0 })
        if (!rotate) captureKeyboard("writing-whole")
        check(calls.size == 3)
        click("smartAction")
        await("full preview") { imeView("smartAction")?.contentDescription?.contains("时间") == true }
        check(calls.last() == Triple("shijian", paragraph, true))
        holdChoice("smartAction")
        await("full-context branch") { imeView("fanPreview")?.text?.toString() == "时间" }
        await("review includes full draft scope") {
            imeView("fanContinue")?.contentDescription?.toString() == captions.getString(R.string.round_reason_full, 2)
        }
        click("fanContinue")
        await("accepted branch in context") { imeView("fanPreview")?.text?.toString() == "时间。我们明天见！" }
        click("fanApply")
        check(calls.last() == Triple("时间", paragraph, true))
        check(calls.size == 5 && calls.none { it.first.contains(host) || it.second.contains(host) })
        expectWriting(paragraph + "时间。我们明天见！")
        expect(screen.first, host)
        if (rotate) {
            val old = onMain {
                val undo = ownedPanel().findViewById<View>(R.id.writingUndo)
                screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
                undo
            }
            awaitPanel("same workspace on the landscape dock") {
                it.width() > keyboard.width() && onMain {
                    !old.isAttachedToWindow && screen.first.hasFocus() &&
                        screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
                }
            }
            bounds(R.id.writingWorkspace)
            onMain { old.performClick() }
            expectWriting(paragraph + "时间。我们明天见！")
            click("writingUndo")
            expectWriting(composed)
            keyboard = bounds(R.id.imePanel)
            click("writingExpand")
            selected("writingWhole", 0)
            click("writingRecent")
            selected("writingRecent", paragraph.length - recentBefore.length)
            expect(screen.first, host)
            check(calls.size == 5)
        }
        if (park) {
            click("writingWhole")
            selected("writingWhole", 0)
            click("writingShort")
            expect(screen.first, host)
        }
        focus(screen.second, R.string.smart_idle)
        click("composePreview")
        expectWriting("")
        type("ni")
        click("writingExpand")
        selected("writingRecent", 0)
        expectWriting("ni")
        expect(screen.first, host)
        expect(screen.second, "")
        check(calls.size == 5)
    }
}

internal fun ImeTestSession.changingScopeRetiresTheOldRequestAndNeverCarriesConsentAcrossGrants() {
    val pending = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    val scopes = java.util.concurrent.ConcurrentLinkedQueue<Boolean>()
    withSmartModel({ _, text ->
        if (scopes.size == 1) {
            pending.countDown()
            release.await(4, TimeUnit.SECONDS)
            returned.countDown()
        }
        arrayOf("ok", "$text later")
    }, { _, _, _, full -> scopes.add(full) }) {
        try {
            click("composePreview")
            type("we can")
            expectWriting("we can")
            click("writingExpand")
            click("writingWhole")
            click("smartAction")
            check(pending.await(3, TimeUnit.SECONDS))
            click("writingRecent")
            release.countDown()
            check(returned.await(3, TimeUnit.SECONDS))
            await("recent excerpt after stale answer") {
                imeView("smartAction")?.contentDescription?.toString() == captions.getQuantityString(R.plurals.writing_continue, 6, 6)
            }
            check(scopes.toList() == listOf(true))
            click("writingWhole")
            val app = context.applicationContext as ImePreviewApplication
            val entry = checkNotNull(ModelCredentialStore(app).entry())
            val access = AssistantAccess.smart(app)
            access.enable(entry, "second-fixture", "chat-completions", checkNotNull(access.read()))
            await("previous consent has expired") {
                imeView("writingRecent")?.isSelected == true && imeView("writingWhole")?.isSelected == false &&
                    imeView("smartAction")?.contentDescription?.toString() == captions.getQuantityString(R.plurals.writing_continue, 6, 6)
            }
            expectWriting("we can")
            check(scopes.toList() == listOf(true))
            click("smartAction")
            await("explicit request in the new scope") {
                imeView("smartAction")?.contentDescription?.contains("we can later") == true
            }
            check(scopes.toList() == listOf(true, false))
            expect(screen.first, "")
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.returningToAnUneditedDraftKeepsItsSeparatePaidPreview() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text ->
        calls.add(text)
        arrayOf("ok", text + if (calls.size == 1) " later" else " next week")
    }) {
        type("we can")
        expect(screen.first, "we can", 0)
        fun ready(ending: String) = await("an answer for the correct surface") {
            imeView("smartAction")?.contentDescription?.contains("we can $ending") == true
        }
        ready("later")
        click("composePreview")
        expectWriting("we can")
        click("smartAction")
        ready("next week")
        click("writingShort")
        ready("later")
        click("composePreview")
        ready("next week")
        check(calls.toList() == listOf("we can", "we can"))
        expect(screen.first, "we can", 0)
    }
}

internal fun ImeTestSession.writingSurvivesRotationOnlyInItsOwnEditorWithNoImplicitRequest() {
    // Compact landscape folds the smart row and the writing actions.
    // Compare with the ordinary two-row dock, including on minimum keys.
    val quick = bounds(R.id.imePanel)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text -> calls.add(text); arrayOf("ok", text + " later") }) {
        click("composePreview")
        expectWriting("")
        expectShortDraftFits()
        type("meet here")
        expectWriting("meet here")
        val initial = bounds(R.id.imePanel)
        val landscape = landscapeFrom(quick)
        val old = onMain {
            val previous = ownedPanel().findViewById<View>(R.id.writingInsert)
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
            previous
        }
        awaitPanel("landscape writing keyboard") {
            !old.isAttachedToWindow && it.height() < initial.height() && landscape(it)
        }
        // The accessibility window follows the dock's first layout. Require
        // both the new view and its visible navigation controls, as in portrait.
        bounds(R.id.writingWorkspace)
        expectWriting("meet here")
        expectUnclipped(R.id.writingShort, R.id.writingUndo, R.id.writingInsert, R.id.writingTitle)
        onMain { old.performClick() }
        expect(screen.first, "")
        captureKeyboard("writing-landscape")
        expectShortDraftFits()
        val compact = bounds(R.id.imePanel)
        val row = bounds(R.id.writingPreview)
        check(row.right <= bounds(R.id.writingActions).left)
        click("writingExpand")
        expectUnclipped(R.id.writingRecent, R.id.writingWhole, R.id.writingClear, R.id.writingInsert)
        check(bounds(R.id.imePanel) == compact && bounds(R.id.writingPreview).height() > row.height())
        check(imeView("keyboardRows") == null)
        captureKeyboard("writing-landscape-expanded")
        click("writingExpand")
        bounds(R.id.keyboardRows)
        check(bounds(R.id.imePanel) == compact && bounds(R.id.writingPreview) == row)
        check(calls.isEmpty())
        type(" soon")
        expectWriting("meet here soon")
        click("smartAction")
        await("one explicit call after rotation") {
            imeView("smartAction")?.contentDescription?.contains("meet here soon later") == true
        }
        click("smartAction")
        await("landscape review") { imeView("fanPreview")?.text?.toString() == "meet here soon later" }
        check(imeView("keyboardRows") == null)
        click("fanApply")
        expectWriting("meet here soon later")
        expect(screen.first, "")
        click("writingUndo")
        expectWriting("meet here soon")
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
        awaitPanel("return to writing in portrait") {
            it.width() == initial.width() && screen.resources.configuration.orientation == Configuration.ORIENTATION_PORTRAIT
        }
        bounds(R.id.writingWorkspace)
        expectWriting("meet here soon")
        check(calls.toList() == listOf("meet here soon"))
        focus(screen.second, R.string.smart_idle)
        check(imeView("writingWorkspace") == null)
        expect(screen.first, "")
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.waitingWorkspaceCannotSendOrInsertIntoTheNextEditor() {
    val received = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, text ->
        received.countDown()
        release.await(3, TimeUnit.SECONDS)
        returned.countDown()
        arrayOf("ok", text + " tomorrow")
    }) {
        try {
            click("composePreview")
            type("see you")
            expectWriting("see you")
            val old = onMain { ownedPanel().findViewById<View>(R.id.writingInsert) }
            click("smartAction")
            check(received.await(2, TimeUnit.SECONDS))
            type(" soon")
            expectWriting("see you soon")
            expect(screen.first, "")
            focus(screen.second, R.string.smart_idle)
            release.countDown()
            check(returned.await(3, TimeUnit.SECONDS))
            onMain { old.performClick() }
            await("new editor with a clean keyboard") {
                imeView("writingWorkspace") == null && imeView("fanArc") == null &&
                    imeView("smartAction")?.contentDescription?.contains("tomorrow") != true
            }
            expect(screen.first, "")
            expect(screen.second, "")
            focus(screen.password, R.string.candidate_secure_input)
            check(imeView("composePreview")?.isClickable == false && imeView("writingWorkspace") == null)
        } finally {
            release.countDown()
        }
    }
}
