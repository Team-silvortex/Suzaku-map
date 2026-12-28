package dev.suzaku.android.ime

import kotlin.math.abs
import kotlin.math.max

/** A deliberate stroke across about three letters. The user can drag back
 * or touch with a second thumb to cancel. Only release can hide the keyboard. */
internal class SuzakuDismissSwipe(private val density: Float, private val slop: Int) {
    private var startX = 0f
    private var startY = 0f
    private var distance = 0f
    private var furthest = 0f
    var tracking = false
        private set
    var ready = false
        private set

    fun begin(x: Float, y: Float, width: Int) {
        tracking = width > 0
        ready = false
        startX = x
        startY = y
        distance = max(slop * 4f, (.30f * width).coerceIn(80f * density, 144f * density))
        furthest = 0f
    }

    fun cancel() {
        tracking = false
        ready = false
    }

    fun move(x: Float, y: Float) {
        if (!tracking) return
        val dx = x - startX
        val reversed = when {
            furthest < 0 -> dx - furthest
            furthest > 0 -> furthest - dx
            else -> 0f
        }
        if (abs(y - startY) > minOf(distance / 3, 34f * density) || reversed > 2 * slop) {
            cancel()
        } else if (abs(dx) > slop && abs(dx) > abs(furthest)) {
            // A tiny landing wobble must not choose a direction.
            furthest = dx
        }
        ready = tracking && abs(dx) >= distance
    }

    fun release(x: Float, y: Float): Boolean {
        move(x, y)
        val dismiss = ready
        cancel()
        return dismiss
    }
}
