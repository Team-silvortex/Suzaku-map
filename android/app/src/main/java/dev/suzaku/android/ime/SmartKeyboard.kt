package dev.suzaku.android.ime

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.text.Layout
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.inputmethod.InputConnection
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.roundToInt

/** Keeps model results outside the local candidate page. A new answer cannot
 * move a local chip or substitute for the keyboard's ordinary Enter action. */
internal class SmartKeyboard(
    context: Context,
    private val owns: (SmartDraft, InputConnection) -> Boolean,
    private val review: (View, SmartChoices, Int) -> Unit,
    private val closeReview: () -> Unit,
    private val feedback: (View) -> Unit,
    private val refreshWriting: () -> Unit,
) {
    private val app = context.applicationContext
    private val handler = Handler(Looper.getMainLooper())
    private var dock: SuzakuKeyboardDock? = null
    private var strip: Strip? = null
    private var allowed = false
    private var version = -1L
    val writingGrant: Long? get() = version.takeIf {
        allowed && state.enabled && it == SmartRequests.version && it % 2L == 0L
    }
    private var connection: InputConnection? = null
    private var typed: SmartDraft? = null
    private var reviewing: SmartChoices? = null
    private var roundStatus: String? = null
    private var roundBusy = false
    private var chatMode = 0
    private var writing = false
    private var hasSpelling = false
    private var destroyed = false
    private var applying = false
    private val reload: (TypingRetune?, Long) -> Unit = ::accessChanged
    private fun accessChanged(tuning: TypingRetune?, generation: Long) {
        val owner = connection
        val spelling = typed
        if (tuning != null && version + 2 == generation && allowed && owner != null && spelling != null &&
            owns(spelling, owner)
        ) {
            closeReview()
            version = generation
            if (state.retune(tuning)) {
                if (writing) refreshWriting()
                return
            }
        }
        clear()
        state.configure(null)
        if (writing) refreshWriting()
        load()
    }

    private val state = SmartCompletions(
        schedule = { delay, run ->
            val job = Runnable { run() }
            handler.postDelayed(job, delay)
            val remove: () -> Unit = { handler.removeCallbacks(job) }
            remove
        },
        send = { grant, value, done -> SmartRequests.send(app, grant, value, done) },
        cancel = SmartRequests::cancel,
        owns = { value ->
            val owner = connection
            owner != null && allowed && version == SmartRequests.version &&
                strip?.root?.isShown == true && owns(value, owner)
        },
        changed = ::render,
    )

    init {
        SmartRequests.onAccessChanged = reload
        load()
    }

    private fun load() {
        SmartRequests.configured(app) { access, generation ->
            if (!destroyed) {
                version = generation
                state.configure(access)
                if (access != null && state.paused != SmartRequests.paused) state.togglePause()
                if (access != null && writing && allowed) typed?.let { state.edit(it, automatic = false) }
                if (writing) refreshWriting()
            }
        }
    }

    fun bind(dock: SuzakuKeyboardDock) {
        clear()
        allowed = false
        hasSpelling = false
        chatMode = 0
        writing = false
        this.dock = dock
        strip = null
    }

    fun canCarry(field: Long, editor: InputConnection, value: String): Boolean =
        !writing && connection === editor && typed?.field == field && typed?.spelling == value &&
            allowed && state.canSend && version == SmartRequests.version

    class Bookmark(val version: Long, val draft: SmartDraft, val preview: SmartCompletions.Preview)

    fun bookmark(): Bookmark? = typed?.takeIf { allowed && state.canSend && version == SmartRequests.version }
        ?.let { Bookmark(version, it, state.preview()) }

    fun resume(mark: Bookmark?, owner: InputConnection, target: SmartDraft? = null) {
        if (mark == null || !allowed || !state.enabled || version != mark.version ||
            version != SmartRequests.version || writing != (target != null)
        ) return
        val value = target ?: SmartDraft(mark.draft.field, mark.draft.language, mark.draft.spelling)
        if ((target != null && target !== mark.draft) || !owns(value, owner)) return
        typed = value
        connection = owner
        state.resume(value, mark.preview)
    }

    fun show(
        eligible: Boolean, chat: SuzakuChat? = null, spelling: Boolean = false,
        workspace: WritingDraft? = null, editor: InputConnection? = null,
    ) {
        val mode = when {
            chat == null -> 0
            chat.pending != 0L -> R.string.keyboard_chat_busy
            chat.grant != null -> R.string.keyboard_chat
            else -> R.string.keyboard_local
        }
        val changed = writing != (workspace != null) || (workspace != null && typed !== workspace.seed)
        if (!changed && allowed == eligible && mode == chatMode && spelling == hasSpelling) return
        chatMode = mode
        hasSpelling = spelling
        val stop = allowed && !eligible
        allowed = eligible
        writing = workspace != null
        if (changed) {
            closeReview()
            val seed = workspace?.seed
            typed = seed
            connection = editor.takeIf { seed != null }
            if (seed != null && allowed) state.edit(seed, automatic = false) else state.clear()
        } else if (stop) {
            closeReview()
            state.interrupt()
        }
        render()
    }

    fun changeLanguage(language: String) {
        val previous = typed ?: return
        closeReview()
        val updated = SmartDraft(previous.field, language, previous.spelling)
        typed = updated
        state.edit(updated, automatic = false)
    }

    /** The old star must not be actionable between closing chat and the
     * worker publishing the new grant. Only model actions pause here. */
    fun applyLevel(previous: AssistantAccess.Grant, level: SmartLevel, sender: AssistantAccess.Grant?): Boolean {
        if (applying || destroyed) return false
        applying = true
        state.interrupt()
        byokWorker.execute {
            val ok = runCatching { AssistantAccess.smart(app).tune(previous, level, sender) }.isSuccess
            // The access observer's update is queued on this same looper
            // before this post. A failed compare-and-set has no such update.
            handler.post {
                if (destroyed) return@post
                applying = false
                render()
                val notice = if (ok) app.getString(R.string.tune_applied, app.getString(level.label))
                    else app.getString(R.string.tune_stale)
                android.widget.Toast.makeText(app, notice, android.widget.Toast.LENGTH_SHORT).show()
            }
        }
        return true
    }

    /** Backspace can dismiss a pending answer but never starts a generation.
     * A restored, pasted or dictated draft cannot become authorized just by
     * adding or deleting a character at the end. */
    fun edit(field: Long, owner: InputConnection, language: String, previous: String, text: String, insert: Boolean) {
        // A key can arrive after the worker starts (or finishes) the write
        // but before the main thread sees the change. Keep tracking local
        // edits during this one transition. Dispatch stays disabled until
        // accessChanged checks the new grant and the live field together.
        val generation = SmartRequests.version
        val awaitingTune = applying && generation - version in 1L..2L
        if (!state.enabled || !allowed || text.isEmpty() || (version != generation && !awaitingTune) ||
            (previous.isNotEmpty() && (connection !== owner || typed?.field != field || typed?.spelling != previous))
        ) return clear()
        closeReview()
        connection = owner
        val value = SmartDraft(field, language, text)
        typed = value
        state.edit(value, automatic = insert && !applying)
    }

    fun clear() {
        closeReview()
        val wasLocal = typed != null && !state.canSend
        connection = null
        typed = null
        state.clear()
        if (wasLocal) render()
    }

    fun accepts(source: SmartChoices) = state.accepts(source)

    fun rounds(source: SmartChoices, slot: Int) = state.rounds(source, slot)

    fun roundProgress(value: SmartRounds) {
        if (value.origin !== reviewing) return
        val context = dock?.context ?: return
        val error = value.problem
        roundBusy = value.working
        roundStatus = when {
            error == "length" -> context.getString(R.string.round_limit)
            error == "private" -> context.getString(R.string.smart_private)
            error == "timeout" -> context.getString(R.string.round_timeout)
            error == "unavailable" -> context.getString(R.string.round_offline)
            error == "empty" -> context.getString(R.string.round_empty)
            error != null -> context.getString(smartError(error))
            value.working -> context.getString(R.string.round_wait, value.round + 1)
            value.round > 1 && !value.page.item.grouped -> context.getString(R.string.round_added, value.round)
            value.round > 1 -> context.getString(R.string.round_number, value.round)
            else -> null
        }
        if (dock?.geometry?.compact == true && error != null) {
            android.widget.Toast.makeText(context, roundStatus, android.widget.Toast.LENGTH_SHORT).show()
        }
        render()
    }

    fun reviewing(source: SmartChoices?) {
        if (reviewing === source) return
        reviewing = source
        roundStatus = null
        roundBusy = false
        render()
    }

    fun destroy() {
        destroyed = true
        if (SmartRequests.onAccessChanged === reload) SmartRequests.onAccessChanged = null
        clear()
        strip = null
        dock = null
    }

    private fun render() {
        dock?.let { view ->
            val tier = state.level?.label ?: R.string.keyboard_custom
            when {
                chatMode != 0 -> view.showMode(chatMode)
                !allowed || !state.enabled -> view.showMode(R.string.keyboard_local)
                state.paused -> view.showMode(R.string.keyboard_pause)
                state.loading || roundBusy -> view.showMode(R.string.keyboard_request, tier)
                localOnly() -> view.showMode(R.string.keyboard_local)
                state.needsAttention -> view.showMode(R.string.keyboard_issue)
                writing || state.tapOnly || state.manualOnly -> view.showMode(R.string.keyboard_tap, tier)
                else -> view.showMode(R.string.keyboard_auto, tier)
            }
        }
        if (allowed && state.enabled && strip == null) dock?.let { strip = Strip(it) }
        strip?.bind()
    }

    // Pasted and restored drafts can have text but no authorized typing
    // session. Avoid suggesting that these drafts are available to send.
    private fun localOnly() = (typed != null || hasSpelling) && !state.canSend

    private inner class Strip(private val host: SuzakuKeyboardDock) {
        private val compact = host.geometry.compact
        private val parent = host.findViewById<LinearLayout>(if (compact) R.id.candidateBar else R.id.imePanel)
        val root = LayoutInflater.from(host.context).inflate(R.layout.smart_strip, parent, false)
        private val row = root.findViewById<LinearLayout>(R.id.smartRow)
        private val others = listOf(R.id.smartSecond, R.id.smartThird).map { root.findViewById<TextView>(it) }
        private val action = root.findViewById<View>(R.id.smartAction)
        private val icon = root.findViewById<ImageView>(R.id.smartIcon)
        private val text = root.findViewById<TextView>(R.id.smartText)
        private val count = root.findViewById<TextView>(R.id.smartCount)
        private val pause = root.findViewById<ImageButton>(R.id.smartPause)
        private var lastAction: Any? = null
        private var lastDraft: SmartDraft? = null
        private var lastVersion = -1L
        private var preview: SmartChoices? = null

        init {
            if (compact) {
                root.layoutParams.width = (44 * root.resources.displayMetrics.density).roundToInt()
                text.visibility = View.GONE
                count.visibility = View.GONE
                pause.visibility = View.GONE
            }
            parent.addView(root, if (compact) 1 else 0)
            action.setOnClickListener {
                if (strip !== this || applying || !it.isShown || version != SmartRequests.version) return@setOnClickListener
                val choices = state.choices
                if (choices != null) {
                    if (state.accepts(choices)) review(it, choices, choices.selectedIndex)
                } else {
                    feedback(it)
                    state.trigger()
                    SmartRequests.paused = state.paused
                }
            }
            action.setOnLongClickListener { toggle(it); true }
            pause.setOnClickListener(::toggle)
            if (!compact) row.addOnLayoutChangeListener { _, left, _, right, _, oldLeft, _, oldRight, _ ->
                if (right - left != oldRight - oldLeft && preview != null) layoutChoices()
            }
        }

        // Make the whole ranked list visible if it fits. A long answer keeps
        // the full rail and the wheel. Never skip a wider, higher ranked row
        // to squeeze a shorter suggestion beside it.
        private fun layoutChoices() {
            val page = preview
            val labels = page?.labels.orEmpty()
            val inline = if (labels.size in 2..3 && !compact && row.width > 0) {
                val mode = host.findViewById<View>(R.id.toolPanel).layoutParams as LinearLayout.LayoutParams
                var total = mode.width + mode.leftMargin + mode.rightMargin +
                    Layout.getDesiredWidth(labels.first(), text.paint).toDouble()
                for (slot in 1 until labels.size) {
                    val button = others[slot - 1]
                    val params = button.layoutParams as LinearLayout.LayoutParams
                    val width = Layout.getDesiredWidth(labels[slot], button.paint) +
                        button.compoundPaddingLeft + button.compoundPaddingRight
                    total += maxOf(width.toDouble(), button.minWidth.toDouble()) + params.marginStart
                }
                total + 20 * row.resources.displayMetrics.density <= row.width
            } else false
            count.visibility = if (page != null && !compact && !inline) View.VISIBLE else View.GONE
            others.forEachIndexed { index, button ->
                button.cancelPendingInputEvents()
                button.isPressed = false
                val slot = index + 1
                if (inline && page != null && slot < labels.size) {
                    button.text = labels[slot]
                    button.contentDescription = root.context.getString(R.string.smart_ranked, slot + 1, labels.size, labels[slot])
                    button.setOnClickListener {
                        if (strip === this && !applying && it.isShown && preview === page && state.accepts(page)) {
                            review(it, page, slot)
                        }
                    }
                    button.visibility = View.VISIBLE
                } else {
                    button.visibility = View.GONE
                    button.text = null
                    button.contentDescription = null
                    button.setOnClickListener(null)
                }
            }
            if (page != null) action.contentDescription = if (inline) {
                root.context.getString(R.string.smart_ranked, 1, labels.size, labels.first())
            } else {
                root.resources.getQuantityString(R.plurals.smart_review, labels.size, labels.size, labels.first())
            }
        }

        private fun toggle(source: View) {
            if (strip !== this || applying || !source.isShown || version != SmartRequests.version) return
            feedback(source)
            closeReview()
            state.togglePause()
            SmartRequests.paused = state.paused
        }

        fun bind() {
            val show = allowed && state.enabled
            host.placeControl(if (show && !compact) row else null)
            root.visibility = if (show) View.VISIBLE else View.GONE
            val result = state.choices
            val expanded = result != null && result === reviewing
            val label = when {
                !show -> ""
                applying -> root.context.getString(R.string.tune_applying)
                state.paused -> root.context.getString(R.string.smart_paused)
                state.loading -> root.context.getString(R.string.smart_wait)
                expanded -> roundStatus ?: root.context.getString(when {
                    typed?.workspace?.fullFor != null -> R.string.writing_full_review
                    result?.item?.grouped == true -> R.string.smart_slide
                    else -> R.string.smart_fold
                })
                result != null -> result.preview()
                state.problem != null -> root.context.getString(smartError(state.problem))
                localOnly() -> root.context.getString(R.string.smart_private)
                writing && typed == null -> root.context.getString(R.string.smart_tap_idle)
                writing -> {
                    val draft = checkNotNull(typed)
                    val action = when {
                        draft.workspace?.fullFor != null -> R.plurals.writing_full_request
                        draft.preservePrefix -> R.plurals.writing_continue
                        else -> R.plurals.writing_convert
                    }
                    val size = draft.excerptSize
                    root.resources.getQuantityString(action, size, size)
                }
                typed == null -> root.context.getString(if (state.tapOnly) R.string.smart_tap_idle else R.string.smart_idle)
                state.manualOnly -> root.context.getString(R.string.smart_manual)
                else -> root.context.getString(R.string.smart_now)
            }
            val identity = if (expanded) label else result ?: label
            if (lastAction == identity && lastDraft === typed && lastVersion == version) return
            lastAction = identity
            lastDraft = typed
            lastVersion = version
            action.cancelPendingInputEvents()
            action.isPressed = false
            action.isEnabled = !applying
            pause.isEnabled = !applying
            action.isClickable = !applying && (state.canSend || state.paused)
            action.setBackgroundResource(if (result == null) R.drawable.tool_button_bg else R.drawable.candidate_chip_primary)
            icon.setImageResource(when {
                state.paused -> R.drawable.ic_smart_play
                state.loading -> R.drawable.ic_smart_stop
                else -> R.drawable.ic_smart_spark
            })
            if (compact) icon.alpha = if (result == null) 0.7f else 1f
            text.text = label
            if (!compact) {
                val previewing = result != null && !expanded
                icon.visibility = if (result != null) View.GONE else View.VISIBLE
                text.gravity = if (result != null) Gravity.CENTER else Gravity.CENTER_VERTICAL
                // A status can wrap without moving the keys. Suggestions
                // use one fixed font size for the fit test and the preview.
                if (previewing && text.maxLines != 1) {
                    text.setAutoSizeTextTypeWithDefaults(TextView.AUTO_SIZE_TEXT_TYPE_NONE)
                    text.maxLines = 1
                    text.textSize = 15f
                } else if (!previewing && text.maxLines != 2) {
                    text.maxLines = 2
                    text.setAutoSizeTextTypeUniformWithConfiguration(11, 15, 1, android.util.TypedValue.COMPLEX_UNIT_SP)
                }
            }
            count.text = if (result == null || expanded) "" else root.context.getString(R.string.smart_count, result.labels.size)
            val next = result?.takeIf { show && !expanded }
            if (next == null) action.contentDescription = label
            if (preview !== next) {
                preview = next
                layoutChoices()
            }
            pause.setImageResource(if (state.paused) R.drawable.ic_smart_play else R.drawable.ic_smart_pause)
            pause.contentDescription = root.context.getString(if (state.paused) R.string.smart_resume else R.string.smart_pause)
        }
    }
}

internal fun smartError(code: String?) = when (code) {
    "config" -> R.string.smart_config
    "denied" -> R.string.smart_denied
    "rate", "quota" -> R.string.smart_rate
    "profile" -> R.string.smart_profile
    "timeout" -> R.string.smart_timeout
    "invalid" -> R.string.smart_invalid
    "length" -> R.string.writing_no_room
    "empty" -> R.string.smart_empty
    "busy" -> R.string.smart_busy
    "cancelled" -> R.string.smart_cancelled
    else -> R.string.smart_unavailable
}
