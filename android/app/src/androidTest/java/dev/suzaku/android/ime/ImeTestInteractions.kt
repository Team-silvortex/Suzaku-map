package dev.suzaku.android.ime

import android.content.res.Configuration
import android.graphics.Rect
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.SystemClock
import android.view.ContextThemeWrapper
import android.view.MotionEvent
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowInsetsAnimation
import android.view.inputmethod.CompletionInfo
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry

internal fun ImeTestSession.expectSkin(skin: SuzakuSkin) {
    val desired = ContextThemeWrapper(context, skin.style).skinColor(R.attr.skinCanvas)
    await("keyboard drawn with ${skin.code}") {
        onMain {
            val panel = activePanel() ?: return@onMain false
            (panel.background as? ColorDrawable)?.color == desired &&
                panel.findViewById<TextView>(R.id.composePreview).currentTextColor ==
                panel.context.skinColor(R.attr.skinInk)
        }
    }
}

internal fun ImeTestSession.openWheel(expectedCount: Int) {
    onMain {
        val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
        val wheel = (0 until strip.childCount).mapNotNull { strip.getChildAt(it) as? TextView }
            .single { it.compoundDrawablesRelative[0] != null }
        check(!wheel.contentDescription.isNullOrEmpty())
        (strip.parent as SuzakuCandidateScrollView).scrollTo(wheel.left, 0)
        check(wheel.performClick())
    }
    await("current continuation wheel with $expectedCount choices") {
        onMain {
            val arc = activePanel()?.findViewById<ViewGroup>(R.id.fanArc)
            arc != null && arc.isShown && arc.isLaidOut && arc.childCount == expectedCount + 1
        }
    }
}

internal fun ImeTestSession.expectMode(label: Int, level: Int? = null) {
    val expected = if (level == null) captions.getString(label)
        else captions.getString(label, captions.getString(level))
    await("effective keyboard mode $label") {
        imeView("toolPanel")?.contentDescription == captions.getString(
            R.string.keyboard_panel, expected.replace('\n', ' '),
        )
    }
    expectUnclipped(R.id.toolPanel)
}

/** A saved model suggestion without either task grant. Approval must come
 * from the actual keyboard control, never from this test fixture. */

// Let a viewer read key states during an optional screen recording.
// The ordinary suite has no extra waits or relaxed timeouts.
internal fun ImeTestSession.demoPause(ms: Long) {
    if (InstrumentationRegistry.getArguments().getString("demo") == "1") SystemClock.sleep(ms)
}

/** One pointer follows the inner rail across both sector boundaries,
 * reverses and releases on the middle choice. No tap on a chip. */

