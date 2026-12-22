package dev.suzaku.android.ime

import android.annotation.SuppressLint
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import kotlin.math.roundToInt

/** Shared by the IME and the optional overlay. Use raw coordinates so moving
 * the window underneath a thumb never feeds back into the next drag delta. */
internal class SuzakuBubbleDrag(
    view: View,
    private val startPosition: () -> BubblePosition,
    private val bounds: () -> BubbleBounds,
    private val move: (BubblePosition) -> Unit,
    private val save: (BubblePosition) -> Unit,
) : View.OnTouchListener {
    private val slop = ViewConfiguration.get(view.context).scaledTouchSlop.toFloat()
    private val snap = (24 * view.resources.displayMetrics.density).roundToInt()
    private var origin: BubblePosition? = null
    private var downX = 0f
    private var downY = 0f
    private var moved = false

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouch(view: View, event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (!view.isShown || !view.isEnabled) return false
                origin = startPosition()
                downX = event.rawX
                downY = event.rawY
                moved = false
                view.isPressed = true
            }
            MotionEvent.ACTION_POINTER_DOWN, MotionEvent.ACTION_CANCEL -> {
                val start = origin
                origin = null
                view.isPressed = false
                if (moved && start != null) move(start)
            }
            MotionEvent.ACTION_MOVE, MotionEvent.ACTION_UP -> {
                val start = origin ?: return true
                val dx = event.rawX - downX
                val dy = event.rawY - downY
                val dropping = event.actionMasked == MotionEvent.ACTION_UP
                if (dropping) origin = null
                if (dx * dx + dy * dy > slop * slop) moved = true
                if (moved || dropping) view.isPressed = false
                if (!view.isShown || !view.isAttachedToWindow) {
                    origin = null
                    return true
                }
                if (moved) {
                    val point = bounds().move(start, dx, dy, if (dropping) snap else 0)
                    move(point)
                    if (dropping) save(point)
                } else if (dropping) {
                    view.performClick()
                }
            }
        }
        return true
    }
}
