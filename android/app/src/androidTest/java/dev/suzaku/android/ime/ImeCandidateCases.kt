package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.BaseInputConnection
import android.widget.LinearLayout
import android.widget.TextView
import java.util.concurrent.TimeUnit

private const val PINYIN = "mingtianxiawuqu"
private const val WHOLE = "明天下午去"

/** Inspect the rendered row before using the same down/up pair as a finger.
 * An accessibility click alone could also activate an off-screen child. */
private fun ImeTestSession.pinyinRow(model: Boolean, vararg words: String, tap: Int? = null) {
    fun label(slot: Int): TextView? = if (model) {
        activeView(listOf(R.id.smartText, R.id.smartSecond, R.id.smartThird)[slot]) as? TextView
    } else (activeView(R.id.candidateStrip) as? LinearLayout)?.getChildAt(2 * slot) as? TextView
    fun target(slot: Int) = if (model && slot == 0) activeView(R.id.smartAction) else label(slot)
    await("whole Pinyin choices in the starting viewport", { onMain {
        words.indices.joinToString { slot ->
            label(slot)?.let { "${it.text.length} chars, ${it.width}x${it.height}@${it.textSize}, right=${it.right}, " +
                "parent=${(it.parent as? View)?.width}, shown=${it.isShown}, clear=${unclipped(it)}" } ?: "missing"
        }
    } }) {
        onMain {
            words.indices.all { slot ->
                val chip = label(slot) ?: return@all false
                chip.isShown && chip.text.toString() == words[slot] && chip.showsWholeLine() && unclipped(chip) &&
                    chip.textSize >= 14 * chip.resources.displayMetrics.density - 1
            }
        }
    }
    instrumentation.waitForIdleSync()
    onMain {
        words.indices.forEach { slot -> checkCandidateTarget(checkNotNull(target(slot))) }
        if (tap != null) {
            val chip = checkNotNull(target(tap))
            val now = SystemClock.uptimeMillis()
            chip.touch(MotionEvent.ACTION_DOWN, pressTime = now)
            chip.touch(MotionEvent.ACTION_UP, pressTime = now)
        }
    }
    instrumentation.waitForIdleSync()
}

internal fun ImeTestSession.pullingASingleModelWordDoesNotChooseIt() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你")
    }) {
        chooseLanguage("languageChinese")
        type("ni")
        await("a single ready word without an expanded list") {
            onMain {
                (activeView(R.id.smartBar) as? SmartCandidateRail)?.firstDirect()?.labels == listOf("你") &&
                    (activeView(R.id.candidateArea) as SuzakuCandidateViewport).onPull == null
            }
        }
        val word = onMain { checkNotNull(activeView(R.id.smartAction)).also { checkCandidateTarget(it) } }
        for (move in listOf(16f, null)) {
            pressInCandidateRow(word, 16f, move)
            check(onMain { screen.first.text.toString() != "你" }) { "A short pull accepted the only AI word" }
            expect(screen.first, "ni", 0)
        }
        pressInCandidateRow(word, 2f, 2f)
        expect(screen.first, "你")
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.pinyinStepsKeepOneSpanAndBackspaceReversesEachChoice() {
    withSmartModel({ _, _ -> error("local conversion only") }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        val keyboard = bounds(R.id.keyboardRows)
        type(PINYIN)
        expect(screen.first, PINYIN, 0)
        pinyinRow(false, WHOLE, "明天", "明天下午")
        captureKeyboard("local-pinyin-choice")
        pinyinRow(false, WHOLE, "明天", "明天下午", tap = 1)
        expect(screen.first, "明天xiawuqu", 0)
        pinyinRow(false, "下午去", "下午")
        captureKeyboard("local-pinyin-tail")
        key("Backspace")
        expect(screen.first, PINYIN, 0)
        pinyinRow(false, WHOLE, "明天", "明天下午", tap = 2)
        expect(screen.first, "明天下午qu", 0)
        key("Backspace")
        expect(screen.first, PINYIN, 0)
        pinyinRow(false, WHOLE, "明天", "明天下午", tap = 1)
        pinyinRow(false, "下午去", "下午", tap = 1)
        expect(screen.first, "明天下午qu", 0)
        key("Backspace")
        expect(screen.first, "明天xiawuqu", 0)
        key("Backspace")
        expect(screen.first, PINYIN, 0)
        pinyinRow(false, WHOLE, "明天", "明天下午", tap = 0)
        expect(screen.first, WHOLE)
        type(PINYIN)
        pinyinRow(false, WHOLE, "明天", "明天下午", tap = 1)
        pinyinRow(false, "下午去", "下午", tap = 1)
        pinyinRow(false, "去", tap = 0)
        expect(screen.first, WHOLE + WHOLE)
        check(bounds(R.id.keyboardRows) == keyboard && imeView("fanArc") == null)
    }
}

internal fun ImeTestSession.localPinyinHandoffKeepsTheNextStepAndUndoesInOrder() {
    chooseLanguage("languageChinese")
    type(PINYIN)
    pinyinRow(false, WHOLE, "明天", "明天下午", tap = 1)
    expect(screen.first, "明天xiawuqu", 0)
    hideAndTapEditor { click("toolCollapse") }
    expect(screen.first, "明天xiawuqu", 0)
    pinyinRow(false, "下午去", "下午", tap = 1)
    expect(screen.first, "明天下午qu", 0)
    key("Backspace")
    expect(screen.first, "明天xiawuqu", 0)
    key("Backspace")
    expect(screen.first, PINYIN, 0)
}

internal fun ImeTestSession.modelPinyinHandoffOnRestartKeepsThePrefixAndManualBoundary() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("ok", WHOLE, "明天下午取")
    }) {
        chooseLanguage("languageChinese")
        type(PINYIN)
        pinyinRow(true, WHOLE, "明天", "明天下午", tap = 1)
        expect(screen.first, "明天xiawuqu", 0)
        restartFirstEditor()
        if (android.os.Build.VERSION.SDK_INT < 30) {
            expect(screen.first, "明天xiawuqu")
            check(imeView("smartSecond") == null && calls.size == 1)
            return@withSmartModel
        }
        expect(screen.first, "明天xiawuqu", 0)
        pinyinRow(true, "下午去", "下午")
        key("Backspace")
        expect(screen.first, PINYIN, 0)
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        pinyinRow(true, WHOLE, "明天", "明天下午")
        check(calls.toList() == listOf(PINYIN))
    }
}

