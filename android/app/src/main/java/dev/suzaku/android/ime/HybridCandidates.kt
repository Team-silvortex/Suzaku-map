package dev.suzaku.android.ime

/** A presentation of two independently owned pages. Never use a displayed
 * position as a native slot, a model rank or an instruction to generate. */
internal object HybridCandidates {
    /** For an English extension the spelling is already above the strip.
     * Start with a readable word, never the last letters of a cut word. */
    fun preview(page: SmartChoices): String {
        val seed = page.draft.reading
        val first = page.labels.first().removePrefix(page.draft.confirmed)
        if (!page.draft.preservePrefix || !first.startsWith(seed) || first.length <= seed.length) {
            return page.preview()
        }
        val start = if (seed.lastOrNull()?.isLetterOrDigit() == true && first[seed.length].isLetterOrDigit()) {
            seed.indexOfLast { it.isWhitespace() } + 1
        } else seed.length
        return first.substring(start).trimStart().ifBlank { first }
    }

    fun matches(local: CandidateRenderState, model: SmartChoices): Boolean {
        val draft = model.draft
        return draft.workspace == null && local.field == draft.field &&
            local.language == draft.language && local.spelling == draft.spelling &&
            local.confirmed.orEmpty() == draft.confirmed &&
            (local.mode == CandidateRenderMode.NATIVE || local.mode == CandidateRenderMode.EMPTY)
    }

    /** Replace an identical whole-word choice only. A prefix that edits the
     * remaining reading is a different action even when it looks the same. */
    fun beside(local: CandidateRenderState, model: SmartChoices?): List<CandidateItem> {
        if (model == null || !matches(local, model)) return local.items
        val lead = model.labels.first()
        return local.items.filterNot { item ->
            val slot = item.slots.singleOrNull()
            slot != null && local.labels[slot] == lead && !item.preview &&
                SmartChoiceLayout.isConversion(model, 0)
        }
    }

    /** The first visible group can continue a whole local choice that
     * now sits in the model slot. Only shorten the caption. The wheel and
     * its accessible name keep the shared text, including punctuation. */
    fun continuesLead(local: CandidateRenderState, firstVisible: CandidateItem): Boolean {
        if (!firstVisible.grouped || local.items.getOrNull(1) !== firstVisible) return false
        val word = local.items.first()
        if (word.preview || word.slots.singleOrNull() != 0 || word.label != local.labels.first()) return false
        val stem = firstVisible.label.trimEnd()
        return stem == word.label || stem == word.label + "，" || stem == word.label + ","
    }

    /** Keep the lead and its steps. Give up to two neighbouring local
     * choices the same early positions they have in the folded row. Then
     * show all remaining model ranks and native slots in source order. */
    fun expanded(local: List<ExpandedChoice>, model: SmartChoices?): List<ExpandedChoice> {
        if (model == null) return local
        val commits = mutableSetOf<String>()
        val edits = mutableSetOf<String>()
        val answers = ExpandedChoice.smart(model)
        return buildList {
            fun offer(choice: ExpandedChoice) {
                val step = choice.step
                val fresh = if (step != null) edits.add(step.spelling)
                    else commits.add(choice.source.labels[choice.slot])
                if (fresh) add(choice)
            }
            for (choice in answers) if (choice.slot == 0) offer(choice)
            for (choice in local) {
                if (size >= 3 || choice.preview) break
                val source = choice.source as CandidateRenderState
                if (choice.step == null && source.labels[choice.slot] == source.spelling) break
                offer(choice)
            }
            for (choice in answers) if (choice.slot != 0) offer(choice)
            local.forEach(::offer)
        }
    }
}
