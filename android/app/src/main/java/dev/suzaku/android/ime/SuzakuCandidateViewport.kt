package dev.suzaku.android.ime

import android.content.Context
import android.os.Bundle
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.LinearLayout
import kotlin.math.abs

/** Pull the local or AI strip down. The original child still owns ordinary
 * taps, horizontal paging and long presses. Never replay a release on a key. */
class SuzakuCandidateViewport(context: Context, attrs: AttributeSet?) : LinearLayout(context, attrs) {
    internal var onPull: (() -> Unit)? = null
        set(value) {
            tracking = false
            field = value
        }
    // A single result or an open dictation panel has no expansion action.
    // A drag on that same row must still cancel the tap.
    private var tracking = false
    private val threshold = resources.displayMetrics.density * 32
    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var x = 0f
    private var y = 0f
    private var dragged = false
    private var intercepted = false

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        if (onPull != null) info.addAction(AccessibilityNodeInfo.AccessibilityAction(
            AccessibilityNodeInfo.ACTION_EXPAND, context.getString(R.string.candidate_expand)))
    }

    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        if (action != AccessibilityNodeInfo.ACTION_EXPAND) return super.performAccessibilityAction(action, arguments)
        val show = onPull ?: return false
        if (!isEnabled || !isShown) return false
        show()
        return true
    }

    // A thumb can leave a chip on UP without dragging the strip. Cancel
    // that tap, but only a deliberate downward MOVE may open the grid.
    // A horizontal page drag which bends down is still a page gesture.
    private fun movement(atX: Float, atY: Float) {
        if (!tracking) return
        val dx = abs(atX - x)
        val dy = atY - y
        if (dy <= -slop || dx >= slop && dx >= dy) tracking = false
        else if (dy >= slop && dy >= dx * 2) dragged = true
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        val action = event.actionMasked
        if (action == MotionEvent.ACTION_DOWN) {
            x = event.x
            y = event.y
            tracking = true
            dragged = false
            intercepted = false
        }
        val dx = abs(event.x - x)
        val dy = event.y - y
        if (event.pointerCount != 1 || action == MotionEvent.ACTION_CANCEL ||
            !intercepted && event.eventTime - event.downTime >= ViewConfiguration.getLongPressTimeout()
        ) tracking = false
        if (tracking && action == MotionEvent.ACTION_MOVE) {
            for (i in 0 until event.historySize) movement(event.getHistoricalX(i), event.getHistoricalY(i))
            movement(event.x, event.y)
        }
        val releasedBelow = action == MotionEvent.ACTION_UP && tracking && dy >= slop && dy >= dx * 2
        // Once a vertical drag owns the row, a short pull or a reversal
        // must cancel the word too. A deliberate slow pull may finish after
        // the long-press timeout because the child has already been cancelled.
        if ((dragged || releasedBelow) && !intercepted) {
            intercepted = true
            val cancel = MotionEvent.obtain(event)
            try {
                cancel.action = MotionEvent.ACTION_CANCEL
                super.dispatchTouchEvent(cancel)
            } finally {
                cancel.recycle()
            }
        }
        if (!intercepted) return super.dispatchTouchEvent(event) || (tracking && onPull != null)
        if (releasedBelow && dragged && dy >= threshold && tracking) {
            tracking = false
            onPull?.invoke()
        }
        return true
    }
}
