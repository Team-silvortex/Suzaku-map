package dev.suzaku.android.ime

/**
 * The model owns the order. The keyboard owns the tap contract. Only complete
 * short conversions can go straight to the draft/field. A continuation, an
 * abbreviation of the result, or a partially visible label always opens review.
 */
internal object SmartChoiceLayout {
    // Keep the same action for the same label across phone and tablet sizes.
    // The actual typeface and viewport can still require review on a small phone.
    private const val MAX_SHORT_READING = 8

    // A segment can preview its parent answer but has no rank of its own.
    class Button(val label: String, val rank: Int, val step: PinyinStep? = null)

    fun buttons(page: SmartChoices, parts: PinyinParts): List<Button> = buildList {
        page.labels.forEachIndexed { rank, answer ->
            add(Button(if (isConversion(page, rank)) parts.visible(answer) else answer, rank))
            if (rank == 0) parts.steps.forEach { add(Button(it.label, rank, it)) }
        }
    }

    fun isConversion(page: SmartChoices, slot: Int): Boolean {
        val text = page.labels.getOrNull(slot) ?: return false
        if (page.draft.preservePrefix || page.continuedFrom != 0 ||
            text.codePointCount(0, text.length) !in 1..MAX_SHORT_READING
        ) return false
        var start = 0
        while (start < text.length) {
            val code = text.codePointAt(start)
            if (!Character.isLetter(code)) return false
            start += Character.charCount(code)
        }
        return true
    }

    /** Widths are pixels, including padding and minimum touch widths. Only
     * expose a contiguous prefix. Reserve a review button for any remainder. */
    fun directWidths(available: Int, measured: List<Int>, gap: Int, review: Int): List<Int> {
        val count = measured.takeWhile { it > 0 }.size
        for (n in count downTo 1) {
            val more = if (n < measured.size) review else null
            val extra = CandidateSizing.labelBudget(available, n, gap, more) - measured.take(n).sum()
            if (extra >= 0) {
                // Give the first choice a little more of the spare space.
                val share = extra / (n + 1)
                return List(n) { slot -> measured[slot] + if (slot == 0) extra - share * (n - 1) else share }
            }
        }
        return emptyList()
    }
}