internal fun ImeTestSession.pinyinStepsReuseOneModelAnswerAndKeepEveryRankReachable() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, spelling ->
        calls.add("$language/$spelling")
        arrayOf("ok", WHOLE, "明天下午取", "明天去吧")
    }) {
        chooseLanguage("languageChinese")
        type(PINYIN)
        pinyinRow(true, WHOLE, "明天", "明天下午")
        expect(screen.first, PINYIN, 0)
        captureKeyboard("smart-pinyin-choice")
        check(imeView("candidateStrip") == null)
        click("smartCount")
        await("original model results") { imeView("fanArc") != null }
        scrub(0, 1, rail = true)
        check(imeView("fanPreview")?.text?.toString() == "明天下午取")
        click("smartAction")
        pinyinRow(true, WHOLE, "明天", "明天下午", tap = 1)
        expect(screen.first, "明天xiawuqu", 0)
        pinyinRow(true, "下午去", "下午", tap = 1)
        expect(screen.first, "明天下午qu", 0)
        pinyinRow(true, "去", "取")
        key("Backspace")
        expect(screen.first, "明天xiawuqu", 0)
        key("Backspace")
        expect(screen.first, PINYIN, 0)
        pinyinRow(true, WHOLE, "明天", "明天下午", tap = 2)
        pinyinRow(true, "去", "取", tap = 1)
        expect(screen.first, "明天下午取")
        check(calls.toList() == listOf("zh/$PINYIN")) { "Unexpected model request count: ${calls.size}" }
    }
}

internal fun ImeTestSession.pinyinStepsDoNotFollowAChangedDraftOrAnotherField() {
    chooseLanguage("languageChinese")
    type(PINYIN)
    pinyinRow(false, WHOLE, "明天", "明天下午", tap = 1)
    key("n")
    key("Backspace")
    expect(screen.first, "明天xiawuqu", 0)
    key("Backspace")
    expect(screen.first, "明天xiawuq", 0)
    key("u")
    pinyinRow(false, "下午去", "下午", tap = 1)
    expect(screen.first, "明天下午qu", 0)
    focus(screen.second, R.string.candidate_empty)
    key("Backspace")
    expect(screen.second, "")
    expect(screen.first, "明天下午qu")
}

internal fun ImeTestSession.pinyinStepsRetainTheUnfinishedLastSyllableOnALiteralOnlyLocalPage() {
    chooseLanguage("languageChinese")
    val unfinished = PINYIN.dropLast(1)
    type(unfinished)
    expect(screen.first, unfinished, 0)
    pinyinRow(false, "明天", "明天下午", tap = 1)
    expect(screen.first, "明天下午q", 0)
    key("Backspace")
    expect(screen.first, unfinished, 0)
    pinyinRow(false, "明天", "明天下午", tap = 0)
    expect(screen.first, "明天xiawuq", 0)
    pinyinRow(false, "下午", tap = 0)
    expect(screen.first, "明天下午q", 0)
    key("u")
    pinyinRow(false, "去", tap = 0)
    expect(screen.first, WHOLE)
}

internal fun ImeTestSession.pinyinStepsDisarmHeldEnterAndOnlyTheEditedTailCanStartANewRequest() {
    val sent = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, input ->
        sent.add("$language/$input")
        when (input) {
            PINYIN -> arrayOf("ok", WHOLE)
            "xiawuquna" -> arrayOf("ok", "下午去哪")
            else -> arrayOf("empty")
        }
    }) {
        chooseLanguage("languageChinese")
        type(PINYIN)
        pinyinRow(true, WHOLE, "明天", "明天下午")
        check(imeView("smartCount") == null)
        val enter = onMain { softButton(finishTyping).apply { touch(MotionEvent.ACTION_DOWN) } }
        pinyinRow(true, WHOLE, "明天", "明天下午", tap = 1)
        pinyinRow(true, "下午去", "下午")
        onMain { enter.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        expect(screen.first, "明天xiawuqu", 0)
        type("na")
        pinyinRow(true, "下午去哪")
        expect(screen.first, "明天xiawuquna", 0)
        key(finishTyping)
        expect(screen.first, "明天下午去哪")
        check(sent.toList() == listOf("zh/$PINYIN", "zh/xiawuquna"))
    }
}

