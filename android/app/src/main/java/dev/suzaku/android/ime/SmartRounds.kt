package dev.suzaku.android.ime

import java.text.BreakIterator
import java.util.Locale

/** A single, explicitly opened AI wheel. The owner is always the original
 * typed draft. Continuations have no editor connection and never become new
 * typing events. No autonomous loop, no resending on Back or on a swipe. */
internal class SmartRounds(
    val origin: SmartChoices,
    private val grant: AssistantAccess.Grant,
    private val send: (AssistantAccess.Grant, SmartDraft, (Long, Array<String>) -> Unit) -> Long,
    private val cancel: (Long) -> Unit,
    private val owns: () -> Boolean,
    startSlot: Int = origin.selectedIndex,
) {
    private class Frame(val page: SmartChoices, val slot: Int)
    private val undo = ArrayDeque<Frame>()
    private var request = 0L
    private var closed = false
    var page = origin
        private set
    var initialSlot = startSlot
        private set
    var round = 1
        private set
    var problem: String? = null
        private set
    val working get() = request != 0L
    val canGoBack get() = undo.isNotEmpty()
    var changed: () -> Unit = {}

    fun accepts(expected: SmartChoices) = !closed && page === expected && owns()

    fun stop() {
        val id = request
        request = 0L
        if (id != 0L) cancel(id)
        problem = null
        if (!closed) changed()
    }

    fun close() {
        closed = true
        changed = {}
        stop()
        undo.clear()
        page = origin
    }

    fun previous() {
        if (!accepts(page) || !canGoBack) return
        if (working) return stop()
        val frame = undo.removeLast()
        round--
        page = frame.page
        initialSlot = frame.slot
        problem = null
        changed()
    }

    fun more(expected: SmartChoices, slot: Int) {
        if (working || !accepts(expected)) return
        val text = expected.labels.getOrNull(slot) ?: return
        val size = text.codePointCount(0, text.length)
        val suffix = contextTail(text, size)
        val seed = SmartDraft(
            origin.draft.field, origin.draft.language, suffix, preservePrefix = true,
            workspace = origin.draft.workspace?.branch(text, suffix),
        )
        val capacity = origin.draft.capacity
        if (size >= capacity || !seed.allowed()) {
            problem = if (size >= capacity) "length" else "private"
            changed()
            return
        }
        problem = null
        request = send(grant, seed) { id, response ->
            if (id == 0L || request != id) return@send
            request = 0L
            if (!accepts(expected)) return@send
            val code = response.firstOrNull() ?: "unavailable"
            if (code != "ok") {
                problem = code
                changed()
                return@send
            }
            var overLimit = false
            val next = response.drop(1).asSequence().filter { candidate ->
                // This is already composed text, even for Chinese and Japanese.
                // Never let the model reinterpret a word in an accepted prefix.
                candidate.startsWith(suffix) && candidate.none(Char::isISOControl) &&
                    candidate.codePointCount(0, candidate.length) <= 416
            }.map { it.substring(suffix.length) }.filter { addition ->
                val sentence = addition.trim()
                when {
                    !addition.codePoints().anyMatch(Character::isLetterOrDigit) -> false
                    // A repeated complete question is especially jarring when
                    // the user has just selected it in the previous round.
                    (sentence.endsWith('?') || sentence.endsWith('？')) && suffix.contains(sentence) -> false
                    size + addition.codePointCount(0, addition.length) > capacity -> {
                        overLimit = true
                        false
                    }
                    else -> true
                }
            }.distinct().take(grant.typing.choices).map { text + it }.toList()
            if (next.isEmpty()) {
                problem = if (overLimit) "length" else "empty"
            } else {
                if (undo.size == UNDO_DEPTH) undo.removeFirst()
                undo.addLast(Frame(expected, slot))
                page = SmartChoices(origin.draft, next, continuedFrom = text.length)
                initialSlot = 0
                round++
            }
            changed()
        }
        if (!working) problem = "busy"
        changed()
    }

    companion object {
        private const val UNDO_DEPTH = 12

        // The editable suffix is bounded even when the user explicitly
        // includes a longer, read-only prefix from the writing workspace.
        fun contextTail(text: String, size: Int): String {
            if (size <= WritingContext.RECENT) return text
            val cut = text.offsetByCodePoints(text.length, -WritingContext.RECENT)
            val boundaries = BreakIterator.getCharacterInstance(Locale.ROOT).apply { setText(text) }
            val start = if (boundaries.isBoundary(cut)) cut else boundaries.following(cut)
            return if (start < 0) "" else text.substring(start)
        }
    }
}
