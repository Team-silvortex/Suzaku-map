package dev.suzaku.android.ime

import kotlin.math.roundToInt

/** Only identifies which visible editor owns the folded layout. Never use
 * this match to restore text, candidates, a chat or an input connection. */
internal class FoldedEditor(private val client: Any?, private val fieldId: Int?) {
    fun matches(binding: Any?, field: Int?, restarting: Boolean): Boolean =
        client != null && client === binding && fieldId == field &&
            (restarting || (field != null && field > 0))
}

/** Fractions of the *available travel*, not the physical screen or the IME height. */
internal data class BubblePosition(val x: Float, val y: Float) {
    companion object {
        // Folding takes the switcher's place even before the very first drag.
        val switcher = BubblePosition(1f, 0.42f)

        fun restore(x: Float, y: Float): BubblePosition? =
            if (x in 0f..1f && y in 0f..1f) BubblePosition(x, y) else null
    }
}

internal data class BubbleBounds(val width: Int, val height: Int, val covered: Int = 0) {
    // Keep the saved position in full-screen coordinates. A keyboard or
    // wheel only clips the visible travel and never rewrites that preference.
    private val lowest = (height.coerceAtLeast(0) - covered.coerceAtLeast(0)).coerceAtLeast(0)
    fun left(position: BubblePosition) = (width.coerceAtLeast(0) * position.x).roundToInt()
    fun top(position: BubblePosition) = minOf(lowest, (height.coerceAtLeast(0) * position.y).roundToInt())

    fun move(start: BubblePosition, dx: Float, dy: Float, snap: Int = 0): BubblePosition {
        val x = if (width <= 0) start.x else (start.x + dx / width).coerceIn(0f, 1f)
        // A drag starts where the thumb sees the bubble, even if it was
        // temporarily moved up from below the top of the keyboard.
        val y = if (height <= 0 || lowest == 0) start.y else {
            val limit = lowest.toFloat() / height
            (minOf(start.y, limit) + dy / height).coerceIn(0f, limit)
        }
        // Snap only near a side. The middle of the screen is a valid drop.
        val edge = when {
            width <= 2 * snap -> x
            width * x <= snap -> 0f
            width * (1f - x) <= snap -> 1f
            else -> x
        }
        return BubblePosition(edge, y)
    }
}