internal fun ImeTestSession.statusLabelsFitWithoutScrollingOrInheritingAWordAction() {
    fun checkStatus(message: Int) {
        val label = captions.getString(message)
        await("idle candidate strip") {
            imeView("candidateStrip")?.findAccessibilityNodeInfosByText(label)
                ?.any { it.isVisibleToUser && it.text?.toString() == label } == true
        }
        instrumentation.waitForIdleSync()
        onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            check(strip.childCount == 1)
            val chip = strip.getChildAt(0) as TextView
            check(!chip.isClickable && !chip.isLongClickable && !chip.performClick())
            check(chip.text.toString() == label && chip.showsWholeLine() &&
                !scroll.canScrollHorizontally(-1) && !scroll.canScrollHorizontally(1)) {
                "Status ${captions.getResourceEntryName(message)} needs a scroll " +
                    "(chip=${chip.width}, text=${chip.textSize}, available=${scroll.width})"
            }
        }
    }
    withSmartModel({ _, _ -> error("local input only") }) {
        click("smartPause")
        checkStatus(R.string.candidate_empty)
        captureKeyboard("status-empty")
        type("he")
        expect(screen.first, "he", 0)
        repeat(2) { key("Backspace") }
        expect(screen.first, "")
        checkStatus(R.string.candidate_empty)
        val full = bounds(R.id.imePanel)
        click("toolHand")
        awaitPanel("left hand with blank suggestions") { it.left == full.left && it.right < full.right }
        checkStatus(R.string.candidate_empty)
        expect(screen.first, "")
        focus(screen.password, R.string.candidate_secure_input)
        checkStatus(R.string.candidate_secure_input)
        focus(screen.number, R.string.candidate_direct_input)
        checkStatus(R.string.candidate_direct_input)
        onMain {
            screen.second.inputType = android.text.InputType.TYPE_CLASS_TEXT or
                android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        }
        focus(screen.second, R.string.candidate_switch_to_convert)
        checkStatus(R.string.candidate_switch_to_convert)
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.threeShortLocalReadingsFitBeforeThePageControl() {
    withSmartModel({ _, _ -> error("local paging only") }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        type("ni")
        expectPage(1)
        captureKeyboard("short-page-one")
        val chosen = onMain {
            val panel = ownedPanel()
            val strip = panel.findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            val chips = (0..2).map { strip.getChildAt(2 * it) as TextView }
            val density = strip.resources.displayMetrics.density
            val room = scroll.width - scroll.horizontalFadingEdgeLength
            val count = if (room >= 146 * density) 3 else 2
            checkCandidateTarget(chips.first())
            check(scroll.scrollX == 0 && chips.take(count).all { it.showsWholeLine() && it.right <= room }) {
                val sizes = chips.map { "${it.text.length}:${it.width}x${it.height}@${it.textSize} end=${it.right}" }
                "Expected $count whole conversions in $room px, got $sizes"
            }
            val chip = chips[count - 1]
            check(chip.textSize >= 14 * density - 1 && chip.width >= 44 * density - 1)
            val word = SuzakuNativeBridge.nativeCandidateLabel(count - 1)
            check(word.isNotEmpty() && chip.text.toString().endsWith(word))
            val down = SystemClock.uptimeMillis()
            chip.touch(MotionEvent.ACTION_DOWN, pressTime = down)
            chip.touch(MotionEvent.ACTION_UP, pressTime = down)
            word
        }
        expect(screen.first, chosen)
        check(imeView("fanArc") == null)
    }
}

internal fun ImeTestSession.aLongSpellingLeavesRoomForItsOnlyCorrectionAndResetsOnEdit() {
    withSmartModel({ _, _ -> error("local spelling only") }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        val full = bounds(R.id.imePanel)
        click("toolHand")
        awaitPanel("narrowed keyboard at left") { it.left == full.left && it.right < full.right }
        val seed = "yuanzeshangbuixng"
        val word = "原则上不行"
        type(seed)
        expect(screen.first, seed, 0)
        fun chips() = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        fun tap(slot: Int) = onMain {
            val chip = chips().getChildAt(slot * 2)
            val down = SystemClock.uptimeMillis()
            chip.touch(MotionEvent.ACTION_DOWN, pressTime = down)
            chip.touch(MotionEvent.ACTION_UP, pressTime = down)
        }
        val abbreviated = onMain {
            val strip = chips()
            val scroll = strip.parent as SuzakuCandidateScrollView
            val first = strip.getChildAt(0) as TextView
            val second = strip.getChildAt(2) as TextView
            val room = scroll.width - scroll.horizontalFadingEdgeLength
            check(scroll.scrollX == 0 && second.right <= room && unclipped(second) && second.showsWholeLine()) {
                "Correction ends at ${second.right} with $room px available"
            }
            check(first.text.toString().endsWith(seed) && second.text.toString().endsWith(word))
            for ((i, chip) in listOf(first, second).withIndex()) {
                val ranked = captions.getString(R.string.candidate_label_format, i + 1, if (i == 0) seed else word)
                check((chip.contentDescription ?: chip.text).toString() == ranked)
            }
            check(first.width >= first.minWidth && second.width >= second.minWidth)
            first.layout.getEllipsisCount(0) > 0
        }
        captureKeyboard("pinyin-repair")
        if (abbreviated) {
            val keys = bounds(R.id.keyboardRows)
            tap(0)
            await("review complete original spelling") { imeView("fanPreview")?.text?.toString() == seed }
            checkShortReview(keys)
            captureKeyboard("pinyin-repair-review")
            expect(screen.first, seed, 0)
            click("fanCancel")
        }
        key("Backspace")
        expect(screen.first, seed.dropLast(1), 0)
        onMain {
            val first = chips().getChildAt(0) as TextView
            check(first.maxWidth == Int.MAX_VALUE && first.ellipsize == null)
        }
        key("g")
        expect(screen.first, seed, 0)
        tap(1)
        expect(screen.first, word)
        check(imeView("fanArc") == null)
    }
}

internal fun ImeTestSession.aSharedEnglishOpeningRevealsTheEndingBeforeReview() {
    withSmartModel({ _, _ -> error("local input only") }) {
        click("smartPause")
        val seed = "could you send me the"
        val completion = "$seed details"
        type(seed)
        expect(screen.first, seed, 0)
        instrumentation.waitForIdleSync()
        fun strip() = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        val abbreviated = onMain {
            val row = strip()
            val scroll = row.parent as SuzakuCandidateScrollView
            val first = row.getChildAt(0) as TextView
            val second = row.getChildAt(2) as TextView
            val room = scroll.width - scroll.horizontalFadingEdgeLength
            check(SuzakuNativeBridge.nativeCandidateLabel(1) == completion)
            val rect = Rect()
            // A leading ellipsis may replace the shared text. The entire
            // button and all new words must fit before the scroll fade.
            check(scroll.scrollX == 0 && second.right <= room &&
                !second.isLayoutRequested && second.getGlobalVisibleRect(rect) &&
                rect.width() == second.width && rect.height() == second.height) {
                "First local ending extends to ${second.right} in $room px, scroll=${scroll.scrollX} rect=$rect"
            }
            check(first.width >= first.minWidth && second.width >= second.minWidth)
            val ranked = captions.getString(R.string.candidate_label_format, 2, completion)
            check((second.contentDescription ?: second.text).toString() == ranked)
            val line = second.layout
            check(line.lineCount == 1 && line.getLineEnd(0) == second.length())
            check(line.height <= second.height - second.compoundPaddingTop - second.compoundPaddingBottom)
            check(line.getLineWidth(0) <= second.width - second.compoundPaddingLeft - second.compoundPaddingRight)
            val lost = line.getEllipsisCount(0)
            // Android's single-line layout trims a space after a leading
            // ellipsis. Require every added letter in the rendered line.
            val word = completion.removePrefix(seed).trimStart()
            check(line.getEllipsisStart(0) == 0 && second.text.toString().drop(lost).endsWith(word) &&
                line.text.toString().endsWith(word)) {
                "Expected the entire new word after $lost hidden characters out of ${second.length()}"
            }
            if (lost == 0) {
                check(unclipped(second) && second.showsWholeLine())
            } else {
                check(second.ellipsize == android.text.TextUtils.TruncateAt.START && !second.showsWholeLine())
            }
            lost > 0
        }
        captureKeyboard("local-english-ending")
        onMain {
            val chip = strip().getChildAt(2)
            val down = SystemClock.uptimeMillis()
            chip.touch(MotionEvent.ACTION_DOWN, pressTime = down)
            chip.touch(MotionEvent.ACTION_UP, pressTime = down)
        }
        if (abbreviated) {
            await("review the exact completion") { imeView("fanPreview")?.text?.toString() == completion }
            expect(screen.first, seed, 0)
            click("fanApply")
        }
        expect(screen.first, completion)
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.aLongLocalTailKeepsItsOwnPreviewBesideTwoConversions() {
    withSmartModel({ _, _ -> error("local paging only") }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        type("ni")
        expectPage(1)
        turnCandidatePage(forward = true)
        expectPage(2)
        captureKeyboard("long-page-two")
        val sentence = onMain {
            val panel = ownedPanel()
            val strip = panel.findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            checkShortChoicesFit(strip)
            checkCandidateTarget(strip.getChildAt(0))
            val chip = strip.getChildAt(4) as TextView
            val word = SuzakuNativeBridge.nativeCandidateLabel(2)
            check(word.isNotEmpty() && chip.text.toString().endsWith(word))
            val room = scroll.width - scroll.horizontalFadingEdgeLength
            val density = strip.resources.displayMetrics.density
            // At the 320 dp setting this word needs more than a full viewport.
            // Keep the unabridged words first. Do not reduce all three to fit.
            if (room >= 146 * density && chip.paint.measureText(word) > scroll.width) {
                checkCandidateTarget(chip)
                check(chip.right <= room && chip.layout.getEllipsisCount(0) > 0) {
                    "Long tail ends at ${chip.right} / $room, preview must fit beside the two short choices"
                }
            }
            // A wider device may already show the whole word. Clip it for
            // this check only so the same activation must always request review.
            val prior = chip.clipBounds
            try {
                if (chip.showsWholeLine()) chip.clipBounds = Rect(0, 0, chip.width / 2, chip.height)
                check(chip.performClick())
            } finally {
                chip.clipBounds = prior
            }
            word
        }
        expect(screen.first, "ni", 0)
        await("complete sentence preview") { imeView("fanPreview")?.text?.toString() == sentence }
        click("fanCancel")
        expectPage(2)
        turnCandidatePage(forward = false)
        expectPage(1)
        onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val word = strip.getChildAt(4) as TextView
            check(word.maxWidth == Int.MAX_VALUE && word.ellipsize == null &&
                word.layout.getEllipsisCount(0) == 0) { "A short word inherited the long preview on page two" }
        }
        turnCandidatePage(forward = true)
        expectPage(2)
        click("candidateStrip", "你们")
        expect(screen.first, "你们")
    }
}

private fun ImeTestSession.cancelBackspacePress() {
    onMain {
        val key = softButton("Backspace")
        key.touch(MotionEvent.ACTION_DOWN)
        try {
            check(key.isPressed && key.background.isStateful)
        } finally {
            key.touch(MotionEvent.ACTION_CANCEL)
        }
        check(!key.isPressed)
    }
}

internal fun ImeTestSession.pagingAndRotationKeepTheSpellingUntilTheSecondPageChoice() {
    val full = bounds(R.id.imePanel)
    val landscape = landscapeFrom(full)
    click("toolMore")
    expectUnclipped(R.id.toolSettings)
    click("toolMore")
    awaitPanel("original typing layout after closing tools") { it == full }
    click("toolHand")
    awaitPanel("narrowed keyboard at left") { it.left == full.left && it.right < full.right }
    val left = bounds(R.id.imePanel)
    click("inputLanguage")
    expectLanguage("中")
    type("ni")
    expectPage(1)
    turnCandidatePage(forward = true)
    expectPage(2)
    cancelBackspacePress()
    expectPage(2)
    captureKeyboard("portrait-left")
    onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
    swipeFromEdge(forward = false)
    expectPage(1)
    swipeFromEdge(forward = true)
    expectPage(2)
    turnCandidatePage(forward = false)
    expectPage(1)
    turnCandidatePage(forward = true)
    expectPage(2)
    key("Backspace")
    expect(screen.first, "n", 0)
    await("single candidate hides paging controls") {
        !hasPageActions() && imeView("candidatePage") == null && imeView("candidateNext") == null &&
            imeView("candidatePrevious") == null
    }
    key("i")
    expectPage(1)
    turnCandidatePage(forward = true)
    expectPage(2)
    click("toolHand")
    awaitPanel("narrowed keyboard at right") {
        it.right == full.right && it.width() == left.width()
    }
    val (oldPrevious, oldSwipe) = onMain {
        val panel = ownedPanel()
        val scroll = panel.findViewById<SuzakuCandidateScrollView>(R.id.candidateScroll)
        check(scroll.createAccessibilityNodeInfo().actionList.any { it.id == R.id.candidatePrevious })
        scroll to checkNotNull(scroll.onPage)
    }
    val oldPress = onMain {
        val pressed = softButton("x").apply { touch(MotionEvent.ACTION_DOWN) }
        screen.first.addOnLayoutChangeListener { _, _, top, _, bottom, _, _, _, _ ->
            minEditorHeight = minOf(minEditorHeight, bottom - top)
        }
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        pressed
    }
    awaitPanel("compact right-hand keyboard after rotation") {
        it.left > full.left && it.right > full.right && landscape(it) && onMain {
            // Geometry alone says nothing about ownership of the composing
            // span. Send the detached gestures in the same turn as checking
            // that span, before inspecting or waiting for any page number.
            val text = screen.first.text
            if (BaseInputConnection.getComposingSpanStart(text) != 0 ||
                BaseInputConnection.getComposingSpanEnd(text) != 2
            ) return@onMain false
            val pageBeforeDetachedInput = SuzakuNativeBridge.nativeRenderPage()[2]
            check(!oldPress.isPressed && !oldPress.isAttachedToWindow)
            oldPress.touch(MotionEvent.ACTION_UP)
            // Both requests would be legal on page two of the new dock.
            // Neither detached control owns the new presentation.
            check(!oldPrevious.isAttachedToWindow)
            check(!oldPrevious.performAccessibilityAction(R.id.candidatePrevious, null))
            oldSwipe(-1)
            val pageAfterDetachedInput = SuzakuNativeBridge.nativeRenderPage()[2]
            check(pageBeforeDetachedInput == "1" && pageAfterDetachedInput == "1") {
                "Rotation page before/after stale input $pageBeforeDetachedInput/$pageAfterDetachedInput, " +
                    rotationStatus?.invoke()
            }
            check(ownedPanel().findViewById<View>(R.id.auxiliaryDrawers) == null)
            true
        }
    }
    expect(screen.first, "ni", 0)
    captureKeyboard("landscape-right")
    expectPage(2)
    click("dockSwapHand")
    awaitPanel("left-hand keyboard after a single side tap") {
        val swap = visibleBounds(R.id.dockSwapHand) ?: return@awaitPanel false
        it.left == full.left && it.right < swap.left
    }
    expectPage(2)
    click("candidateStrip", "你们")
    expect(screen.first, "你们")
    click("dockFullWidth")
    awaitPanel("full-width landscape keyboard") { it.left == full.left && it.right > full.right }
    onMain {
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
    }
    awaitPanel("original full-width keyboard") { it == full }
    expect(screen.first, "你们")
}

internal fun ImeTestSession.correctionsAndContinuationsRequireAChoiceInThisEditor() {
    type("hlelo")
    expect(screen.first, "hlelo", 0)
    click("candidateStrip", "hello")
    expect(screen.first, "hello")
    key("Space")
    key("w")
    expect(screen.first, "hello w", 6)
    check(onMain { SuzakuNativeBridge.nativeCandidateLabel(1) == "world" }) {
        "Missing contextual word after corrected spelling and Space"
    }
    click("candidateStrip", "world")
    expect(screen.first, "hello world")
    key("Space")
    type("teh")
    key(finishTyping)
    expect(screen.first, "hello world teh")
    key("Space")
    type("hel")
    click("candidateStrip", "hello")
    key("Space")
    focus(screen.second, R.string.candidate_empty)
    key("w")
    expect(screen.second, "w", 0)
    expect(screen.first, "hello world teh hello ")
    click("candidateStrip", "with")
    expect(screen.second, "with")
    expect(screen.first, "hello world teh hello ")
}

internal fun ImeTestSession.scrollingAndTypingKeepsAnUnchangedSentenceWithinReach() {
    type("he")
    expect(screen.first, "he", 0)
    val label = "hello, how are you?"
    fun sentenceOffset(scrollToSentence: Boolean): Int = onMain {
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        val scroll = strip.parent as SuzakuCandidateScrollView
        val chip = (0 until strip.childCount step 2).mapNotNull { slot ->
            val view = strip.getChildAt(slot) as TextView
            val ranked = captions.getString(R.string.candidate_label_format, slot / 2 + 1, label)
            // Narrow keyboards put the rank in the accessible name.
            // Splitting at a space would drop "hello," in that layout.
            view.takeIf {
                it.text.toString() == ranked ||
                    (it.text.toString() == label && it.contentDescription?.toString() == ranked)
            }
        }.single()
        if (scrollToSentence) scroll.scrollTo(chip.left, 0)
        check(scroll.scrollX > 0)
        chip.left - scroll.scrollX
    }
    val offset = sentenceOffset(true)
    key("l")
    expect(screen.first, "hel", 0)
    check(sentenceOffset(false) == offset)
    captureKeyboard("scrolled-sentence")
    click("candidateStrip", label)
    expect(screen.first, label)
}

internal fun ImeTestSession.anOldPressCannotCommitTheNewLabelInTheSameSlot() {
    type("he")
    expect(screen.first, "he", 0)
    captureKeyboard("candidate-touch")
    onMain {
        val numbers = softButton("Show numbers") as TextView
        val space = numbers.width - numbers.layout.getLineWidth(0)
        // The key cap is inset by 3 dp in total. Allow the same amount
        // again for the label, even at the narrowest supported size.
        check(numbers.lineCount == 1 && numbers.layout.getLineEnd(0) == numbers.length() &&
            numbers.layout.getEllipsisCount(0) == 0 &&
            space >= (6 * numbers.resources.displayMetrics.density).toInt()) {
            "Numbers label leaves $space px in a ${numbers.width} px target"
        }
    }
    val time = SystemClock.uptimeMillis()
    fun touch(action: Int) = onMain {
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        val scroll = strip.parent as SuzakuCandidateScrollView
        val chip = strip.getChildAt(2) as TextView
        val x = chip.left + chip.width / 2f - scroll.scrollX
        if (action == MotionEvent.ACTION_DOWN) checkShortChoicesFit(strip)
        check(x > 0 && x < scroll.width) {
            "Second candidate x=$x, bounds=${chip.left}..${chip.right}, " +
                "viewport=${scroll.width}, offset=${scroll.scrollX}"
        }
        val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action, x, scroll.height / 2f, 0)
        try {
            check(scroll.dispatchTouchEvent(event))
            if (action == MotionEvent.ACTION_DOWN) check(chip.isPressed)
        } finally {
            event.recycle()
        }
    }
    touch(MotionEvent.ACTION_DOWN)
    onMain {
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        strip.requestLayout()
        // Type and erase before the deferred strip render. Every visible
        // label survives, but the press from the earlier edit must not.
        for (label in listOf("x", "Backspace")) {
            val button = softButton(label)
            button.touch(MotionEvent.ACTION_DOWN)
            button.touch(MotionEvent.ACTION_UP)
        }
        check(!strip.getChildAt(2).isPressed)
    }
    instrumentation.waitForIdleSync()
    touch(MotionEvent.ACTION_UP)
    instrumentation.waitForIdleSync()
    expect(screen.first, "he", 0)
    touch(MotionEvent.ACTION_DOWN)
    key("l")
    touch(MotionEvent.ACTION_UP)
    instrumentation.waitForIdleSync()
    expect(screen.first, "hel", 0)
    click("candidateStrip", "hello")
    expect(screen.first, "hello")
}

internal fun ImeTestSession.smartChoicesUseTheRailWithoutMovingLocalKeysOrCommittingEarly() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        arrayOf("ok", "$text review the notes.", "$text confirm the agenda.", "$text check the schedule.")
    }) {
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        val button = bounds(R.id.toolPanel)
        val keys = bounds(R.id.keyboardRows)
        type("we can")
        expect(screen.first, "we can", 0)
        await("first English continuation") {
            imeView("smartAction")?.contentDescription?.contains("we can review") == true
        }
        check(calls.last() == "en/we can")
        check(bounds(R.id.toolPanel) == button)
        check(bounds(R.id.keyboardRows) == keys)
        captureKeyboard("smart-ready")
        click("smartAction")
        await("three alternatives") { imeView("fanArc") != null }
        scrub(0, 1, rail = true)
        check(imeView("fanPreview")?.text?.toString() == "we can confirm the agenda.")
        expect(screen.first, "we can", 0)
        captureKeyboard("smart-review")
        click("fanApply")
        expect(screen.first, "we can confirm the agenda.")
        await("ordinary keyboard after acceptance") { imeView("fanArc") == null }
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        val before = calls.size
        type("later")
        SystemClock.sleep(900)
        check(calls.size == before)
        click("smartPause")
        key("s")
        SystemClock.sleep(850)
        check(calls.size == before)
        check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual))
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        key("Backspace")
        click("smartAction")
        await("manual request after resuming") { calls.size == before + 1 }
        check(calls.last() == "en/later")
    }
}

