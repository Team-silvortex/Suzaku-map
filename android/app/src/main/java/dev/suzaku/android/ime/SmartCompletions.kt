package dev.suzaku.android.ime

/** Typed input or the selected AI continuation, never surrounding text,
 * clipboard, recognizer output or assistant messages. */
internal class SmartDraft(
    val field: Long,
    val language: String,
    val spelling: String,
    // A selected segment is literal even when the original input was a reading.
    val preservePrefix: Boolean = language == "en",
    val capacity: Int = WritingContext.LIMIT,
    val workspace: WritingContext? = null,
    // Already selected in this composing span. A new edit sends only its tail.
    val confirmed: String = "",
) {
    val reading get() = spelling.removePrefix(confirmed)

    val excerptSize get() = spelling.codePointCount(0, spelling.length) +
        (workspace?.before?.let { it.codePointCount(0, it.length) } ?: 0)

    fun allowed(): Boolean {
        if (language !in LANGUAGES || spelling.isBlank() || spelling.length > 512 ||
            spelling.codePointCount(0, spelling.length) > 256 ||
            spelling.any { it.isISOControl() } || spelling.none { it.isLetter() }
        ) return false
        // Decline obvious pasted identifiers even in an ordinary text field.
        // After a language switch the accepted words still stay on device.
        // Only a quick draft in the new language's ordinary mode can carry them.
        if (confirmed.isNotEmpty() && (workspace != null || preservePrefix != (language == "en") ||
                !spelling.startsWith(confirmed) || reading.none { it.isLetter() } || containsIdentifier(reading))
        ) return false
        return workspace?.allows(spelling) ?: !containsIdentifier(spelling)
    }

    fun delayMs(): Long? {
        if (workspace != null || !allowed()) return null
        // A complete reading can be just two letters. Give both thumbs
        // time to finish a longer word, without guessing any syllables.
        val input = reading
        if (!preservePrefix && (language == "zh" || language == "ja") &&
            input.length in 2..3 && input.all { it in 'a'..'z' || it in 'A'..'Z' }
        ) return 1_000L
        val weight = input.sumOf { if (!it.isLetter()) 0L else if (it.code > 127) 2L else 1L }
        return when {
            weight < 4 -> null
            input.last().isWhitespace() || input.last() in ",，、" -> 360L
            weight < 8 -> 720L
            else -> 520L
        }
    }

    companion object {
        private val LANGUAGES = setOf("en", "zh", "ja")
        private val identifier = Regex("""(?:^|[^A-Za-z0-9])(?:sk-|Bearer\s)""", RegexOption.IGNORE_CASE)
        fun containsIdentifier(text: String) =
            text.contains('@') || text.contains("://") || identifier.containsMatchIn(text)
    }
}

internal class SmartChoices(
    val draft: SmartDraft,
    override val labels: List<String>,
    // UTF-16 offset into the locally reconstructed text, like Android Layout.
    val continuedFrom: Int = 0,
) : FanSource {
    override val selectedIndex = 0
    val item = SuzakuContinuations.alternatives(labels)
    val buttons by lazy(LazyThreadSafetyMode.NONE) {
        val parts = if (draft.language == "zh" && draft.workspace == null && SmartChoiceLayout.isConversion(this, 0))
            PinyinParts.derive(draft.spelling, labels.first(), draft.confirmed)
        else PinyinParts.NONE
        SmartChoiceLayout.buttons(this, parts)
    }

    // In the narrow preview start with the new words when the typed prefix is long.
    fun preview(): String {
        val first = labels.first()
        return if (draft.spelling.length > 10 && first.startsWith(draft.spelling)) {
            "… " + first.removePrefix(draft.spelling).trimStart()
        } else buttons.first().label
    }
}

/** Constructed only after the owner approves a tier. Carry no draft text
 * across the storage boundary. Never treat replacement consent as tuning. */
