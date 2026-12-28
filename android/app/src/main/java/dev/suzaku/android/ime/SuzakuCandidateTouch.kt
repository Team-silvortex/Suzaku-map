package dev.suzaku.android.ime

import android.graphics.Rect
import android.view.MotionEvent
import android.view.View
import android.widget.TextView
import kotlin.math.ceil
import kotlin.math.floor

/** A word revealed during a tap still needs review. An AI status button
 * sharing a slot with a word keeps Android's ordinary click timing. */
internal class SuzakuCandidateTouch(
    private val label: (View) -> TextView?,
) {
    private val clipped = mutableSetOf<View>()

    fun observe(view: View, action: Int): Boolean {
        when (action) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP -> {
                if (action == MotionEvent.ACTION_DOWN) clipped.remove(view)
                val word = label(view) ?: return false
                if (!word.showsWholeLine()) clipped.add(view)
                return true
            }
            MotionEvent.ACTION_CANCEL, MotionEvent.ACTION_OUTSIDE -> clipped.remove(view)
        }
        return false
    }

    fun needsReview(view: View) = clipped.remove(view)
    fun clear() = clipped.clear()
}

// Text can fit its label and still be cut off by the keyboard or a scrolling
// parent. Test the actual line at activation time. Clipped padding is harmless.
internal fun TextView.showsWholeLine(): Boolean {
    val line = layout ?: return false
    if (!isShown || isLayoutRequested || line.lineCount != 1 ||
        line.getEllipsisCount(0) != 0 || line.getLineEnd(0) != text.length ||
        line.getLineWidth(0) > width - compoundPaddingLeft - compoundPaddingRight ||
        line.height > height - compoundPaddingTop - compoundPaddingBottom
    ) return false
    var ancestor: View? = this
    while (ancestor != null) {
        if (ancestor.alpha <= 0f) return false
        ancestor = ancestor.parent as? View
    }
    val visible = Rect()
    if (!getLocalVisibleRect(visible)) return false
    // Single-line TextViews use a wide, scrolled layout for centered text.
    // Put both the visible region and glyphs in the view's frame before
    // checking the label's own clip, which getLocalVisibleRect omits.
    visible.offset(-scrollX, -scrollY)
    val clip = clipBounds
    if (clip != null && !visible.intersect(clip)) return false
    val x = compoundPaddingLeft - scrollX
    val y = totalPaddingTop - scrollY
    return visible.contains(
        x + floor(line.getLineLeft(0)).toInt(), y,
        x + ceil(line.getLineRight(0)).toInt(), y + line.height,
    )
}
