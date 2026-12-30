package dev.suzaku.android.ime

/** Untrusted data only. No action can read a field, send, switch apps or
 * commit. Both local commands and model proposals have passed Lese preparation. */
internal sealed interface ChatPlan {
    class Replace(val text: String) : ChatPlan
    class Append(val text: String) : ChatPlan
    class Language(val language: SuzakuInputLanguage) : ChatPlan
    class Page(val delta: Int) : ChatPlan
    sealed interface Settings : ChatPlan
    class Tune(val level: SmartLevel) : Settings
    object Clear : ChatPlan

    companion object {
        fun parse(data: Array<String>): ChatPlan? {
            if (data.firstOrNull() == "settings") return KeyboardChange.Batch.parse(data)
            if (data.size != 2) return null
            val value = data[1]
            return when (data[0]) {
                "language" -> SuzakuInputLanguage.entries.firstOrNull { it.code == value }?.let { Language(it) }
                "tune" -> SmartLevel.entries.firstOrNull { it.code == value }?.let { Tune(it) }
                "next" -> if (value.isEmpty()) Page(1) else null
                "previous" -> if (value.isEmpty()) Page(-1) else null
                "clear" -> Clear.takeIf { value.isEmpty() }
                "replace", "append" -> {
                    if (value.isBlank() || value.codePointCount(0, value.length) > 256 ||
                        value.any(Char::isISOControl)) return null
                    if (data[0] == "replace") Replace(value) else Append(value)
                }
                else -> KeyboardChange.parse(data[0], value)
            }
        }
    }
}

/** A second composition, never a view of the application draft. Only the
 * owning IME can apply a reviewed plan to its still-current editor. */