internal fun ImeTestSession.rawPinyinAndMisspellingsReachTheModelWithoutARequiredLocalMatch() {
    val samples = linkedMapOf(
        "yuanzeshangbuxing" to "原则上不行",
        "lilunshangbuxing" to "理论上不行",
        "nihoa" to "你好",
        "mingtianxiauw" to "明天下午",
    )
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        samples[text]?.let { arrayOf("ok", it) } ?: arrayOf("empty")
    }) {
        chooseLanguage("languageChinese")
        var committed = ""
        for ((input, choice) in samples) {
            type(input)
            await("unmodified provider conversion") {
                imeView("smartAction")?.contentDescription?.contains(choice) == true
            }
            check(calls.last() == "zh/$input")
            expect(screen.first, committed + input, committed.length)
            if (committed.isEmpty()) captureKeyboard("smart-reading")
            click("smartAction")
            check(imeView("fanPreview") == null)
            committed += choice
            expect(screen.first, committed)
        }
    }
}

internal fun ImeTestSession.shortAlternativesKeepModelOrderAndOpenTheSelectedWheelSlot() {
    withSmartModel({ _, text ->
        if (text == "shijian") arrayOf("ok", "事件", "时间", "事件", "实践") else arrayOf("empty")
    }) {
        chooseLanguage("languageChinese")
        val keys = bounds(R.id.keyboardRows)
        type("shijian")
        await("three short suggestions") { imeView("smartThird") != null }
        expectUnclipped(R.id.smartText, R.id.smartSecond, R.id.smartThird)
        val ids = listOf(R.id.smartText, R.id.smartSecond, R.id.smartThird)
        onMain {
            for (id in listOf(R.id.smartAction, R.id.smartSecond, R.id.smartThird, R.id.smartPause, R.id.toolPanel)) {
                checkCandidateTarget(ownedPanel().findViewById(id))
            }
        }
        val labels = onMain { ids.map { ownedPanel().findViewById<TextView>(it).text.toString() } }
        check(labels == listOf("事件", "时间", "实践"))
        onMain {
            ids.forEach { check(ownedPanel().findViewById<TextView>(it).showsWholeLine()) }
        }
        check(ids.map(::bounds).zipWithNext().all { (a, b) -> a.right <= b.left })
        check(bounds(R.id.keyboardRows) == keys)
        captureKeyboard("smart-ranked")
        holdChoice("smartSecond")
        await("second choice preselected") { imeView("fanPreview")?.text?.toString() == "时间" }
        expect(screen.first, "shijian", 0)
        click("smartAction")
        await("choices restored") { imeView("smartThird") != null }
        holdChoice("smartThird")
        await("third choice preselected") { imeView("fanPreview")?.text?.toString() == "实践" }
        expect(screen.first, "shijian", 0)
        click("fanApply")
        expect(screen.first, "实践")
        check(imeView("smartThird") == null)
    }
}

