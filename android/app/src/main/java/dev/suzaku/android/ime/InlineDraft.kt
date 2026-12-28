package dev.suzaku.android.ime

internal typealias InlineLookup = (language: String, reading: String, page: Int) -> Array<String>?

/** A new reading replaces the old page, even if it has no matches. */
internal fun InlineLookup.readPage(language: String, reading: String, index: Int = 0): SuzakuImeRenderSnapshot {
    if (reading.isBlank() || reading.length > 256) return SuzakuImeRenderSnapshot.EMPTY
    return this(language, reading, index)?.let(SuzakuImeRenderSnapshot::fromPage)
        ?.takeIf { it.displayText == reading && it.page == index } ?: SuzakuImeRenderSnapshot.EMPTY
}

/** After the draft has verified the current page, replace it only with a
 * complete neighbor for the same reading and page count. */
internal fun InlineLookup.neighbor(turn: CandidateIntent.TurnPage): SuzakuImeRenderSnapshot? {
    val source = turn.target
    if (!source.canTurn(turn.delta)) return null
    return readPage(source.language, source.spelling, source.page + turn.delta)
        .takeIf { it.pages == source.pages && it.candidateLabels.isNotEmpty() }
}

/** Editing shared by Write and the keyboard assistant. Neither surface
 * receives the host connection, an editor action or a way to send text. */
internal sealed interface InlineDraft {
    val text: String
    val languages: SuzakuLanguagePair
    val language get() = languages.current
    val keyboard: SuzakuKeyboardState
    val snapshot: SuzakuImeRenderSnapshot

    fun switchLanguage(next: SuzakuInputLanguage)
    fun type(value: String): Boolean
    fun backspace(): Boolean
    fun candidate(intent: CandidateIntent): Boolean

    enum class AfterKey { REDRAW, SWITCH_INPUT_METHOD }

    fun press(key: SuzakuSoftKey, multiline: Boolean): AfterKey {
        when (val effect = keyboard.press(key)) {
            is SuzakuKeyboardEffect.Insert -> type(effect.text)
            is SuzakuKeyboardEffect.CommitLiteral -> type(effect.text)
            SuzakuKeyboardEffect.Space -> type(" ")
            SuzakuKeyboardEffect.Backspace -> backspace()
            SuzakuKeyboardEffect.Enter -> when (this) {
                is WritingDraft -> finishSegment(multiline)
                is SuzakuChat -> finishSegment()
            }
            SuzakuKeyboardEffect.SwitchInputMethod -> return AfterKey.SWITCH_INPUT_METHOD
            SuzakuKeyboardEffect.KeysChanged -> Unit
        }
        // A rejected edit can still have a limit notice to show. It never
        // falls through to the app, even with an empty draft.
        return AfterKey.REDRAW
    }
}