internal class SuzakuChat(
    initial: SuzakuLanguagePair,
    numberRow: Boolean,
    private val lookup: InlineLookup = SuzakuNativeBridge::nativeAssistantPage,
    private val parse: (String) -> Array<String>? = SuzakuNativeBridge::nativeAssistantCommand,
    private val stop: (Long) -> Unit = AssistantRequests::cancel,
    private val readPreferences: () -> KeyboardPreferences = { KeyboardPreferences() },
    private val settingsOnly: Boolean = false,
    checkLevel: Boolean = false,
) : InlineDraft {
    // Pin a fresh snapshot for each explicit request, never when its result
    // arrives. A thumb can switch sides without leaving this conversation.
    var preferences = readPreferences()
        private set
    override val keyboard = SuzakuKeyboardState().apply { setNumberRowEnabled(numberRow) }
    override var languages = initial
        private set
    private var confirmed = ""
    private var spelling = ""
    override val text get() = confirmed + spelling
    val command get() = text.trimStart().startsWith('/')
    private val exchanges = mutableListOf<Pair<String, String>>()
    var answer: String? = null
        private set
    var question: String? = null
        private set
    var notice: Int? = if (checkLevel) R.string.tune_check else null
        private set
    var plan: ChatPlan? = null
        private set
    var pending = 0L
        private set
    var grant: AssistantAccess.Grant? = null
    // Snapshot from opening this particular conversation. Neither the model
    // nor an old Apply button may replace it with a fresher grant.
    var typing: AssistantAccess.Grant? = null
    fun tuning(plan: ChatPlan.Tune): ByokProfile? = typing?.takeUnless { checking }
        ?.let(ByokProfile::from)?.tune(plan.level)

    // The button and the final review use the same local preview. The IME
    // must still check the live field and preferences before applying it.
    fun changesSettings(proposal: ChatPlan.Settings) = when (proposal) {
        is KeyboardChange -> proposal.preview(preferences) != preferences
        is ChatPlan.Tune -> tuning(proposal)?.let { it != typing?.let(ByokProfile::from) } == true
    }

    var checking = false
    class Dictation(val recipient: AssistantAccess.Grant?, val finish: () -> Unit, val cancel: () -> Unit) {
        var phase = SuzakuVoicePhase.STARTING
        var partial = ""
    }
    var dictation: Dictation? = null
        private set
    val directQuestion get() = grant?.directVoice == true && text.isEmpty()

    fun listen(finish: () -> Unit, cancel: () -> Unit): Dictation? {
        if (pending != 0L || checking || command || dictation != null || showCommands) return null
        notice = null
        return Dictation(grant, finish, cancel).also { dictation = it }
    }

    fun stopDictation() {
        val old = dictation ?: return
        dictation = null
        old.cancel()
    }

    /** A partial only affects the preview. A spoken slash command never
     * executes or goes to a provider. Mixing typing and voice always requires
     * a separate Send, even when hands-free questions are enabled. */
    fun hear(turn: Dictation, update: VoiceUpdate): Boolean {
        if (turn !== dictation) return false
        if (grant != turn.recipient || checking || pending != 0L) {
            stopDictation()
            return false
        }
        turn.phase = update.phase
        when (update.phase) {
            SuzakuVoicePhase.ERROR -> {
                dictation = null
                // The error replaces the review text. It must not leave
                // an Apply action for a proposal the user can no longer see.
                plan = null
                notice = update.error ?: R.string.voice_failed
            }
            SuzakuVoicePhase.READY -> {
                dictation = null
                plan = null
                val value = update.transcript.trim()
                if (value.isBlank() || value.startsWith('/') || value.any(Char::isISOControl)) {
                    notice = R.string.voice_invalid
                    return false
                }
                val send = directQuestion
                val separator = if (language == SuzakuInputLanguage.ENGLISH &&
                    text.lastOrNull()?.isLetterOrDigit() == true && value.first().isLetterOrDigit()) " " else ""
                return edit(text + separator + value, "") && send && !command
            }
            else -> if (update.transcript.isNotBlank()) turn.partial = update.transcript
        }
        return false
    }

    var showCommands = false
        private set
    override var snapshot = SuzakuImeRenderSnapshot.EMPTY
        private set

    private fun refresh() {
        snapshot = if (command) SuzakuImeRenderSnapshot.EMPTY else lookup.readPage(language.code, spelling)
    }

    override fun switchLanguage(next: SuzakuInputLanguage) {
        if (language == next) return
        stopDictation()
        languages = languages.select(next)
        refresh()
    }

    fun cancel() {
        stopDictation()
        val id = pending
        pending = 0L
        if (id != 0L) {
            stop(id)
            notice = R.string.assistant_cancelled
        }
    }

    private fun edit(prefix: String, suffix: String): Boolean {
        notice = null
        cancel()
        plan = null
        showCommands = false
        if ((prefix + suffix).codePointCount(0, prefix.length + suffix.length) > 1024) {
            notice = R.string.assistant_limit
            return false
        }
        confirmed = prefix
        spelling = suffix
        refresh()
        return true
    }

    override fun type(value: String) = edit(confirmed, spelling + value)
    // The settings page owns a normal text field. Android handles composing
    // there. Only the explicitly submitted question becomes a chat turn.
    fun editQuestion(value: String): Boolean {
        check(settingsOnly)
        if (value == text) {
            if (notice == R.string.assistant_limit) notice = null
            return true
        }
        return edit(value, "")
    }
    override fun backspace() = if (spelling.isNotEmpty()) edit(confirmed, dropLastTextElement(spelling))
        else edit(dropLastTextElement(confirmed), "")

    // Finalize a phonetic segment without ever pressing Send on the app.
    fun finishSegment() = edit(text, "")

    override fun candidate(intent: CandidateIntent): Boolean {
        if (intent.target.language != language.code || !intent.target.matches(snapshot)) return false
        stopDictation()
        return when (intent) {
            is CandidateIntent.Choose -> intent.slot in snapshot.candidateLabels.indices &&
                edit(confirmed + intent.text, "")
            is CandidateIntent.TurnPage -> {
                snapshot = lookup.neighbor(intent) ?: return false
                true
            }
        }
    }

    fun clear() {
        cancel()
        confirmed = ""
        spelling = ""
        exchanges.clear()
        answer = null
        question = null
        plan = null
        notice = null
        showCommands = false
        refresh()
    }

    fun commands() {
        if (pending != 0L) return
        stopDictation()
        plan = null
        notice = null
        showCommands = !showCommands
    }

    fun rejectPlan() {
        if (plan is KeyboardChange.Batch) exchanges.clear()
        notice = when (plan) {
            is KeyboardChange -> R.string.keyboard_change_stale
            is ChatPlan.Tune -> R.string.tune_stale
            else -> R.string.assistant_failed
        }
        plan = null
    }

    fun dismissChange() {
        val current = plan
        if (current is ChatPlan.Settings) {
            // A rejected group is no longer pending. Never carry its
            // synthetic "awaiting review" message into a later request.
            if (current is KeyboardChange.Batch) exchanges.clear()
            plan = null
            notice = when {
                current is KeyboardChange -> R.string.keyboard_change_kept
                answer != null -> null
                else -> R.string.tune_kept
            }
        }
    }

    fun previewCommand(value: String) {
        if (pending != 0L) return
        showCommands = false
        plan = if (value.startsWith('/')) parse(value)?.let { ChatPlan.parse(it) } else null
        if (settingsOnly && plan !is KeyboardChange) plan = null
        if (plan is KeyboardChange) preferences = readPreferences()
        notice = if (plan == null) R.string.assistant_command_unknown else null
    }

    fun reviewText(value: String) {
        if (pending != 0L) return
        showCommands = false
        plan = if (value.isNotBlank() && value.codePointCount(0, value.length) <= 1024 &&
            value.none { it.isISOControl() && it != '\n' && it != '\t' }) ChatPlan.Replace(value) else null
        notice = if (plan == null) R.string.assistant_review_long else null
    }

    fun send(start: (AssistantAccess.Grant, Array<String>) -> Long) {
        if (pending != 0L || checking || dictation != null || text.isBlank()) return
        showCommands = false
        if (command) return previewCommand(text)
        val recipient = grant
        if (recipient == null) {
            if (settingsOnly) notice = R.string.assistant_off else reviewText(text)
            return
        }
        preferences = readPreferences()
        plan = null
        notice = null
        val turns = exchanges.toMutableList()
        while (turns.sumOf { it.first.toByteArray().size + it.second.toByteArray().size } +
            text.toByteArray().size > 16384 && turns.isNotEmpty()) turns.removeAt(0)
        pending = start(recipient, (turns.flatMap { listOf(it.first, it.second) } + text).toTypedArray())
        if (pending == 0L) notice = R.string.assistant_draining
    }

    fun receive(id: Long, response: Array<String>): Boolean {
        if (id == 0L || pending != id) return false
        pending = 0L
        notice = when (response.firstOrNull()) {
            "ok" -> null
            "quota" -> R.string.assistant_quota
            "rate" -> R.string.assistant_rate
            "denied" -> R.string.assistant_denied
            "invalid" -> R.string.assistant_invalid
            "timeout" -> R.string.assistant_timeout
            "length" -> R.string.assistant_limit
            "cancelled" -> R.string.assistant_cancelled
            "config" -> {
                grant = null
                exchanges.clear()
                R.string.assistant_off
            }
            else -> R.string.assistant_unavailable
        }
        if (notice != null) return true
        val proposed = if (response.size in 4..13) ChatPlan.parse(response.copyOfRange(2, response.size)) else null
        if ((response.size != 2 && (proposed == null || (settingsOnly && proposed !is KeyboardChange))) ||
            response[1].isBlank() ||
            response[1].codePointCount(0, response[1].length) > 2000) {
            notice = R.string.assistant_invalid
            return true
        }
        question = text
        // A description of a settings request is never suggested as text
        // to insert into the editor, even after dismissing the review.
        answer = response[1].takeUnless { proposed is KeyboardChange }
        // A correction like “left instead” needs the proposed values. Use
        // only the model's own validated arguments, never device state, a
        // confirmation decision or the user's offline commands.
        val reply = if (proposed is KeyboardChange.Batch) {
            proposed.steps.joinToString(", ", "Proposed settings awaiting review: ") {
                it.command().removePrefix("/")
            }
        } else response[1]
        exchanges.add(text to reply)
        if (exchanges.size > 2) exchanges.removeAt(0)
        plan = proposed
        confirmed = ""
        spelling = ""
        refresh()
        return true
    }
}
