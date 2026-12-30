package dev.suzaku.android.ime

/** A tile keeps its original page and slot even when other tiles consume
 * only part of a spelling or a long group becomes several previews. */
internal class ExpandedChoice(
    val source: FanSource,
    val label: String,
    val slot: Int,
    val preview: Boolean,
    val step: PinyinStep? = null,
) {
    companion object {
        fun smart(page: SmartChoices) = page.buttons.map {
            ExpandedChoice(page, it.label, it.rank, !SmartChoiceLayout.isConversion(page, it.rank), it.step)
        }

        fun local(page: CandidateRenderState): List<ExpandedChoice> = buildList {
            // Groups can span non-adjacent slots. Keep the actual ranking.
            val items = page.items
            val segments = items.mapNotNull { item ->
                item.step?.let { ExpandedChoice(page, it.label, -1, false, it) }
            }
            val wordsFirst = items.firstOrNull()?.step != null
            if (wordsFirst) addAll(segments)
            page.labels.forEachIndexed { index, text ->
                val item = items.first { index in it.slots }
                add(ExpandedChoice(page, if (item.grouped) text else item.label, index, item.preview))
                if (index == 0 && !wordsFirst) addAll(segments)
            }
        }
    }
}
