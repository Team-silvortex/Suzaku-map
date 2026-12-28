package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.graphics.Rect
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View

internal fun ImeTestSession.draggingBothWaysKeepsTheFoldedButtonAtItsAccessibleLocation() {
    type("hi")
    expect(screen.first, "hi", 0)
    val button = onMain { (ownedPanel().parent as View).findViewById<View>(R.id.compactBubbleButton) }
    holdChoice("toolCollapse")
    val id = R.id.compactBubbleButton
    var start = bounds(id)
    repeat(8) { index ->
        val direction = if (index % 2 == 0) -1 else 1
        onMain {
            val time = SystemClock.uptimeMillis()
            fun move(action: Int, distance: Int) {
                val x = button.width * 0.5f + direction * distance
                val y = button.height * 0.5f + direction * distance
                val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action, x, y, 0)
                try { check(button.dispatchTouchEvent(event)) } finally { event.recycle() }
            }
            move(MotionEvent.ACTION_DOWN, 0)
            move(MotionEvent.ACTION_MOVE, 80)
            move(MotionEvent.ACTION_UP, 144)
        }
        var actual: Rect? = null
        var accessible: Rect? = null
        await("bubble and accessible action move together", {
            "move=$index, start=$start, actual=$actual, accessible=$accessible, " +
                "focused=" + onMain { screen.currentFocus === screen.first }
        }) {
            val next = visibleBounds(id) ?: return@await false
            actual = next
            if ((next.left - start.left) * direction < 64 || (next.top - start.top) * direction < 64) {
                return@await false
            }
            accessible = imeView("compactBubbleButton")?.let { node -> Rect().also(node::getBoundsInScreen) }
            accessible == next && imeView("keyboardRows") == null
        }
        start = checkNotNull(actual)
        expect(screen.first, "hi", 0)
    }
    click("compactBubbleButton")
    await("original keyboard after moving the bubble") { imeView("keyboardRows") != null }
    key("Backspace")
    expect(screen.first, "h", 0)
}

internal fun ImeTestSession.changingFieldsWhileFoldedOpensAFreshKeyboard() {
    type("hi")
    expect(screen.first, "hi", 0)
    holdChoice("toolCollapse")
    await("folded before field switch") {
        imeView("compactBubbleButton") != null && imeView("keyboardRows") == null
    }
    focus(screen.second, R.string.candidate_empty)
    await("new editor opens expanded") {
        imeView("compactBubbleButton") == null && imeView("keyboardRows") != null
    }
    expect(screen.second, "")
    key("b")
    expect(screen.second, "b", 0)
    check(onMain { screen.first.text.toString() == "hi" })
}

internal fun ImeTestSession.foldingHandsTheLayoutToTheBubbleBeforeItsFirstFrame() {
    type("ni")
    expect(screen.first, "ni", 0)
    val panel = onMain { ownedPanel() }
    val shell = onMain { (panel.parent as View).findViewById<View>(R.id.compactBubbleShell) }
    // Check during the click. Waiting for idle would miss a jump at the end of the fade.
    onMain {
        check(panel.findViewById<View>(R.id.toolCollapse).performLongClick())
        check(panel.visibility == View.GONE && shell.visibility == View.VISIBLE)
    }
    await("folded before reopening") { imeView("compactBubbleButton") != null }
    onMain {
        check(shell.findViewById<View>(R.id.compactBubbleButton).performClick())
        check(shell.visibility == View.GONE && panel.visibility == View.VISIBLE)
    }
    await("keyboard restored after folding") { imeView("keyboardRows") != null }
    expect(screen.first, "ni", 0)
    key("Backspace")
    expect(screen.first, "n", 0)
}

internal fun ImeTestSession.collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft() {
    type("hi")
    expect(screen.first, "hi", 0)
    val button = onMain { (ownedPanel().parent as View).findViewById<View>(R.id.compactBubbleButton) }
    holdChoice("toolCollapse")
    await("ready for a two-dimensional drag") {
        onMain { button.isShown && !button.isLayoutRequested && activePanel() == null }
    }
    val origin = bounds(R.id.compactBubbleButton)
    onMain {
        fun touch(action: Int, x: Float, y: Float) {
            val time = SystemClock.uptimeMillis()
            val event = MotionEvent.obtain(time, time, action, x, y, 0)
            try { check(button.dispatchTouchEvent(event)) } finally { event.recycle() }
        }
        touch(MotionEvent.ACTION_DOWN, 30f, 30f)
        touch(MotionEvent.ACTION_MOVE, -210f, -245f)
        touch(MotionEvent.ACTION_UP, -240f, -270f)
    }
    await("dropped bubble, keyboard still folded") {
        val drop = visibleBounds(R.id.compactBubbleButton) ?: return@await false
        drop.left < origin.left - 100 && drop.top < origin.top - 100 && imeView("keyboardRows") == null
    }
    val dropped = bounds(R.id.compactBubbleButton)
    expect(screen.first, "hi", 0)
    click("compactBubbleButton")
    await("tap after the drag restores keyboard") { imeView("keyboardRows") != null }
    expect(screen.first, "hi", 0)
    holdChoice("toolCollapse")
    await("second collapse remembers the last position") {
        visibleBounds(R.id.compactBubbleButton) == dropped && imeView("compactBubbleButton") != null
    }
    click("compactBubbleButton")
    key("Backspace")
    expect(screen.first, "h", 0)
    holdChoice("toolCollapse")
    await("folded before landscape") { imeView("compactBubbleButton") != null }
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
    await("a single folded keyboard in landscape") {
        onMain { !button.isAttachedToWindow &&
            screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE } &&
            imeView("compactBubbleButton") != null && imeView("keyboardRows") == null
    }
    check(onMain { screen.first.text.toString() == "h" && screen.first.selectionStart == 1 })
    click("compactBubbleButton")
    await("tap restores landscape keyboard") { imeView("keyboardRows") != null }
    check(onMain { screen.first.text.toString() == "h" })
}
