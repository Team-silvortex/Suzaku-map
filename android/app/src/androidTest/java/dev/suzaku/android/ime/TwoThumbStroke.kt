package dev.suzaku.android.ime

import android.graphics.Rect
import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
import android.view.View

/** Deliver both fingers through the dock, including Android's splitting
 * into child events. IDs must survive a change of pointer index. */
internal class TwoThumbStroke(private val dock: SuzakuKeyboardDock) {
    private val start = SystemClock.uptimeMillis()

    private fun point(button: View, drift: Float): MotionEvent.PointerCoords {
        check(button.isShown && button.isEnabled && button.width > 0 && button.height > 0)
        // Use the visible frame, including the label's own horizontal
        // scroll offset. A centered single-line TextView scrolls internally.
        val bounds = Rect().also(button::getDrawingRect)
        dock.offsetDescendantRectToMyCoords(button, bounds)
        return MotionEvent.PointerCoords().apply {
            x = bounds.exactCenterX() + drift * bounds.width()
            y = bounds.exactCenterY() - drift * bounds.height() * 0.5f
            pressure = 1f
            size = 1f
        }
    }

    fun send(action: Int, first: View, second: View? = null, lifted: Int = 1, drift: Float = 0f, added: Int = 1) {
        val count = if (second == null) 1 else 2
        val primaryId = if (action == MotionEvent.ACTION_UP && lifted == 0) 12 else 3
        val ids = Array(count) { index ->
            MotionEvent.PointerProperties().apply {
                id = if (index == 0) primaryId else 12
                toolType = MotionEvent.TOOL_TYPE_FINGER
            }
        }
        val points = Array(count) { index ->
            if (index == 0) point(first, if (primaryId == 3) drift else -drift)
            else point(checkNotNull(second), -drift)
        }
        val index = when (action) {
            MotionEvent.ACTION_POINTER_DOWN -> added
            MotionEvent.ACTION_POINTER_UP -> lifted
            else -> 0
        }
        val event = MotionEvent.obtain(
            start, SystemClock.uptimeMillis(), action or (index shl MotionEvent.ACTION_POINTER_INDEX_SHIFT),
            count, ids, points, 0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0,
        )
        try {
            check(dock.dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }

    /** Reuse the first thumb for a third key before the second one lifts. */
    fun roll(first: View, second: View, third: View) {
        send(MotionEvent.ACTION_DOWN, first)
        send(MotionEvent.ACTION_POINTER_DOWN, first, second)
        send(MotionEvent.ACTION_POINTER_UP, first, second, lifted = 0)
        send(MotionEvent.ACTION_POINTER_DOWN, third, second, added = 0)
        send(MotionEvent.ACTION_POINTER_UP, third, second, lifted = 1)
        send(MotionEvent.ACTION_UP, third)
    }

    /** Tap in release order. Either thumb can have landed first. */
    fun type(a: View, b: View, reversed: Boolean, drift: Float) {
        val (first, second) = if (reversed) b to a else a to b
        val lifted = if (reversed) 1 else 0
        send(MotionEvent.ACTION_DOWN, first)
        send(MotionEvent.ACTION_POINTER_DOWN, first, second)
        send(MotionEvent.ACTION_MOVE, first, second, drift = drift)
        send(MotionEvent.ACTION_POINTER_UP, first, second, lifted, drift)
        send(MotionEvent.ACTION_UP, b, lifted = lifted, drift = drift)
    }
}
