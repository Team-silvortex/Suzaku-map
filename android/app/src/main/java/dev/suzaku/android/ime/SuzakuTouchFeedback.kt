package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.util.AttributeSet
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.HorizontalScrollView

internal object SuzakuTouchFeedback {
    // Only an accepted action earns a pulse. Keep Android's per-view and
    // system keyboard haptic settings in effect even when Suzaku opts in.
    fun tap(view: View, enabled: Boolean) {
        if (enabled && view.isEnabled) {
            view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        }
    }
}

// A chip can highlight on down without waiting for the scroll timeout.
// HorizontalScrollView still cancels the child's press when a drag starts.
class SuzakuCandidateScrollView(context: Context, attrs: AttributeSet?) :
    HorizontalScrollView(context, attrs) {
    internal var onPage: ((Int) -> Unit)? = null
    internal var onMeasureViewport: ((Int) -> Unit)? = null
    internal var wordsDrawn = false

    private val dots = Paint(Paint.ANTI_ALIAS_FLAG)
    private var coasting = false
    private var downScrollX = 0

    // Track motion from the system scroller. A layout adjustment or
    // scrollTo can be stationary on its very first draw.
    override fun computeScroll() {
        val before = scrollX
        super.computeScroll()
        val moved = before != scrollX
        if (coasting != moved) {
            coasting = moved
            invalidate()
        }
    }

    override fun dispatchDraw(canvas: Canvas) {
        val dragging = swipe != null && scrollX != downScrollX
        val settled = scrollX == 0 || scrollX > 0 && !dragging && !coasting
        val strip = if (settled) getChildAt(0) as? ViewGroup else null
        val edge = scrollX + width
        val tail = strip?.shortCandidateTail(edge - strip.left, height)
        if (strip == null || tail == null) {
            super.dispatchDraw(canvas)
        } else {
            val start = strip.left + tail.left
            val save = canvas.save()
            canvas.clipRect(0, 0, start, height)
            super.dispatchDraw(canvas)
            canvas.restoreToCount(save)
            val room = edge - start
            val radius = minOf(1.4f * resources.displayMetrics.density, room / 12f)
            dots.color = tail.currentTextColor
            for (i in -1..1) canvas.drawCircle(start + room / 2f + i * 3.4f * radius, height / 2f, radius, dots)
        }
        wordsDrawn = true
    }

    private var swipe: SuzakuPageSwipe? = null
    private var cancelGesture = false
    private data class Anchor(val label: String, val slot: Int, val offset: Int)
    private var anchor: Anchor? = null

    override fun shouldDelayChildPressedState() = false

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        // The strip itself has unbounded width. Its viewport already
        // excludes the source switch and the current page controls.
        if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY) {
            onMeasureViewport?.invoke(MeasureSpec.getSize(widthMeasureSpec))
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    internal fun cancelActiveGesture() {
        if (swipe != null) cancelGesture = true
        swipe = null
    }

    // Preserve the most visible surviving suggestion at its screen position.
    // Children alternate between labels and separators. Repeated updates may
    // arrive before the previous requestLayout has run.
    internal fun rebind(previous: List<String>, labels: List<String>) {
        val strip = getChildAt(0) as ViewGroup
        val pending = anchor
        anchor = null
        if (scrollX > 0 && previous.isNotEmpty()) {
            if (pending != null) {
                val slot = labels.indexOf(pending.label)
                if (slot >= 0) anchor = pending.copy(slot = slot)
            } else {
                var best = 0
                previous.forEachIndexed { index, label ->
                    val chip = strip.getChildAt(2 * index) ?: return@forEachIndexed
                    val visible = minOf(chip.right, scrollX + width) - maxOf(chip.left, scrollX)
                    if (visible > best) {
                        val slot = labels.indexOf(label)
                        if (slot >= 0) {
                            best = visible
                            anchor = Anchor(label, slot, chip.left - scrollX)
                        }
                    }
                }
            }
        }
        if (anchor == null) scrollTo(0, 0)
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        super.onLayout(changed, l, t, r, b)
        val target = anchor ?: return
        anchor = null
        val chip = (getChildAt(0) as ViewGroup).getChildAt(2 * target.slot) ?: return
        scrollTo(chip.left - target.offset, 0)
    }

    private fun cancelPress(event: MotionEvent) {
        val cancel = MotionEvent.obtain(event)
        cancel.action = MotionEvent.ACTION_CANCEL
        try {
            super.dispatchTouchEvent(cancel)
        } finally {
            cancel.recycle()
        }
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        if (event.actionMasked == MotionEvent.ACTION_DOWN) {
            cancelGesture = false
            downScrollX = scrollX
        } else if (event.actionMasked != MotionEvent.ACTION_MOVE && downScrollX != scrollX) {
            invalidate()
        }
        if (cancelGesture || event.actionMasked == MotionEvent.ACTION_POINTER_DOWN) {
            cancelPress(event)
            cancelGesture = false
            swipe = null
            return true
        }
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> swipe = SuzakuPageSwipe(
                atStart = !canScrollHorizontally(-1),
                atEnd = !canScrollHorizontally(1),
                x = event.x,
                y = event.y,
                threshold = 48f * resources.displayMetrics.density,
            )
            MotionEvent.ACTION_CANCEL -> swipe = null
            MotionEvent.ACTION_UP -> {
                val delta = swipe?.delta(event.x, event.y) ?: 0
                swipe = null
                if (delta != 0) {
                    // Cancel any pending chip click and fling before rebinding
                    // the page. A swipe beyond the final page never selects text.
                    cancelPress(event)
                    onPage?.invoke(delta)
                    return true
                }
            }
        }
        return super.dispatchTouchEvent(event)
    }
}