internal fun ImeTestSession.oneCandidateLaneKeepsBothThumbsInPlaceAcrossSourceChangesAndMixedReplies() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val spelling = "lilunshangbuxing"
    val short = "理论上不行"
    val long = "理论上不行，但可以试试"
    withSmartModel({ _, text ->
        calls.add(text)
        if (text == spelling) arrayOf("ok", short, long, "理论上不行，实际也不太可行")
        else arrayOf("empty")
    }) {
        chooseLanguage("languageChinese")
        val ids = listOf(R.id.toolPanel, R.id.candidateArea, R.id.smartPause,
            R.id.inputLanguage, R.id.toolAssistant, R.id.keyboardRows)
        fun geometry() = onMain {
            ids.map { id ->
                val view = ownedPanel().findViewById<View>(id)
                val location = IntArray(2)
                view.getLocationOnScreen(location)
                Rect(location[0], location[1], location[0] + view.width, location[1] + view.height)
            }
        }
        val anchor = geometry()
        type(spelling)
        await("one conversion plus a review control") {
            imeView("smartAction")?.contentDescription?.contains(short) == true && imeView("smartCount") != null
        }
        check(imeView("smartSecond") == null && imeView("candidateStrip") == null)
        onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount == 0) }
        expectUnclipped(R.id.smartText, R.id.smartPause, R.id.smartCount)
        // The inset is visual only. Reserve the full line box for
        // larger system fonts or even a two-letter word needs review.
        onMain {
            val label = ownedPanel().findViewById<TextView>(R.id.smartText)
            val action = ownedPanel().findViewById<View>(R.id.smartAction)
            check(label.height == action.height && label.showsWholeLine())
            checkCandidateTarget(action)
        }
        check(geometry() == anchor)
        captureKeyboard("smart-mixed")
        click("smartCount")
        await("full page in the original order") { imeView("fanPreview")?.text?.toString() == short }
        scrub(0, 1, rail = true)
        check(imeView("fanPreview")?.text?.toString() == long)
        click("fanCancel")
        expect(screen.first, spelling, 0)
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        check(SmartRequests.localSelected(context))
        check(imeView("smartAction") == null && imeView("candidateStrip") != null)
        onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount > 0) }
        expectUnclipped(R.id.smartPause)
        check(geometry() == anchor)
        captureKeyboard("smart-local")
        expect(screen.first, spelling, 0)
        click("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(!SmartRequests.localSelected(context))
        check(imeView("candidateStrip") == null && imeView("smartCount") == null)
        onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount == 0) }
        check(geometry() == anchor)
        SystemClock.sleep(850)
        check(calls.toList() == listOf(spelling))
        click("smartAction")
        await("fresh mixed page") { imeView("smartCount") != null }
        click("smartAction")
        expect(screen.first, short)
        check(calls.toList() == listOf(spelling, spelling))
    }
}

