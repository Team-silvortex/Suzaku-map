package dev.suzaku.android.ime

import kotlin.math.abs

/** Only a fresh outward gesture at an edge can turn a page. */
internal class SuzakuPageSwipe(
    private val atStart: Boolean,
    private val atEnd: Boolean,
    private val x: Float,
    private val y: Float,
    private val threshold: Float,
) {
    fun delta(endX: Float, endY: Float): Int {
        val dx = endX - x
        if (abs(dx) < threshold || abs(dx) < 2 * abs(endY - y)) return 0
        return when {
            dx < 0 && atEnd -> 1
            dx > 0 && atStart -> -1
            else -> 0
        }
    }
}