internal fun ImeTestSession.scrub(from: Int, to: Int, cancel: Boolean = false, rail: Boolean = false) = onMain {
    val arc = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
    val time = SystemClock.uptimeMillis()
    fun touch(action: Int, index: Int) {
        val chip = arc.getChildAt(index)
        val x = chip.x + chip.width / 2f
        val y = chip.y + chip.height / 2f
        // Inside the sector's inner edge, outside the scrolling preview.
        val cx = arc.width / 2f
        val cy = arc.height - 3 * arc.resources.displayMetrics.density
        val scale = if (rail) 0.71f else 1f
        val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action,
            cx + (x - cx) * scale, cy + (y - cy) * scale, 0)
        try {
            check(arc.dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }
    touch(MotionEvent.ACTION_DOWN, from)
    touch(MotionEvent.ACTION_MOVE, to)
    check(arc.getChildAt(to).isSelected)
    touch(if (cancel) MotionEvent.ACTION_CANCEL else MotionEvent.ACTION_UP, to)
    check(arc.getChildAt(if (cancel) from else to).isSelected)
}

internal fun ImeTestSession.expectChat(text: String) = await("assistant composer") {
    imeView("assistantPanel") != null && imeView("composePreview")?.text?.toString() == text
}

// Exercise the same keys, slash parser and preview action a user has on
// either build. Configuration selectors and guidance live in the app.
internal fun ImeTestSession.command(line: String) {
    check(line.startsWith('/'))
    click("toolAssistant")
    expectLastRow()
    key("Show numbers")
    key("/")
    key("Show letters")
    type(line.drop(1))
    expectChat(line)
    click("assistantPreview")
    await("review of $line") { imeView("assistantApply") != null }
}

internal fun ImeTestSession.expectLastRow() {
    await("entire keyboard bottom row", { onMain {
        val rows = activeView(R.id.keyboardRows) as? ViewGroup ?: return@onMain "missing keys"
        val last = rows.getChildAt(rows.childCount - 1) ?: return@onMain "missing row"
        val rect = Rect()
        last.getGlobalVisibleRect(rect)
        "row=${last.width}x${last.height} visible=$rect " +
            "assistant=${activeView(R.id.assistantPanel)?.height} review=${activeView(R.id.assistantResult)?.height}"
    } }) {
        onMain {
            val rows = activeView(R.id.keyboardRows) as? ViewGroup ?: return@onMain false
            val row = rows.getChildAt(rows.childCount - 1) as? ViewGroup ?: return@onMain false
            row.childCount > 0 && (0 until row.childCount).all {
                val key = row.getChildAt(it)
                val rect = Rect()
                key.getGlobalVisibleRect(rect) && rect.width() == key.width && rect.height() == key.height
            }
        }
    }
}

internal fun ImeTestSession.reviewKeyboard(change: KeyboardChange) {
    val original = preferences.snapshot()
    command(change.command())
    val summary = onMain { ownedPanel().context.keyboardReview(original, change) }
    await("keyboard review for ${change.command()}") {
        imeView("assistantResult")?.text == summary &&
            imeView("assistantApply")?.isEnabled == (original != change.preview(original))
    }
    expectUnclipped(R.id.assistantResult, R.id.assistantApply, R.id.assistantDismissTuning)
    val scope = captions.getString(R.string.keyboard_change_scope)
    check(imeView("candidateStrip")?.findAccessibilityNodeInfosByText(scope)?.any { it.text == scope } == true)
    check(imeView("assistantTuningDetails") == null && imeView("assistantChoices") == null)
    check(preferences.snapshot() == original)
}

internal fun ImeTestSession.changeKeyboard(change: KeyboardChange) {
    reviewKeyboard(change)
    click("assistantApply")
    try {
        await("back to keys after ${change.command()}") {
            imeView("assistantPanel") == null && imeView("keyboardRows") != null
        }
    } catch (failure: IllegalStateException) {
        val status = onMain {
            val panel = activePanel()
            val rows = panel?.findViewById<ViewGroup>(R.id.keyboardRows)
            val edit = Rect()
            focusedEditor.getGlobalVisibleRect(edit)
            "focus=${screen.currentFocus === focusedEditor}, window=${screen.hasWindowFocus()}, " +
                "editor=$edit, keyboard=${panel?.height}, rows=${rows?.childCount}, " +
                "assistant=${activeView(R.id.assistantPanel) != null}, " +
                "applied=${change.preview(preferences.snapshot()) == preferences.snapshot()}"
        }
        error("${failure.message} · $status")
    }
}

internal fun ImeTestSession.dragAcrossKeys(from: String, to: String): (Int, Float) -> Unit = onMain {
    val keys = ownedPanel().parent as SuzakuKeyboardDock
    fun location(label: String): Rect {
        val key = softButton(label)
        return Rect(0, 0, key.width, key.height).also { keys.offsetDescendantRectToMyCoords(key, it) }
    }
    val start = location(from)
    val end = location(to)
    val time = SystemClock.uptimeMillis()
    fun dispatch(action: Int, fraction: Float) {
        val x = start.exactCenterX() + fraction * (end.exactCenterX() - start.exactCenterX())
        val y = start.exactCenterY() + fraction * (end.exactCenterY() - start.exactCenterY())
        val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action, x, y, 0)
        try {
            check(keys.dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }
    dispatch(MotionEvent.ACTION_DOWN, 0f)
    dispatch(MotionEvent.ACTION_MOVE, .55f)
    ::dispatch
}

internal fun ImeTestSession.onKeys(from: String, to: String, finish: Int = MotionEvent.ACTION_UP) {
    val drag = dragAcrossKeys(from, to)
    onMain { drag(finish, 1f) }
}

internal fun ImeTestSession.hideFromEditor(hide: () -> Unit): SuzakuInputMethodService {
    val service = onMain { inputService() }
    val field = focusedEditor
    hide()
    await("the whole IME hidden without a bubble") {
        onMain { !service.isInputViewShown && field.hasFocus() && field.hasWindowFocus() } &&
            imeView("compactBubbleButton") == null && imeView("keyboardRows") == null
    }
    return service
}

internal fun ImeTestSession.hideAndTapEditor(
    whileHidden: () -> Unit = {},
    atStart: Boolean = false,
    hide: () -> Unit,
) {
    val field = focusedEditor
    val service = hideFromEditor(hide)
    whileHidden()
    onMain {
        // Tap the end of the ordinary app field. Do not force-show the IME.
        val x = if (atStart) field.paddingLeft + 1f else field.width - field.paddingRight - 1f
        field.touch(MotionEvent.ACTION_DOWN, x)
        field.touch(MotionEvent.ACTION_UP, x)
    }
    await("the app field reopened the keyboard directly") {
        onMain { service.isInputViewShown && field.hasFocus() } &&
            imeView("keyboardRows") != null && imeView("compactBubbleButton") == null
    }
}

// The app can already report the final layout while Android is still
// translating the IME surface. Only sample fixed screen coordinates once
// that surface has arrived. The spelling and page are checked separately.
internal fun ImeTestSession.trackImeMotion(): (Boolean) -> Boolean {
    if (Build.VERSION.SDK_INT < 30) return { true }
    val host = screen.window.decorView
    val animations = mutableSetOf<WindowInsetsAnimation>()
    host.setWindowInsetsAnimationCallback(object :
        WindowInsetsAnimation.Callback(WindowInsetsAnimation.Callback.DISPATCH_MODE_CONTINUE_ON_SUBTREE) {
        override fun onPrepare(animation: WindowInsetsAnimation) {
            if (animation.typeMask and WindowInsets.Type.ime() != 0) animations.add(animation)
        }

        override fun onProgress(
            insets: WindowInsets, runningAnimations: MutableList<WindowInsetsAnimation>,
        ): WindowInsets = insets

        override fun onEnd(animation: WindowInsetsAnimation) {
            animations.remove(animation)
        }
    })
    return { shown ->
        animations.isEmpty() && host.rootWindowInsets?.isVisible(WindowInsets.Type.ime()) == shown
    }
}

// In a host-completed field the same caption can refer to different
// records. Deliver completions through Android and count what the host
// actually receives, including the ID behind the caption.
internal fun ImeTestSession.completionField(chosen: MutableCollection<Long>, initial: String): EditText {
    val field = onMain {
        screen.wrappedField { connection ->
            object : android.view.inputmethod.InputConnectionWrapper(connection, false) {
                override fun commitCompletion(text: CompletionInfo): Boolean {
                    chosen.add(text.id)
                    return super.commitText(text.text, 1)
                }
            }
        }.apply {
            setRawInputType(android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE)
            setText(initial)
            setSelection(initial.length)
        }
    }
    focus(field, R.string.candidate_editor_completion_waiting)
    return field
}