internal fun ImeTestSession.switchingToInitialsKeepsTheDraftAndDropsLateModelChoices() {
    // Accessibility can click a partially visible choice. Check the
    // actual order and viewport before tapping, without scrolling.
    fun expectReadings(first: String, second: String) {
        fun geometry() = onMain {
            val strip = activeView(R.id.candidateStrip) as? LinearLayout ?: return@onMain "no strip"
            val scroll = strip.parent as SuzakuCandidateScrollView
            val slots = listOf(first, second).mapIndexed { slot, label ->
                val chip = strip.getChildAt(slot * 2) as? TextView ?: return@mapIndexed "missing"
                val ranked = captions.getString(R.string.candidate_label_format, slot + 1, label)
                val rect = Rect()
                chip.getGlobalVisibleRect(rect)
                "end=${chip.right} size=${chip.width}x${chip.height} visible=${rect.width()}x${rect.height()} " +
                    "body=${chip.layout?.height} padding=${chip.compoundPaddingTop + chip.compoundPaddingBottom} " +
                    "line=${chip.lineCount} clear=${unclipped(chip)} " +
                    "label=${chip.text.toString().substringAfter(' ') == label} " +
                    "rank=${(chip.contentDescription ?: chip.text).toString() == ranked}"
            }
            "width=${scroll.width}, offset=${scroll.scrollX}, fade=${scroll.horizontalFadingEdgeLength}, slots=$slots"
        }
        await("both readings visible in the first two slots", ::geometry) {
            onMain {
                val strip = activeView(R.id.candidateStrip) as? LinearLayout ?: return@onMain false
                listOf(first, second).withIndex().all { (index, label) ->
                    val chip = strip.getChildAt(index * 2) as? TextView ?: return@all false
                    val ranked = captions.getString(R.string.candidate_label_format, index + 1, label)
                    chip.text.toString().substringAfter(' ') == label && unclipped(chip) && chip.showsWholeLine() &&
                        (chip.contentDescription ?: chip.text).toString() == ranked
                }
            }
        }
        onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
    }

    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        release.await(8, TimeUnit.SECONDS)
        returned.countDown()
        arrayOf("ok", "我也在赶")
    }) {
        try {
            chooseLanguage("languageChinese")
            type("wyzg")
            await("one dispatch to the test provider") { calls.isNotEmpty() }
            expect(screen.first, "wyzg", 0)
            val keys = bounds(R.id.keyboardRows)
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            expect(screen.first, "wyzg", 0)
            check(imeView("smartAction") == null && bounds(R.id.keyboardRows) == keys)
            release.countDown()
            check(returned.await(3, TimeUnit.SECONDS))
            instrumentation.waitForIdleSync()
            await("both local readings after model retirement") {
                val strip = imeView("candidateStrip") ?: return@await false
                listOf("我要这个", "无欲则刚").all { text ->
                    strip.findAccessibilityNodeInfosByText(text).any { it.isVisibleToUser }
                }
            }
            captureKeyboard("initials-before")
            expectReadings("我要这个", "无欲则刚")
            captureKeyboard("local-initials")
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            SystemClock.sleep(1_050)
            expect(screen.first, "wyzg", 0)
            check(imeView("candidateStrip") == null && imeView("smartCount") == null)
            check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual))
            click("smartPause")
            click("candidateStrip", "无欲则刚")
            expect(screen.first, "无欲则刚")
            type("mtzj")
            expect(screen.first, "无欲则刚mtzj", 4)
            expectReadings("明天再见", "明天再交")
            captureKeyboard("local-initials-next")
            click("candidateStrip", "明天再交")
            expect(screen.first, "无欲则刚明天再交")
            check(calls.toList() == listOf("zh/wyzg"))
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.shortReadingsWaitForTheFinalLetterAndShareOneTapSelection() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        when (language to text) {
            "zh" to "ni" -> arrayOf("ok", "你")
            "ja" to "hai" -> arrayOf("ok", "はい")
            else -> arrayOf("empty")
        }
    }) {
        chooseLanguage("languageChinese")
        type("ni")
        expect(screen.first, "ni", 0)
        await("single short Chinese conversion") { imeView("smartAction")?.contentDescription?.contains("你") == true }
        click("smartAction")
        expect(screen.first, "你")
        chooseLanguage("languageJapanese")
        type("hai")
        await("single short Japanese conversion") { imeView("smartAction")?.contentDescription?.contains("はい") == true }
        key(finishTyping)
        expect(screen.first, "你はい")
        check(calls.toList() == listOf("zh/ni", "ja/hai"))
    }
}

