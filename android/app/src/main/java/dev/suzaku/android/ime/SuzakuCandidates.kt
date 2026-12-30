package dev.suzaku.android.ime

internal enum class CandidateRenderMode {
    SECURE,
    DIRECT,
    EDITOR_WAITING,
    EDITOR_COMPLETIONS,
    EMPTY,
    NATIVE,
}

// These actions refer to the undecorated page. Display numbers and styling
// never become part of the text sent to the editor.
internal sealed interface CandidateIntent {
    val target: CandidateRenderState

    data class Choose(override val target: CandidateRenderState, val slot: Int) : CandidateIntent {
        val text: String get() = target.labels[slot]
    }

    data class TurnPage(override val target: CandidateRenderState, val delta: Int) : CandidateIntent
}

internal data class CandidateRenderState(
    val mode: CandidateRenderMode,
    val field: Long,
    val language: String,
    override val labels: List<String> = emptyList(),
    val spelling: String = "",
    override val selectedIndex: Int = -1,
    val page: Int = 0,
    val pages: Int = 0,
    // Null excludes host completions and nested editors. A nonempty prefix
    // remains literal even after switching away from Pinyin.
    val confirmed: String? = null,
) : FanSource {
    companion object {
        // A null editor list selects the ordinary keyboard path. An empty
        // editor list means the app owns completions but has none yet.
        fun present(
            snapshot: SuzakuImeRenderSnapshot,
            field: Long,
            language: String,
            secure: Boolean,
            compositionEnabled: Boolean,
            editorLabels: List<String>?,
            confirmed: String? = null,
        ): CandidateRenderState = when {
            secure -> CandidateRenderState(CandidateRenderMode.SECURE, field, language)
            editorLabels != null -> CandidateRenderState(
                if (editorLabels.isEmpty()) CandidateRenderMode.EDITOR_WAITING
                else CandidateRenderMode.EDITOR_COMPLETIONS,
                field,
                language,
                editorLabels,
            )
            !compositionEnabled -> CandidateRenderState(CandidateRenderMode.DIRECT, field, language)
            snapshot.candidateLabels.isEmpty() || snapshot.displayText.isEmpty() ->
                CandidateRenderState(CandidateRenderMode.EMPTY, field, language, spelling = snapshot.displayText,
                    confirmed = confirmed?.takeIf { it.isNotEmpty() })
            else -> CandidateRenderState(
                CandidateRenderMode.NATIVE, field, language, snapshot.candidateLabels,
                snapshot.displayText, snapshot.selectedIndex, snapshot.page, snapshot.pages,
                confirmed?.takeIf { language == "zh" || it.isNotEmpty() },
            )
        }
    }

    // Derived only when the native strip changes. Paging and checked commits
    // always use the ungrouped labels above.
    val parts by lazy(LazyThreadSafetyMode.NONE) {
        if (language != "zh" || confirmed == null || mode != CandidateRenderMode.NATIVE ||
            page != 0 || labels.isEmpty()
        ) PinyinParts.NONE
        else PinyinParts.derive(spelling, if (labels.singleOrNull() == spelling) null else labels.first(), confirmed)
    }
    val items by lazy(LazyThreadSafetyMode.NONE) { SuzakuContinuations.items(this) }

    /** Keep the native slots intact. Only a complete new word after an
     * exact, multiword draft can be shown by its ending alone. */
    fun spellingPair(): SpellingPair? {
        if (page != 0 || spelling.isEmpty() || items.size < 2 || parts.steps.isNotEmpty() ||
            items[0].preview || items[1].preview || items[0].label != spelling
        ) return null
        val next = items[1].label
        if (' ' in spelling && next.length > spelling.length && next.startsWith(spelling) &&
            (spelling.last() == ' ' || next[spelling.length] == ' ') &&
            next.none { it.isISOControl() } &&
            (spelling.length until next.length).any { next[it].isLetterOrDigit() }
        ) return SpellingPair(next.length - spelling.length)
        return if (pages == 1 && items.size == 2) SpellingPair() else null
    }

    val hasActivity get() = labels.isNotEmpty() || spelling.isNotEmpty()
    val showPager get() = mode == CandidateRenderMode.NATIVE && pages > 1
    val hasPrevious get() = showPager && page > 0
    val hasNext get() = showPager && page < pages - 1

    // A new spelling invalidates presses even when its suggestions are unchanged.
    // The scroll anchor, in contrast, may follow a surviving label while typing.
    fun sharesPage(other: CandidateRenderState?) = other != null &&
        field == other.field && language == other.language && mode == other.mode && page == other.page &&
            confirmed == other.confirmed

    fun sameTargets(other: CandidateRenderState?) = other != null && sharesPage(other) &&
        spelling == other.spelling && pages == other.pages && labels == other.labels

    fun matches(snapshot: SuzakuImeRenderSnapshot) = mode == CandidateRenderMode.NATIVE &&
        spelling == snapshot.displayText && page == snapshot.page &&
        pages == snapshot.pages && labels == snapshot.candidateLabels

    fun choose(slot: Int): CandidateIntent.Choose? =
        if (mode == CandidateRenderMode.NATIVE && slot in labels.indices) CandidateIntent.Choose(this, slot)
        else null

    fun canTurn(delta: Int) = (delta == -1 && hasPrevious) || (delta == 1 && hasNext)

    fun turnPage(delta: Int): CandidateIntent.TurnPage? =
        if (canTurn(delta)) CandidateIntent.TurnPage(this, delta) else null
}

/** A zero ending length requires the entire second label to fit. */
internal data class SpellingPair(val endingLength: Int = 0)
