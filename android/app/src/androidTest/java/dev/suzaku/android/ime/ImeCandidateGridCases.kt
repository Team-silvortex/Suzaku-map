package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.os.SystemClock
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.TextView

internal fun ImeTestSession.expandCandidates(pull: Boolean = true): Rect {
    await("expandable suggestions") {
        onMain { (activeView(R.id.candidateArea) as? SuzakuCandidateViewport)?.onPull != null }
    }
    val menu = !pull && onMain { activeView(R.id.candidateExpand) == null }
    val before = bounds(R.id.imePanel)
    val letters = bounds(R.id.keyboardDrawer)
    val header = bounds(R.id.toolAssistant)
    val control = bounds(R.id.toolPanel)
    val switch = visibleBounds(R.id.smartPause)
    val inPlace = menu && onMain {
        val dock = ownedPanel().parent as SuzakuKeyboardDock
        dock.geometry.foldTools && activeView(R.id.toolBar) == null
    }
    if (menu) showTool(R.id.candidateExpandMore)
    val original = bounds(R.id.imePanel)
    val keys = checkNotNull(visibleBounds(R.id.keyboardDrawer))
    if (inPlace) {
        check(original == before && letters == keys && bounds(R.id.toolAssistant) == header) {
            "Tools shifted the keyboard: panel=$before to $original, keys=$letters to $keys"
        }
        check(imeView("candidateArea") == null && imeView("toolMore")?.isSelected == true)
        check(bounds(R.id.toolPanel) == control && imeView("toolPanel")?.isClickable == true)
        if (switch != null && onMain { !(ownedPanel().parent as SuzakuKeyboardDock).geometry.handInTools }) {
            check(bounds(R.id.smartPause) == switch && imeView("smartPause")?.isClickable == true)
        }
    }
    val spelling = imeView("composePreview")?.text
    if (pull) {
        onMain {
            val bar = checkNotNull(activeView(R.id.candidateArea))
            val dock = ownedPanel().parent as SuzakuKeyboardDock
            val area = Rect().also {
                bar.getDrawingRect(it)
                dock.offsetDescendantRectToMyCoords(bar, it)
            }
            val t = SystemClock.uptimeMillis()
            fun drag(action: Int, y: Float, elapsed: Long) {
                val event = MotionEvent.obtain(t, t + elapsed, action,
                    area.left + area.width() / 5f, area.top + y * area.height(), 0)
                try {
                    check(dock.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
            }
            drag(MotionEvent.ACTION_DOWN, 0.4f, 0)
            drag(MotionEvent.ACTION_MOVE, 1.2f, 65)
            drag(MotionEvent.ACTION_UP, 1.6f, 110)
        }
    } else {
        onMain {
            checkCandidateTarget(checkNotNull(activeView(if (menu) R.id.candidateExpandMore else R.id.candidateExpand)))
        }
        click(if (menu) "candidateExpandMore" else "candidateExpand")
    }
    await("multiline choices in place of keys") {
        onMain { activeView(R.id.candidateGrid) != null && activeView(R.id.keyboardRows) == null } &&
            imeView("candidateReturn") != null
    }
    val board = checkNotNull(visibleBounds(R.id.candidateGrid))
    check(board == keys) { "Candidate board $board did not fill $keys" }
    check(bounds(R.id.imePanel) == original)
    if (inPlace) {
        check(bounds(R.id.toolAssistant) == header)
        check(bounds(R.id.toolPanel) == control)
        if (switch != null) check(bounds(R.id.smartPause) == switch)
        check(imeView("toolMore")?.isSelected == false && imeView("toolBar") == null)
    }
    check(spelling != null && imeView("composePreview")?.text?.toString() == spelling.toString())
    return original
}

internal fun ImeTestSession.gridWord(label: String): TextView {
    val view = onMain {
        gridWords().single { it.text.toString() == label }.apply {
            requestRectangleOnScreen(Rect(0, 0, width, height), true)
        }
    }
    instrumentation.waitForIdleSync()
    onMain { checkCandidateTarget(view) }
    return view
}

internal fun ImeTestSession.chooseGridWord(label: String) {
    val word = gridWord(label)
    onMain {
        val pane = activeView(R.id.candidateGrid) as ViewGroup
        if (label.length <= 8) check(word.showsWholeLine()) {
            val visible = Rect().also { word.getLocalVisibleRect(it) }
            "Short choice clipped: visible=$visible, size=${word.width}x${word.height}, " +
                "font=${word.textSize}, lines=${word.lineCount}, textHeight=${word.layout.height}, " +
                "ink=${word.layout.getLineWidth(0)}, padding=${word.compoundPaddingLeft + word.compoundPaddingRight}, " +
                "scroll=${pane.scrollY}, request=${word.isLayoutRequested}"
        }
        val rect = Rect(0, 0, word.width, word.height)
        pane.offsetDescendantRectToMyCoords(word, rect)
        val now = SystemClock.uptimeMillis()
        for (action in listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP)) {
            val event = MotionEvent.obtain(now, now, action, rect.exactCenterX(), rect.exactCenterY() - pane.scrollY, 0)
            try {
                check(pane.dispatchTouchEvent(event))
            } finally {
                event.recycle()
            }
        }
    }
    instrumentation.waitForIdleSync()
    await("choice left the grid") { onMain { activeView(R.id.candidateGrid) == null } }
}

internal fun ImeTestSession.candidateGridKeepsShortPullsInertAndAllowsADeliberateSlowDrag() {
    chooseLanguage("languageChinese")
    type("ni")
    expectPage(1)
    val original = bounds(R.id.imePanel)
    fun pull(distance: Float, end: Int) = onMain {
        val dock = ownedPanel().parent as SuzakuKeyboardDock
        val first = ownedPanel().findViewById<ViewGroup>(R.id.candidateStrip).getChildAt(0)
        val rect = Rect().also {
            first.getDrawingRect(it)
            dock.offsetDescendantRectToMyCoords(first, it)
        }
        val time = SystemClock.uptimeMillis()
        val density = dock.resources.displayMetrics.density
        fun send(action: Int, dp: Float, elapsed: Long) {
            val event = MotionEvent.obtain(time, time + elapsed, action, rect.exactCenterX(),
                rect.exactCenterY() + dp * density, 0)
            try {
                check(dock.dispatchTouchEvent(event))
            } finally {
                event.recycle()
            }
        }
        send(MotionEvent.ACTION_DOWN, 0f, 0)
        check(first.isPressed)
        send(MotionEvent.ACTION_MOVE, 16f, 70)
        check(!first.isPressed)
        send(MotionEvent.ACTION_MOVE, distance, 130)
        send(end, distance, android.view.ViewConfiguration.getLongPressTimeout() + 100L)
    }
    pull(16f, MotionEvent.ACTION_UP)
    expectPage(1)
    pull(52f, MotionEvent.ACTION_CANCEL)
    expectPage(1)
    pull(52f, MotionEvent.ACTION_UP)
    bounds(R.id.candidateGrid)
    check(bounds(R.id.imePanel) == original)
    expect(screen.first, "ni", 0)
    click("candidateReturn")
    expectPage(1)
    await("expand suggestions without a gesture") {
        imeView("candidateArea")?.performAction(android.view.accessibility.AccessibilityNodeInfo.ACTION_EXPAND) == true
    }
    bounds(R.id.candidateGrid)
    check(bounds(R.id.imePanel) == original)
    expect(screen.first, "ni", 0)
    click("candidateReturn")
    expectPage(1)
}

internal fun ImeTestSession.candidateGridSpansBothPagesAndKeepsTheKeyboardStill() {
    chooseLanguage("languageChinese")
    type("ni")
    expectPage(1)
    if (onMain {
        (ownedPanel().parent as SuzakuKeyboardDock).geometry.foldTools && activeView(R.id.candidateExpand) == null
    }) {
        val panel = bounds(R.id.imePanel)
        showTool(R.id.candidateExpandMore)
        check(imeView("candidateArea") == null && bounds(R.id.imePanel) == panel)
        key("h")
        expect(screen.first, "nih", 0)
        await("typing restores the candidate strip") {
            imeView("toolBar") == null && imeView("candidateArea") != null
        }
        check(bounds(R.id.imePanel) == panel)
        key("Backspace")
        expect(screen.first, "ni", 0)
        expectPage(1)
    }
    val original = expandCandidates()
    val words = onMain { gridWords() }
    check(words.size > 6 && words.map { it.parent }.distinct().size > 1)
    check(words[6].text.toString() == "你们")
    expectUnclipped(R.id.candidateReturn)
    captureKeyboard("local-grid")
    onMain {
        val back = activeView(R.id.candidateReturn) as TextView
        checkCandidateTarget(back)
        check(back.textSize <= words.first().textSize && back.textSize * 2 <= back.height + 1)
        val board = activeView(R.id.candidateGrid) as ViewGroup
        if (board.getChildAt(0).height > board.height) {
            val t = SystemClock.uptimeMillis()
            fun scroll(action: Int, y: Float, elapsed: Long) {
                val event = MotionEvent.obtain(t, t + elapsed, action,
                    board.width * 0.4f, board.height * y, 0)
                try {
                    check(board.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
            }
            scroll(MotionEvent.ACTION_DOWN, 0.8f, 0)
            scroll(MotionEvent.ACTION_MOVE, 0.5f, 65)
            scroll(MotionEvent.ACTION_MOVE, 0.25f, 125)
            scroll(MotionEvent.ACTION_UP, 0.25f, 175)
            check(board.scrollY > 0) { "The extra rows cannot be reached by touch" }
        }
    }
    expect(screen.first, "ni", 0)
    click("candidateReturn")
    expectPage(1)
    expect(screen.first, "ni", 0)
    check(bounds(R.id.imePanel) == original)
    turnCandidatePage(forward = true)
    expectPage(2)
    expandCandidates()
    instrumentation.sendKeyDownUpSync(KeyEvent.KEYCODE_BACK)
    expectPage(2)
    expect(screen.first, "ni", 0)
    expandCandidates()
    chooseGridWord("你")
    check(imeView("fanPreview") == null) { "Short choice entered review" }
    expect(screen.first, "你")
    check(bounds(R.id.imePanel) == original)
    focus(screen.second, R.string.candidate_empty)
    type("ni")
    expectPage(1, screen.second)
    expandCandidates(pull = false)
    chooseGridWord("你们")
    expect(screen.second, "你们")
    check(imeView("keyboardRows") != null)
}

internal fun ImeTestSession.candidateGridKeepsThePinyinRemainderAndUndo() {
    chooseLanguage("languageChinese")
    type("mingtianxiawuqu")
    expect(screen.first, "mingtianxiawuqu", 0)
    val original = expandCandidates()
    check(onMain { gridWords().take(3).map { it.text.toString() } } == listOf("明天下午去", "明天", "明天下午"))
    captureKeyboard("local-grid-steps")
    onMain {
        val preview = activeView(R.id.composePreview) as TextView
        check(unclipped(preview)) {
            val paint = android.text.TextPaint(preview.paint).apply { textSize = preview.autoSizeMinTextSize.toFloat() }
            val width = preview.width - preview.compoundPaddingLeft - preview.compoundPaddingRight
            val split = paint.breakText(preview.text, 0, preview.length(), true, width.toFloat(), null)
            "Clipped spelling: room=$width, lines=${preview.lineCount}/${preview.maxLines}, min=${paint.textSize}, " +
                "split=$split/${preview.length()}, tail=${paint.measureText(preview.text, split, preview.length())}"
        }
    }
    expectUnclipped(R.id.composePreview, R.id.candidateReturn)
    chooseGridWord("明天")
    expect(screen.first, "明天xiawuqu", 0)
    check(bounds(R.id.imePanel) == original)
    key("Backspace")
    expect(screen.first, "mingtianxiawuqu", 0)
    expandCandidates()
    chooseGridWord("明天下午")
    expect(screen.first, "明天下午qu", 0)
    key("Backspace")
    expect(screen.first, "mingtianxiawuqu", 0)
}

// A tap on a tile and a scroll through it share the same down event.
// Deliver the same positions individually or in one Android motion batch.
private fun ViewGroup.verticalStroke(
    x: Float, origin: Float, moves: List<Float>, merged: Boolean,
    down: Long = SystemClock.uptimeMillis(), afterDown: () -> Unit = {},
): Int {
    fun send(action: Int, ms: Long, y: Float, batch: List<Float> = emptyList()) {
        val event = MotionEvent.obtain(down, down + ms, action, x, y, 0)
        try {
            batch.forEachIndexed { i, point -> event.addBatch(down + ms * (i + 2), x, point, 1f, 1f, 0) }
            check(event.historySize == batch.size)
            check(dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }
    send(MotionEvent.ACTION_DOWN, 0, origin)
    afterDown()
    if (merged) send(MotionEvent.ACTION_MOVE, 4, moves.first(), moves.drop(1))
    else moves.forEachIndexed { i, y -> send(MotionEvent.ACTION_MOVE, 4L * (i + 1), y) }
    val atRest = scrollY
    // Keep the finger still before lifting. Fling must not rescue a lost drag.
    send(MotionEvent.ACTION_MOVE, 145, moves.last())
    send(MotionEvent.ACTION_UP, 150, moves.last())
    return atRest
}

private fun ImeTestSession.browseScrollableWords(browse: (ViewGroup) -> Unit) {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你", "你好，周五下午我们在图书馆旁边的小店见面吧。",
            "你们出发前可以给我打个电话，我会在门口等你们。")
    }) {
        type("ni")
        await("the first conversion before browsing") { imeView("smartText")?.text?.toString() == "你" }
        val original = expandCandidates()
        browse(onMain { activeView(R.id.candidateGrid) as ViewGroup })
        check(bounds(R.id.imePanel) == original && imeView("fanPreview") == null)
        expect(screen.first, "你")
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.candidateGridKeepsAMergedUpstrokeAndItsReturnOffTheWords() =
    browseScrollableWords { board ->
        fun swipe(up: Boolean) = onMain {
            val prior = board.scrollY
            check(board.canScrollVertically(if (up) 1 else -1)) { "No more rows at y=$prior" }
            // Always begin on a real tile. A press in a gutter goes straight
            // to the list and does not exercise child-to-parent interception.
            val box = gridWords().mapNotNull { word ->
                val bounds = Rect()
                if (!word.getLocalVisibleRect(bounds)) return@mapNotNull null
                board.offsetDescendantRectToMyCoords(word, bounds)
                bounds.offset(0, -prior)
                bounds.takeIf { it.height() > 10 }
            }.maxBy { if (up) it.centerY() else -it.centerY() }
            val x = box.exactCenterX()
            val y = box.exactCenterY()
            val dy = board.height * if (up) -.44f else .44f
            check(y + dy in 0f..board.height.toFloat())
            val atRest = board.verticalStroke(x, y, (1..5).map { y + dy * it / 5f }, merged = true)
            check(if (up) atRest > prior else atRest < prior) {
                "Merged swipe up=$up on $box left y=$prior at $atRest after travelling $dy"
            }
            check(board.scrollY == atRest && activeView(R.id.candidateGrid) === board)
        }
        swipe(true)
        swipe(false)
        expect(screen.first, "ni", 0)
        check(imeView("fanPreview") == null)
        chooseGridWord("你")
    }

// One real tile, two independent presses. The first drag returns to the
// start of the list. Deliver the new tap with a fresh, later timestamp
// before the next drawing frame can change whether the touch is accepted.
internal fun ImeTestSession.candidateGridTakesANewTapAtTheTopAfterDraggingBack() =
    browseScrollableWords { board ->
        val word = gridWord("你")
        onMain {
            val box = Rect(0, 0, word.width, word.height)
            board.offsetDescendantRectToMyCoords(word, box)
            val slop = android.view.ViewConfiguration.get(board.context).scaledTouchSlop
            val x = box.exactCenterX()
            val y = box.exactCenterY()
            check(board.canScrollVertically(1) && board.scrollY == 0)
            check(word.showsWholeLine() && (slop + 3) * 2 < box.height())
            val now = SystemClock.uptimeMillis()
            board.verticalStroke(x, y, listOf(y - slop - 3, y), merged = false, down = now - 330) {
                check(word.isPressed)
            }
            check(board.scrollY == 0 && activeView(R.id.candidateGrid) === board && !word.isPressed)
            check(screen.first.text.toString() == "ni" && word.showsWholeLine())
            board.verticalStroke(x, y, listOf(y - slop + 1, y), merged = true, down = now - 150) {
                check(word.isPressed) { "Touch at the start of the stationary list never reached its visible word" }
            }
        }
    }

// A fling is different from a stationary edge. The first touch belongs
// to stopping the moving list. A later choice still needs a separate tap.
internal fun ImeTestSession.candidateGridStopsAnActiveFlingBeforeChoosing() =
    browseScrollableWords { board ->
        val word = gridWord("你")
        onMain {
            val box = Rect(0, 0, word.width, word.height)
            board.offsetDescendantRectToMyCoords(word, box)
            check(board.canScrollVertically(1) && board.scrollY == 0 && word.showsWholeLine())
            val x = box.exactCenterX()
            val y = box.exactCenterY()
            (board as android.widget.ScrollView).fling(board.height * 4)
            board.verticalStroke(x, y, listOf(y), merged = false) {
                check(!word.isPressed) { "An active fling armed the word under the stopping finger" }
            }
            check(board.isAttachedToWindow && activeView(R.id.candidateGrid) === board)
        }
        instrumentation.waitForIdleSync()
        expect(screen.first, "ni", 0)
        check(imeView("fanPreview") == null)
        chooseGridWord("你")
    }

internal fun ImeTestSession.candidateGridFoldedBackStrokeNeverChoosesATile() =
    browseScrollableWords { board ->
        val word = gridWord("你")
        val slop = android.view.ViewConfiguration.get(board.context).scaledTouchSlop
        val observed = StringBuilder()
        fun turn(distance: Int, batched: Boolean) {
            onMain {
                check(board.canScrollVertically(1))
                val bounds = Rect(0, 0, word.width, word.height)
                board.offsetDescendantRectToMyCoords(word, bounds)
                check(word.showsWholeLine() && distance * 2 < bounds.height())
                val x = bounds.exactCenterX()
                val y = bounds.exactCenterY() - board.scrollY
                val first = board.scrollY
                val resting = board.verticalStroke(x, y, listOf(y - distance, y), merged = batched) {
                    observed.append(if (word.isPressed) "press " else "free ")
                }
                observed.append("$first/$resting/${board.scrollY} ")
                if (distance > slop) {
                    check(activeView(R.id.candidateGrid) === board && !word.isPressed) {
                        "A reversed scroll chose the original word (merged=$batched)"
                    }
                }
            }
            instrumentation.waitForIdleSync()
            if (distance > slop) {
                expect(screen.first, "ni", 0)
                check(imeView("fanPreview") == null)
            }
        }
        turn(slop + 3, batched = false)
        turn(slop + 3, batched = true)
        // A smaller tremor in the same tile is still a tap.
        turn(slop - 1, batched = true)
        onMain {
            check(!board.isAttachedToWindow && activeView(R.id.fanPreview) == null) {
                "Touch slop=$slop, y=$observed, now=${board.scrollY}, " +
                    "active=${activeView(R.id.candidateGrid) === board}, fan=${activeView(R.id.fanPreview) != null}"
            }
        }
    }

internal fun ImeTestSession.candidateGridUsesTheSameModelAnswerAndDisarmsHeldTiles() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "明天下午去", "明天下午取", "明天去吧")
    }) {
        chooseLanguage("languageChinese")
        type("mingtianxiawuqu")
        expect(screen.first, "mingtianxiawuqu", 0)
        val original = expandCandidates()
        val words = onMain { gridWords().map { it.text.toString() } }
        check(words == listOf("明天下午去", "明天", "明天下午", "明天下午取", "明天去吧"))
        captureKeyboard("smart-grid")
        chooseGridWord("明天")
        expect(screen.first, "明天xiawuqu", 0)
        key("Backspace")
        expect(screen.first, "mingtianxiawuqu", 0)
        expandCandidates()
        val held = gridWord("明天下午去")
        onMain { held.touch(MotionEvent.ACTION_DOWN) }
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        await("old grid removed") { onMain { !held.isAttachedToWindow } }
        expandCandidates()
        onMain { held.touch(MotionEvent.ACTION_UP) }
        expect(screen.first, "mingtianxiawuqu", 0)
        val other = gridWord("明天下午去")
        onMain { other.touch(MotionEvent.ACTION_DOWN) }
        focus(screen.second, R.string.candidate_empty)
        onMain { other.touch(MotionEvent.ACTION_UP) }
        instrumentation.waitForIdleSync()
        expect(screen.second, "")
        check(bounds(R.id.imePanel) == original)
        check(calls.get() == 1)
    }
}

