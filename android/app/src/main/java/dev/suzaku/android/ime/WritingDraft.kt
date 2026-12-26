package dev.suzaku.android.ime

/** Text that precedes the editable suffix in Write, never an editor read.
 * Keep only the approved excerpt. The wheel can extend one selected branch
 * without retaining the original reading or any alternative in its request. */
internal class WritingContext private constructor(val before: String, val fullFor: Long?) {
    fun branch(selection: String, suffix: String) = excerpt(before + selection, suffix, fullFor)

    fun allows(spelling: String): Boolean {
        val limit = if (fullFor == null) RECENT else LIMIT
        return before.length <= 2 * limit &&
            before.codePointCount(0, before.length) + spelling.codePointCount(0, spelling.length) <= limit &&
            before.none { it.isISOControl() && it != '\n' } &&
            !SmartDraft.containsIdentifier(before + spelling)
    }

    companion object {
        const val RECENT = 256
        const val LIMIT = 4096

        fun excerpt(text: String, suffix: String, fullFor: Long?): WritingContext {
            val size = text.codePointCount(0, text.length)
            val window = if (fullFor != null) text else SmartRounds.contextTail(text, size)
            // If a grapheme spans the cut, prefer omitting context to
            // exposing a partial character or unrelated prefix.
            val before = if (window.endsWith(suffix)) window.dropLast(suffix.length) else ""
            return WritingContext(before, fullFor)
        }
    }
}

/** In-memory long-form composition. No editor, credential, request or app text.
 * The caller owns the choice of when (and where) to insert the finished draft. */
internal class WritingDraft(
    field: Long,
    initial: SuzakuLanguagePair,
    numberRow: Boolean,
    private val original: String,
    canShareOriginal: Boolean,
    private val lookup: (String, String, Int) -> Array<String>? = SuzakuNativeBridge::nativeAssistantPage,
) {
    private class Frame(val prefix: String, val reading: String, val localOnly: Boolean)
    private enum class Batch { TYPE, DELETE, STEP }
    private var frame = Frame("", original, original.isNotEmpty() && !canShareOriginal)
    private val history = ArrayDeque<Frame>()
    private var batch = Batch.STEP
    var field: Long = field
        private set

    val keyboard = SuzakuKeyboardState().apply { setNumberRowEnabled(numberRow) }
    var languages = initial
        private set
    val language get() = languages.current
    var text = original
        private set
    var snapshot = SuzakuImeRenderSnapshot.EMPTY
        private set
    var seed: SmartDraft? = null
        private set
    // This is a per-draft decision tied to the current typing grant. Never
    // persist it as a preference or restore it from an undo frame.
    var fullFor: Long? = null
        private set
    val dirty get() = text != original
    val canUndo get() = history.isNotEmpty()
    val canInsert get() = text.isNotBlank()
    var remaining = LIMIT
        private set
    val full get() = remaining == 0
    var overflow = false
        private set

    init { refresh() }

    // Only a verified rebuild of the same editor may call this.
    // Preserve the draft and undo frames, but mint a new request identity.
    fun rebind(generation: Long) {
        field = generation
        batch = Batch.STEP
        seed = buildSeed()
    }

    fun selectScope(fullGrant: Long?) {
        if (fullFor == fullGrant) return
        fullFor = fullGrant
        seed = buildSeed()
    }

    private fun page(index: Int): SuzakuImeRenderSnapshot {
        val value = frame.reading
        if (value.isBlank() || value.length > 256) return SuzakuImeRenderSnapshot.EMPTY
        return lookup(language.code, value, index)?.let(SuzakuImeRenderSnapshot::fromPage)
            ?.takeIf { it.displayText == value && it.page == index } ?: SuzakuImeRenderSnapshot.EMPTY
    }

    private fun refresh() {
        text = frame.prefix + frame.reading
        if (text.isBlank()) fullFor = null
        snapshot = page(0)
        remaining = LIMIT - text.codePointCount(0, text.length)
        overflow = false
        seed = buildSeed()
    }

    private fun buildSeed(): SmartDraft? {
        if (text.isBlank() || frame.localOnly || SmartDraft.containsIdentifier(text)) return null
        // Convert only the unfinished reading. A completed word or a paragraph
        // is already the user's choice. Preserve its exact prefix across rounds.
        val literal = language == SuzakuInputLanguage.ENGLISH || frame.reading.isEmpty()
        val segment = if (literal) text.substringAfterLast('\n') else frame.reading
        val size = segment.codePointCount(0, segment.length)
        if (!literal && size > 256) return null
        val tail = SmartRounds.contextTail(segment, size)
        val capacity = remaining + tail.codePointCount(0, tail.length)
        if (literal && full) return null
        val context = WritingContext.excerpt(text, tail, fullFor)
        return SmartDraft(field, language.code, tail, literal, capacity, context).takeIf { it.allowed() }
    }

    private fun change(prefix: String, reading: String, kind: Batch = Batch.STEP): Boolean {
        if (prefix == frame.prefix && reading == frame.reading) return false
        if (prefix.codePointCount(0, prefix.length) + reading.codePointCount(0, reading.length) > LIMIT) {
            // An oversized choice does not use the room still available to type.
            overflow = true
            return false
        }
        if (kind == Batch.STEP || kind != batch) {
            if (history.size == 12) history.removeFirst()
            history.addLast(frame)
        }
        batch = kind
        frame = Frame(prefix, reading, frame.localOnly && (prefix.isNotEmpty() || reading.isNotEmpty()))
        refresh()
        return true
    }

    fun type(value: String) = change(frame.prefix, frame.reading + value, Batch.TYPE)
    fun clear() = change("", "")
    fun replacesOtherSpelling(value: String) = value.isNotEmpty() && value != original
    fun backspace() = if (frame.reading.isNotEmpty()) {
        change(frame.prefix, dropLastTextElement(frame.reading), Batch.DELETE)
    } else change(dropLastTextElement(frame.prefix), "", Batch.DELETE)

    fun finishSegment(newLine: Boolean) = change(if (newLine) text + "\n" else text, "")

    fun undo(): Boolean {
        if (!canUndo) return false
        frame = history.removeLast()
        batch = Batch.STEP
        refresh()
        return true
    }

    fun switchLanguage(next: SuzakuInputLanguage) {
        if (next == language) return
        languages = languages.select(next)
        batch = Batch.STEP
        refresh()
    }

    fun candidate(intent: CandidateIntent): Boolean {
        val source = intent.target
        if (source.field != field || source.language != language.code || !source.matches(snapshot)) return false
        return when (intent) {
            is CandidateIntent.Choose -> intent.slot in source.labels.indices && change(frame.prefix + intent.text, "")
            is CandidateIntent.TurnPage -> {
                val index = snapshot.page + intent.delta
                if (index !in 0 until snapshot.pages) return false
                val next = page(index)
                if (next.pages <= 0) return false
                snapshot = next
                true
            }
        }
    }

    fun adopt(expected: SmartDraft, suggestion: String): Boolean {
        if (seed !== expected || suggestion.isBlank() || suggestion.any(Char::isISOControl) ||
            (expected.preservePrefix && !suggestion.startsWith(expected.spelling))
        ) return false
        return change(text.dropLast(expected.spelling.length) + suggestion, "")
    }

    private companion object { const val LIMIT = WritingContext.LIMIT }
}
