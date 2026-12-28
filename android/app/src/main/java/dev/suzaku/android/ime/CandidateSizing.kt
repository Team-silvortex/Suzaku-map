package dev.suzaku.android.ime

/** Pixel budgets for both candidate sources. Measuring actual glyphs belongs to the view. */
internal object CandidateSizing {
    // Reserve room for the ascent and descent of fallback CJK fonts.
    fun labelHeight(requested: Float, rowHeight: Int) = minOf(requested, rowHeight * 2f / 3f)

    /** The review button, when present, has a gap of its own. Keep a negative
     * remainder so a cramped row can never appear to fit a direct choice. */
    fun labelBudget(available: Int, count: Int, gap: Int, review: Int? = null): Int =
        available - gap * (count - 1).coerceAtLeast(0) - if (review == null) 0 else review + gap

    // The spelling is also shown in the draft. Abbreviate its chip only
    // if that makes the entire correction reachable without scrolling.
    fun spellingLimit(
        room: Int, target: Int, spelling: Int, correction: Int, preferredCorrection: Int,
    ): Int? {
        if (room >= spelling + correction || room < target + correction) return null
        return maxOf(target, room - preferredCorrection)
    }

    // Only abbreviate a word too wide even on its own. Keep at least half
    // the requested font enlargement on both earlier choices and a full
    // target for the preview. Otherwise leave horizontal scrolling alone.
    fun previewWidth(
        available: Int, gap: Int, target: Int, tail: Int, pairAtHalf: Int, pairAtFull: Int,
    ): Int? {
        val content = labelBudget(available, 3, gap)
        if (tail <= available || content - pairAtHalf < target) return null
        return maxOf(target, content - pairAtFull)
    }

    /** Fraction of the requested enlargement from the ordinary font (0) up
     * to the user's font (1). If the ordinary size won't fit either, keep
     * the user's font and let the owner scroll or offer review. */
    inline fun enlargement(count: Int, fits: (Float) -> Boolean): Float =
        if (count < 2) 1f else fitLine(fits)

    inline fun fitLine(fits: (Float) -> Boolean): Float {
        if (fits(1f) || !fits(0f)) return 1f
        var low = 0f
        var high = 1f
        repeat(5) {
            val step = (low + high) / 2f
            if (fits(step)) low = step else high = step
        }
        return low
    }
}
