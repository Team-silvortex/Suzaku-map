package dev.suzaku.android.ime

/** Untrusted data only. No action can read a field, send, switch apps or
 * commit. Both local commands and model proposals have passed Lese preparation. */
internal sealed interface ChatPlan {
    class Replace(val text: String) : ChatPlan
    class Append(val text: String) : ChatPlan
    class Language(val language: SuzakuInputLanguage) : ChatPlan
    class Page(val delta: Int) : ChatPlan
    object Clear : ChatPlan

    companion object {
        fun parse(data: Array<String>): ChatPlan? {
            if (data.size != 2) return null
            val value = data[1]
            return when (data[0]) {
                "language" -> SuzakuInputLanguage.entries.firstOrNull { it.code == value }?.let { Language(it) }
                "next" -> if (value.isEmpty()) Page(1) else null
                "previous" -> if (value.isEmpty()) Page(-1) else null
                "clear" -> Clear.takeIf { value.isEmpty() }
                "replace", "append" -> {
                    if (value.isBlank() || value.codePointCount(0, value.length) > 256 ||
                        value.any(Char::isISOControl)) return null
                    if (data[0] == "replace") Replace(value) else Append(value)
                }
                else -> null
            }
        }
    }
}

/** A second composition, never a view of the application draft. Only the
 * owning IME can apply a reviewed plan to its still-current editor. */
internal class SuzakuChat(
    initial: SuzakuLanguagePair,
    numberRow: Boolean,
    private val lookup: (String, String, Int) -> Array<String>? = SuzakuNativeBridge::nativeAssistantPage,
    private val parse: (String) -> Array<String>? = SuzakuNativeBridge::nativeAssistantCommand,
    private val stop: (Long) -> Unit = AssistantRequests::cancel,
) {
    val keyboard = SuzakuKeyboardState().apply { setNumberRowEnabled(numberRow) }
    var languages = initial
        private set
    val language get() = languages.current
    private var confirmed = ""
    private var spelling = ""
    val text get() = confirmed + spelling
    val command get() = text.trimStart().startsWith('/')
    private val exchanges = mutableListOf<Pair<String, String>>()
    var answer: String? = null
        private set
    var question: String? = null
        private set
    var notice: Int? = null
        private set
    var plan: ChatPlan? = null
        private set
    var pending = 0L
        private set
    var grant: AssistantAccess.Grant? = null
    var checking = false
    var showCommands = false
        private set
    var snapshot = SuzakuImeRenderSnapshot.EMPTY
        private set

    private fun refresh(page: Int = 0) {
        snapshot = if (spelling.isBlank() || command || spelling.length > 256) {
            SuzakuImeRenderSnapshot.EMPTY
        } else {
            lookup(language.code, spelling, page)?.let { SuzakuImeRenderSnapshot.fromPage(it) }
                ?.takeIf { it.displayText == spelling && it.page == page } ?: SuzakuImeRenderSnapshot.EMPTY
        }
    }

    fun switchLanguage(next: SuzakuInputLanguage) {
        if (language == next) return
        languages = languages.select(next)
        refresh()
    }

    fun cancel() {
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

    fun type(value: String) = edit(confirmed, spelling + value)
    fun backspace() = if (spelling.isNotEmpty()) edit(confirmed, dropLastTextElement(spelling))
        else edit(dropLastTextElement(confirmed), "")

    // Finalize a phonetic segment without ever pressing Send on the app.
    fun finishSegment() = edit(text, "")

    fun candidate(intent: CandidateIntent): Boolean {
        if (intent.target.language != language.code || !intent.target.matches(snapshot)) return false
        return when (intent) {
            is CandidateIntent.Choose -> intent.slot in snapshot.candidateLabels.indices &&
                edit(confirmed + intent.text, "")
            is CandidateIntent.TurnPage -> {
                val page = snapshot.page + intent.delta
                if (page !in 0 until snapshot.pages) return false
                refresh(page)
                snapshot.pages > 0 && snapshot.page == page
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
        plan = null
        notice = null
        showCommands = !showCommands
    }

    fun rejectPlan() {
        plan = null
        notice = R.string.assistant_failed
    }

    fun previewCommand(value: String) {
        if (pending != 0L) return
        showCommands = false
        plan = if (value.startsWith('/')) parse(value)?.let { ChatPlan.parse(it) } else null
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
        if (pending != 0L || checking || text.isBlank()) return
        showCommands = false
        if (command) return previewCommand(text)
        val recipient = grant ?: return reviewText(text)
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
        val proposed = if (response.size == 4) ChatPlan.parse(response.copyOfRange(2, 4)) else null
        if ((response.size != 2 && proposed == null) || response[1].isBlank() ||
            response[1].codePointCount(0, response[1].length) > 2000) {
            notice = R.string.assistant_invalid
            return true
        }
        question = text
        answer = response[1]
        exchanges.add(text to response[1])
        if (exchanges.size > 2) exchanges.removeAt(0)
        plan = proposed
        confirmed = ""
        spelling = ""
        refresh()
        return true
    }
}
