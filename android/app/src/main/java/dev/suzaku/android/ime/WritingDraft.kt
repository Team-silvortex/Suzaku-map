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
    confirmed: String = "",
    private val lookup: InlineLookup = SuzakuNativeBridge::nativeAssistantPage,
) : InlineDraft {
    private class Frame(val prefix: String, val reading: String, val localOnly: Boolean)
    private enum class Batch { TYPE, DELETE, STEP }
    // Only a step selected in this composition supplies a boundary. Identical
    // text typed as one reading must still be convertible as one reading.
    private var frame = Frame(
        confirmed.takeIf(original::startsWith).orEmpty(),
        original.removePrefix(confirmed),
        original.isNotEmpty() && !canShareOriginal,
    )
    private val history = ArrayDeque<Frame>()
    private var batch = Batch.STEP
    var field: Long = field
        private set

    override val keyboard = SuzakuKeyboardState().apply { setNumberRowEnabled(numberRow) }
    override var languages = initial
        private set
    override var text = original
        private set
    override var snapshot = SuzakuImeRenderSnapshot.EMPTY
        private set
    var seed: SmartDraft? = null
        private set
    // This is a per-draft decision tied to the current typing grant. Never
    // persist it as a preference or restore it from an undo frame.
    var fullFor: Long? = null
        private set
    // The text can change and change back between two draws. A local
    // draft is just as editable when it has no model request identity.
    var revision = 0L
        private set
    var checkBeforeWritingAgain = false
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

    // Retain only the author's work. A check never replays a request or
    // carries over a decision to send the whole passage.
    fun awaitWriteReport() {
        checkBeforeWritingAgain = true
        fullFor = null
        batch = Batch.STEP
        seed = buildSeed()
    }

    fun selectScope(fullGrant: Long?) {
        if (fullFor == fullGrant) return
        fullFor = fullGrant
        seed = buildSeed()
    }

    private fun refresh() {
        revision++
        text = frame.prefix + frame.reading
        if (text.isBlank()) fullFor = null
        snapshot = lookup.readPage(language.code, frame.reading)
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

    override fun type(value: String) = change(frame.prefix, frame.reading + value, Batch.TYPE)
    fun clear() = change("", "")
    fun replacesOtherSpelling(value: String) = value.isNotEmpty() && value != original
    override fun backspace() = if (frame.reading.isNotEmpty()) {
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

    override fun switchLanguage(next: SuzakuInputLanguage) {
        if (next == language) return
        languages = languages.select(next)
        batch = Batch.STEP
        refresh()
    }

    override fun candidate(intent: CandidateIntent): Boolean {
        val source = intent.target
        if (source.field != field || source.language != language.code || !source.matches(snapshot)) return false
        return when (intent) {
            is CandidateIntent.Choose -> intent.slot in source.labels.indices && change(frame.prefix + intent.text, "")
            is CandidateIntent.TurnPage -> {
                snapshot = lookup.neighbor(intent) ?: return false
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
