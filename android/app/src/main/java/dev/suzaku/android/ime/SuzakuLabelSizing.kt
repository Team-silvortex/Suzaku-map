package dev.suzaku.android.ime

import android.text.Layout
import android.text.TextPaint
import android.text.TextUtils
import android.util.TypedValue
import android.widget.TextView
import kotlin.math.ceil
import kotlin.math.roundToInt

/** Keep the requested font until it cannot fit a fixed-size control.
 * A minimum in sp scales up too, so at 200% even the last step can clip.
 * Short labels in a fixed-height bar can use a ceiling as well. A short
 * translation should not turn a switch into the largest text on the IME. */
internal fun TextView.fitControlLabel(maxSp: Int, minDp: Int = 11, maxDp: Int? = null) {
    val metrics = resources.displayMetrics
    val requested = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, maxSp.toFloat(), metrics)
    val max = (if (maxDp == null) requested else minOf(requested, maxDp * metrics.density)).roundToInt()
    val min = (minDp * metrics.density).roundToInt().coerceAtMost(max - 1)
    setAutoSizeTextTypeUniformWithConfiguration(min, max, 1, TypedValue.COMPLEX_UNIT_PX)
}

private fun TextView.candidateSize(sp: Float): Float {
    val wanted = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, sp, resources.displayMetrics)
    val height = resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
    return CandidateSizing.labelHeight(wanted, height)
}

internal fun TextView.sizeCandidateLabel(sp: Float) {
    val size = candidateSize(sp)
    if (textSize != size) setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
}

/** Only plain choices. Measure any inline rank with the same spans as the view. */
internal class CandidateLabel(
    val view: TextView,
    val label: CharSequence,
    sp: Float,
    inset: Int = 0,
    minimumSp: Float = sp,
) {
    val padding = view.compoundPaddingLeft + view.compoundPaddingRight + inset
    private val preferred = view.candidateSize(sp)
    private val normal = minOf(preferred, minimumSp * view.resources.displayMetrics.density)

    fun size(fraction: Float) = normal + (preferred - normal) * fraction

    fun width(paint: TextPaint, fraction: Float, scaleX: Float = 1f): Int {
        paint.set(view.paint)
        paint.textSize = size(fraction)
        paint.textScaleX = scaleX
        val ink = ceil(Layout.getDesiredWidth(label, paint)).toInt()
        return maxOf(view.minWidth, ink + padding)
    }

    fun resize(px: Float) {
        if (view.textSize != px) view.setTextSize(TypedValue.COMPLEX_UNIT_PX, px)
    }

    fun limitWidth(preview: Int?, edge: TextUtils.TruncateAt) {
        val limit = preview ?: Int.MAX_VALUE
        if (view.maxWidth != limit) view.maxWidth = limit
        val truncate = if (preview == null) null else edge
        if (view.ellipsize != truncate) view.ellipsize = truncate
    }

    /** Fit a complete choice first. If even the compact size cannot show it,
     * keep an ellipsis at the ordinary word size instead of enlarging a fragment. */
    fun fitPreview(paint: TextPaint, available: Int, countOnly: Boolean = false): Boolean {
        val fits = width(paint, 0f) <= available
        // A short command like “More ×2” can otherwise dwarf the whole
        // conversion beside it. Keep the button and its touch area intact.
        val limit = if (fits && !countOnly) preferred else minOf(preferred, 17f * view.resources.displayMetrics.density)
        val px = if (fits) size(CandidateSizing.fitLine { width(paint, it) <= available }) else limit
        resize(minOf(limit, px))
        return fits
    }

    fun fitScrolledWord(paint: TextPaint, available: Int, preview: Int? = null) {
        limitWidth(preview, TextUtils.TruncateAt.END)
        if (preview != null) {
            // Leave room for an initial glyph and an ellipsis in the small target.
            resize(((preview - padding) / 2f).coerceIn(normal, preferred))
        } else {
            // When scrolled into view, a single sentence can use the whole row.
            resize(size(CandidateSizing.fitLine { width(paint, it) <= available }))
        }
    }
}

/** Fit both complete choices first. If the second repeats the draft, we
 * can also preserve just the new words. Leave the exact labels in the
 * views so every ellipsis still routes a tap through full-text review. */
internal fun fitSpellingPair(
    room: Int, first: TextView, second: TextView, secondarySp: Float, pair: SpellingPair, paint: TextPaint,
) {
    val typed = CandidateLabel(first, first.text, 17f, minimumSp = secondarySp)
    val correction = CandidateLabel(second, second.text, secondarySp)
    val minWidth = correction.width(paint, 0f)
    val remaining = room - first.minWidth
    if (pair.endingLength > 0 && minWidth > remaining) {
        val ending = CandidateLabel(second, "…" + second.text.takeLast(pair.endingLength), secondarySp)
        if (ending.width(paint, 0f) <= remaining) {
            val endWidth = minOf(remaining, ending.width(paint, 1f))
            val startWidth = room - endWidth
            typed.limitWidth(startWidth, TextUtils.TruncateAt.MIDDLE)
            ending.limitWidth(endWidth, TextUtils.TruncateAt.START)
            val fraction = if (typed.width(paint, 0f) > startWidth) 0f
                else CandidateSizing.fitLine { typed.width(paint, it) <= startWidth }
            typed.resize(typed.size(fraction))
            ending.resize(ending.size(CandidateSizing.fitLine { ending.width(paint, it) <= endWidth }))
            return
        }
    }
    correction.limitWidth(null, TextUtils.TruncateAt.START)
    val limit = CandidateSizing.spellingLimit(
        room, first.minWidth, typed.width(paint, 0f),
        minWidth, correction.width(paint, 1f),
    )
    typed.limitWidth(limit, TextUtils.TruncateAt.MIDDLE)
    if (limit == null) {
        fitCandidateGroup(room, listOf(typed, correction), paint = paint)
    } else {
        typed.resize(typed.size(0f))
        correction.fitScrolledWord(paint, room - limit)
    }
}

internal const val MIN_CHOICE_SCALE = 0.82f

/** Measure a scratch paint so probing a size never relays out the keyboard. */
internal fun fitCandidateGroup(
    available: Int, words: List<CandidateLabel>, minimum: Int = 0, paint: TextPaint = TextPaint(),
    allowCondensed: Boolean = false,
) {
    fun fits(scale: Float, width: Float): Boolean {
        var room = available
        for (word in words) {
            room -= maxOf(minimum, word.width(paint, scale, width))
            if (room < 0) return false
        }
        return true
    }
    // A narrow strip has room for a triplet, or a pair beside the AI
    // lead. Preserve the 48 dp targets and normal glyph height. If even
    // a slightly narrower face cannot fit, keep scrolling / review available.
    fun face(fraction: Float) = MIN_CHOICE_SCALE + (1f - MIN_CHOICE_SCALE) * fraction
    val width = if (allowCondensed && !fits(0f, 1f))
        face(CandidateSizing.fitLine { fits(0f, face(it)) })
    else 1f
    val fraction = CandidateSizing.enlargement(words.size) { fits(it, width) }
    for (word in words) {
        if (word.view.textScaleX != width) word.view.textScaleX = width
        word.resize(word.size(fraction))
    }
}