internal data class TypingRetune(val before: AssistantAccess.Grant, val after: AssistantAccess.Grant) {
    fun matches(active: AssistantAccess.Grant?): Boolean {
        if (active != before || after.epoch == before.epoch) return false
        val level = ByokProfile.from(after).level ?: return false
        val previous = ByokProfile.from(before)
        val tuned = previous.tune(level)
        return previous != tuned && after == before.copy(
            epoch = after.epoch, typing = tuned.typing, protocol = tuned.protocol,
        )
    }
}

/** Models the IME interaction, with the scheduler, network and owner checks
 * injected. Results are inert until the keyboard receives an explicit choice. */
internal class SmartCompletions(
    private val schedule: (Long, () -> Unit) -> (() -> Unit),
    private val send: (AssistantAccess.Grant, SmartDraft, (Long, Array<String>) -> Unit) -> Long,
    private val cancel: (Long) -> Unit,
    private val owns: (SmartDraft) -> Boolean,
    private val changed: () -> Unit,
    private val now: () -> Long = { System.nanoTime() / 1_000_000L },
) {
    private var pending: (() -> Unit)? = null
    private var request = 0L
    private var grant: AssistantAccess.Grant? = null
        set(value) {
            field = value
            level = value?.let { ByokProfile.from(it).level }
        }
    var level: SmartLevel? = null
        private set
    private var draft: SmartDraft? = null

    val enabled get() = grant != null
    val tapOnly get() = grant?.typing?.automatic == false
    val loading get() = request != 0L
    val scheduled get() = pending != null
    val canSend get() = draft != null
    var paused = false
        private set
    // An edit made while paused belongs to this spelling. One more keystroke
    // after resuming must not silently send the paused part of the draft.
    var manualOnly = false
        private set
    var choices: SmartChoices? = null
        private set
    var problem: String? = null
        private set
    // A valid response with nothing that fits leaves the chosen mode usable.
    val needsAttention get() = problem != null && problem != "empty" && problem != "length"
    // No timer retries the same request. Only later edits can end a transient
    // cooldown. Configuration failures require manual action.
    private var blocked: String? = null
    private var resumeAt = 0L

    fun configure(access: AssistantAccess.Grant?) {
        if (grant == access) return
        retire()
        draft = null
        manualOnly = false
        blocked = null
        grant = access
        changed()
    }

    /** Reuse only the still-owned spelling. Retire previews and timers, keep
     * pause/cooldown boundaries and wait for a new gesture or edit. */
    fun retune(change: TypingRetune): Boolean {
        if (!change.matches(grant)) return false
        retire()
        grant = change.after
        changed()
        return true
    }

    private fun retire() {
        pending?.invoke()
        pending = null
        val previous = request
        request = 0L
        if (previous != 0L) cancel(previous)
        choices = null
        problem = null
    }

    fun clear() {
        if (draft == null && pending == null && !loading && choices == null && problem == null && !manualOnly) return
        retire()
        draft = null
        manualOnly = false
        changed()
    }

    fun interrupt() {
        retire()
        changed()
    }

    /** Pausing a surface never keeps its timers, requests or click targets.
     * A return to the very same spelling may reuse the already paid response. */
    class Preview(val labels: List<String>?, val manual: Boolean)

    fun preview(displayed: SmartChoices?) =
        Preview(choices?.takeIf { it === displayed }?.labels, paused || manualOnly)

    fun resume(value: SmartDraft, preview: Preview) {
        if (!enabled || !owns(value)) return
        retire()
        // An existing composition can become eligible on the next key (for
        // example, a number followed by a letter). Keep its tap-only boundary
        // even while the spelling itself is ineligible for model requests.
        draft = value.takeIf { it.allowed() }
        manualOnly = paused || preview.manual
        if (draft != null && !paused && preview.labels != null) choices = SmartChoices(value, preview.labels)
        changed()
    }

    fun edit(value: SmartDraft, automatic: Boolean) {
        retire()
        if (paused) manualOnly = true
        draft = value.takeIf { enabled && it.allowed() }
        if (blocked != null && now() >= resumeAt) blocked = null
        val delay = if (automatic && !tapOnly && !manualOnly && blocked == null) draft?.delayMs() else null
        if (delay != null) {
            pending = schedule(delay) {
                if (draft === value && !paused && pending != null) {
                    pending = null
                    start(value)
                }
            }
        }
        if (draft != null) problem = blocked
        changed()
    }

    fun togglePause(whileComposing: Boolean = false) {
        if (!enabled) return
        retire()
        paused = !paused
        // A mode change is never permission to send the current composition,
        // even when a number or punctuation has no sendable draft yet.
        if (draft != null || whileComposing) manualOnly = true
        changed()
    }

    /** A display change is not another request. Keep an already accepted
     * answer under a fresh identity. Retire outstanding work for this draft. */
    fun changePresentation(displayed: SmartChoices?) {
        val value = draft ?: return
        val previous = choices?.takeIf { it === displayed }
        retire()
        if (previous != null && !paused) choices = SmartChoices(value, previous.labels, previous.continuedFrom)
        else manualOnly = true
        changed()
    }

    fun trigger() {
        if (!enabled) return
        if (paused) {
            togglePause()
            return
        }
        val value = draft ?: return
        val wasLoading = loading
        retire()
        if (!wasLoading) start(value) else changed()
    }

    fun workerReturned() {
        if (problem != "busy" || loading || paused || draft?.let(owns) != true) return
        // Clear only the stale status. Never schedule a retry or grant a draft.
        problem = null
        changed()
    }

    private fun start(value: SmartDraft) {
        val access = grant ?: return
        if (value !== draft || paused || !owns(value)) return clear()
        val input = if (value.confirmed.isEmpty()) value else SmartDraft(value.field, value.language, value.reading)
        request = send(access, input) { id, response ->
            if (id != 0L && request == id && draft === value && grant == access && !paused) {
                request = 0L
                if (owns(value)) complete(value, response) else clear()
            }
        }
        if (!loading) problem = "busy"
        changed()
    }

    private fun complete(value: SmartDraft, response: Array<String>) {
        val code = response.firstOrNull() ?: "unavailable"
        var exceedsRoom = false
        val labels = if (code == "ok") response.drop(1).distinct().mapNotNull {
            if (it.isBlank() || it == value.reading || it.any(Char::isISOControl) ||
                (value.preservePrefix && !it.startsWith(value.reading))
            ) return@mapNotNull null
            val result = if (value.confirmed.isEmpty()) it else value.confirmed + it
            val size = result.codePointCount(0, result.length)
            if (size > 416) return@mapNotNull null
            if (size > value.capacity) exceedsRoom = true
            result.takeIf { size <= value.capacity }
        }.take(grant?.typing?.choices ?: 0) else emptyList()
        choices = if (labels.isEmpty()) null else SmartChoices(value, labels)
        problem = when {
            choices != null -> null
            exceedsRoom -> "length"
            code == "ok" -> "empty"
            code == "cancelled" -> null
            else -> code
        }
        blocked = if (needsAttention) problem else null
        resumeAt = when (blocked) {
            "rate" -> now() + 30_000L
            "timeout", "unavailable", "invalid" -> now() + 6_000L
            else -> Long.MAX_VALUE
        }
        changed()
    }

    fun accepts(source: SmartChoices): Boolean =
        source === choices && source.draft === draft && enabled && !paused && owns(source.draft)

    fun rounds(source: SmartChoices, slot: Int = source.selectedIndex): SmartRounds? {
        val access = grant ?: return null
        if (slot !in source.labels.indices || !accepts(source)) return null
        return SmartRounds(source, access, send, cancel, { access == grant && accepts(source) }, slot)
    }
}