// A view can expose the complete text to the test or screen reader while
// clipping the bottom of its last line. Bring the tile into view first.
private fun ImeTestSession.expectGridCaption(label: String, allowEllipsis: Boolean = false) {
    val tile = gridWord(label)
    onMain {
        val layout = checkNotNull(tile.layout)
        val last = layout.lineCount - 1
        val origin = tile.totalPaddingTop - tile.scrollY
        val top = origin + layout.getLineTop(0)
        val bottom = origin + layout.getLineBottom(last)
        val validEnd = if (layout.getEllipsisCount(last) == 0) unclipped(tile)
            else allowEllipsis && last == 1 && layout.getEllipsisStart(last) > 0
        check(last in 0..1 && validEnd && top >= tile.compoundPaddingTop &&
            bottom <= tile.height - tile.compoundPaddingBottom) {
            "Grid caption lines=${layout.lineCount}, range=$top..$bottom, tile=${tile.width}x${tile.height}, " +
                "lineHeight=${tile.lineHeight}, ellipsis=${layout.getEllipsisCount(last)}"
        }
    }
}

internal fun ImeTestSession.candidateGridReviewsTheSelectedLongAnswerBeforeWriting() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    val answer = "we can confirm the agenda."
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "we can review the notes.", answer, "we can check the schedule.")
    }) {
        type("we can")
        expect(screen.first, "we can", 0)
        expandCandidates()
        captureKeyboard("smart-grid-long")
        expectGridCaption(answer)
        chooseGridWord(answer)
        await("reviewed the second full choice") { imeView("fanPreview")?.text?.toString() == answer }
        expect(screen.first, "we can", 0)
        click("fanApply")
        expect(screen.first, answer)
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.candidateGridRetiresOnRotationAndReopensBesideTheHandRail() {
    val full = bounds(R.id.imePanel)
    val landscape = landscapeFrom(full)
    chooseLanguage("languageChinese")
    click("toolHand")
    awaitPanel("one-handed layout") { it.left == full.left && it.right < full.right }
    type("ni")
    expectPage(1)
    expandCandidates()
    val word = gridWord("你")
    onMain {
        word.touch(MotionEvent.ACTION_DOWN)
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
    }
    awaitPanel("landscape letter keys after retiring the grid", landscape)
    expectPage(1)
    onMain {
        check(!word.isAttachedToWindow && !word.isPressed) {
            "Retired word attached=${word.isAttachedToWindow}, pressed=${word.isPressed}"
        }
        word.touch(MotionEvent.ACTION_UP)
    }
    expect(screen.first, "ni", 0)
    val hand = bounds(R.id.imePanel)
    val rail = bounds(R.id.dockFullWidth)
    check(expandCandidates(pull = false) == hand)
    check(bounds(R.id.dockFullWidth) == rail && rail.left > hand.right)
    captureKeyboard("landscape-grid")
    chooseGridWord("你们")
    expect(screen.first, "你们")
    click("dockFullWidth")
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
    awaitPanel("full keyboard after returning to portrait") { it == full }
    expect(screen.first, "你们")
}

internal fun ImeTestSession.candidateGridKeepsJapaneseRankAndScrollIsNotAChoice() {
    val requests = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ language, text ->
        requests.add("$language/$text")
        arrayOf("ok", "明日", "あした", "明日の予定を確認します。")
    }) {
        chooseLanguage("languageJapanese")
        type("ashita")
        expect(screen.first, "ashita", 0)
        val original = expandCandidates()
        check(onMain { gridWords().map { it.text.toString() } } == listOf("明日", "あした", "明日の予定を確認します。"))
        captureKeyboard("smart-grid-ja")
        onMain {
            val pane = checkNotNull(activeView(R.id.candidateGrid))
            val now = SystemClock.uptimeMillis()
            fun drag(action: Int, y: Float, interval: Long) {
                val event = MotionEvent.obtain(now, now + interval, action, pane.width / 5f, y, 0)
                try {
                    check(pane.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
            }
            drag(MotionEvent.ACTION_DOWN, pane.height * 0.1f, 0)
            drag(MotionEvent.ACTION_MOVE, pane.height * 0.6f, 55)
            drag(MotionEvent.ACTION_UP, pane.height * 0.8f, 100)
        }
        instrumentation.waitForIdleSync()
        expect(screen.first, "ashita", 0)
        check(bounds(R.id.imePanel) == original)
        expectGridCaption("明日の予定を確認します。")
        chooseGridWord("あした")
        expect(screen.first, "あした")
        check(requests.toList() == listOf("ja/ashita"))
    }
}

internal fun ImeTestSession.candidateGridReviewsAMixedSentenceBeyondTwoLines() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    val answer = "你好，周五下午三点我们在 B 馆门口见。记得带上 ID 和上次一起挑的两本书，" +
        "如果下雨，就直接到二楼的咖啡厅等吧。"
    withHybrid({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你", answer)
    }) {
        type("ni")
        await("the first conversion before reading") { imeView("smartText")?.text?.toString() == "你" }
        val spelling = checkNotNull(imeView("composePreview")?.text).toString()
        check(spelling == "ni")
        expect(screen.first, spelling, 0)
        val original = expandCandidates()
        expectGridCaption(answer, allowEllipsis = true)
        check(bounds(R.id.imePanel) == original)
        captureKeyboard("hybrid-grid-wrap")
        chooseGridWord(answer)
        await("the whole answer in review") { imeView("fanPreview")?.text?.toString() == answer }
        expect(screen.first, spelling, 0)
        click("fanCancel")
        await("original reading after leaving the long answer") {
            imeView("fanPreview") == null && imeView("composePreview")?.text?.toString() == spelling
        }
        expect(screen.first, spelling, 0)
        check(calls.get() == 1)
    }
}