internal fun ImeTestSession.smartPinyinAndRomajiUseOnlyThisDraftAndReviewBeforeReplacingTheSpelling() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        calls.add("$language/$text")
        when (language to text) {
            "zh" to "mingtianxiawu" ->
                arrayOf("ok", "明天下午我们在图书馆见吧。", "明天下午我们去公园散步吧。", "明天下午我们开个短会吧。")
            "ja" to "ashitaha" ->
                arrayOf("ok", "明日は駅の前で会いましょう。", "明日は午後から出かけます。")
            else -> arrayOf("empty")
        }
    }) {
        chooseLanguage("languageChinese")
        type("mingtianxiawu")
        await("Chinese prediction beside local spelling") {
            imeView("smartAction")?.contentDescription?.contains("图书馆") == true
        }
        expect(screen.first, "mingtianxiawu", 0)
        check(imeView("smartSecond") == null && imeView("smartThird") == null)
        val keyboard = bounds(R.id.keyboardRows)
        captureKeyboard("smart-zh")
        demoPause(900)
        click("smartAction")
        await("three Chinese continuations") { imeView("fanArc") != null }
        slideThroughThreeChoices()
        await("magnified cue spans whole lines and the original preview is replaced") { onMain {
            val ring = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
            val cue = ring.getChildAt(1) as TextView
            cue.scaleX > 1.14f && cue.layout != null &&
                (0 until cue.lineCount).any { cue.layout.getLineBottom(it) == cue.height } &&
                ownedPanel().findViewById<TextView>(R.id.smartText).text == captions.getString(R.string.smart_slide)
        } }
        check(bounds(R.id.keyboardRows) == keyboard)
        expect(screen.first, "mingtianxiawu", 0)
        check(imeView("fanPreview")?.text?.toString() == "明天下午我们去公园散步吧。")
        captureKeyboard("smart-zh-review")
        click("fanApply")
        expect(screen.first, "明天下午我们去公园散步吧。")
        demoPause(1_300)

        chooseLanguage("languageJapanese")
        type("ashitaha")
        await("Japanese prediction excludes the earlier Chinese text") {
            imeView("smartAction")?.contentDescription?.contains("駅") == true
        }
        check(calls.last() == "ja/ashitaha" && calls.all { it.all { c -> c.code < 128 } })
        click("smartAction")
        await("Japanese smart review") { imeView("fanArc") != null }
        scrub(0, 1, rail = true)
        check(imeView("fanPreview")?.text?.toString() == "明日は午後から出かけます。")
        await("magnified Japanese continuation") { onMain {
            ownedPanel().findViewById<ViewGroup>(R.id.fanArc).getChildAt(1).scaleX > 1.14f
        } }
        captureKeyboard("smart-ja-review")
        click("fanCancel")
        expect(screen.first, "明天下午我们去公园散步吧。ashitaha", "明天下午我们去公园散步吧。".length)
        click("smartAction")
        await("reopened review") { imeView("fanArc") != null }
        val oldUse = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
        AssistantAccess.smart(context).disable()
        await("closed on revocation") { imeView("smartAction") == null && imeView("fanArc") == null }
        onMain { oldUse.performClick() }
        expect(screen.first, "明天下午我们去公园散步吧。ashitaha", "明天下午我们去公园散步吧。".length)
    }
}

private fun ImeTestSession.slideThroughThreeChoices() {
    val arc = onMain { ownedPanel().findViewById<ViewGroup>(R.id.fanArc) }
    demoPause(700)
    val start = SystemClock.uptimeMillis()
    val order = mutableListOf<Int>()
    val positions = (0..32).toList() + (31 downTo 16).toList()
    positions.forEachIndexed { step, position ->
        onMain {
            val cx = arc.width / 2f
            val cy = arc.height - 3 * arc.resources.displayMetrics.density
            val top = arc.getChildAt(1)
            val radius = (cy - top.y - top.height / 2f) * 0.71f
            val angle = kotlin.math.PI * (0.5 + position / 16.0) / 3
            val action = when (step) {
                0 -> MotionEvent.ACTION_DOWN
                positions.lastIndex -> MotionEvent.ACTION_UP
                else -> MotionEvent.ACTION_MOVE
            }
            val event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action,
                cx - radius * kotlin.math.cos(angle).toFloat(), cy - radius * kotlin.math.sin(angle).toFloat(), 0)
            try {
                check(arc.dispatchTouchEvent(event))
            } finally {
                event.recycle()
            }
            val selected = (0..2).single { arc.getChildAt(it).isSelected }
            if (order.lastOrNull() != selected) order.add(selected)
        }
        demoPause(if (position == 32) 700 else 46)
    }
    check(order == listOf(0, 1, 2, 1))
    demoPause(950)
}
