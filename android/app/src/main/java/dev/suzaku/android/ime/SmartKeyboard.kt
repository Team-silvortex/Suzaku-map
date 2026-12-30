package dev.suzaku.android.ime

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.ViewStub
import android.view.inputmethod.InputConnection

/** The editor and layout stay in place when the user changes candidate source. */
internal class SmartKeyboard(
    context: Context,
    private val owns: (SmartDraft, InputConnection) -> Boolean,
    private val review: (View, SmartChoices, Int) -> Unit,
    private val choose: (View, SmartChoices, Int) -> Unit,
    private val selectPart: (View, SmartChoices, PinyinStep) -> Unit,
    private val syncGrid: () -> Unit,
    private val cancelPresses: (changingSource: Boolean) -> Unit,
    private val closeReview: () -> Unit,
    private val feedback: (View) -> Unit,
    private val refreshKeyboard: () -> Unit,
    private val canStart: () -> Boolean,
    private val setup: () -> Unit,
    private val tryTyping: () -> Unit,
) {
    private val app = context.applicationContext
    private val handler = Handler(Looper.getMainLooper())
    private var dock: SuzakuKeyboardDock? = null
    private var strip: Strip? = null
    private var approval: SmartApproval? = null
    val starting get() = approval != null
    private var allowed = false
    private var localPractice = false
    private var version = -1L
    private var sourceRevision = 0L
    private var preferHybrid = SmartRequests.hybridSelected(app)
    private val styleChanged: () -> Unit = {
        val next = SmartRequests.hybridSelected(app)
        if (!destroyed && next != preferHybrid) {
            preferHybrid = next
            if (allowed && state.enabled && !writing && !state.paused) {
                val visible = displayed
                prepareSourceChange()
                state.changePresentation(visible)
                refreshKeyboard()
            } else sourceRevision++ // A parked preview belongs to the previous layout too.
            render()
        }
    }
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
        val startingHere = starting && allowed && !state.enabled
        dismissApproval()
        val owner = connection
        val spelling = typed
        if (tuning != null && version + 2 == generation && allowed && owner != null && spelling != null &&
            owns(spelling, owner)
        ) {
            closeReview()
            version = generation
            if (state.retune(tuning)) {
                if (writing) refreshKeyboard()
                return
            }
        }
        if (!startingHere) clear()
        state.configure(null)
        if (allowed || writing || chatMode != 0) refreshKeyboard()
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
                dock?.isShown == true && owns(value, owner)
        },
        changed = ::render,
    )

    private val returned = state::workerReturned

    init {
        SmartRequests.observeStatus(styleChanged)
        SmartRequests.onAccessChanged = reload
        SmartRequests.onWorkerReturned = returned
        load()
    }

    private fun load() {
        SmartRequests.configured(app) { access, generation ->
            if (!destroyed) {
                version = generation
                // The first tap may race the initial read of an existing grant.
                if (access != null) dismissApproval()
                state.configure(access)
                if (access != null && state.paused != SmartRequests.localSelected(app)) state.togglePause()
                if (access != null && allowed) typed?.let {
                    // The current local spelling already existed at opt-in.
                    // Restoring it is not permission to dispatch on the next key.
                    state.resume(it, SmartCompletions.Preview(null, true))
                }
                if (allowed || writing) refreshKeyboard()
                render()
            }
        }
    }

    private fun prepareSourceChange() {
        sourceRevision++
        closeReview()
        cancelPresses(true)
    }

    fun bind(dock: SuzakuKeyboardDock) {
        clear()
        allowed = false
        localPractice = false
        hasSpelling = false
        chatMode = 0
        writing = false
        this.dock = dock
        strip = null
        val switch = dock.findViewById<View>(R.id.smartPause)
        switch.setOnLongClickListener { source ->
            if (this.dock !== dock || applying || destroyed || starting || !allowed || writing ||
                !source.isShown || !source.isAttachedToWindow || !state.enabled || localPractice ||
                version != SmartRequests.version || localOnly() || !canStart()
            ) return@setOnLongClickListener false
            feedback(source)
            // One tap always goes to Local or back to the last AI style.
            // Holding chooses the other style, never a new provider or grant.
            SmartRequests.selectHybrid(app, !preferHybrid)
            if (state.paused) {
                prepareSourceChange()
                state.togglePause()
                SmartRequests.selectLocal(app, false)
                refreshKeyboard()
            }
            true
        }
        switch.setOnClickListener { source ->
            if (this.dock !== dock || applying || destroyed || starting ||
                !source.isShown || !source.isAttachedToWindow
            ) return@setOnClickListener
            if (localPractice) {
                feedback(source)
                tryTyping()
                return@setOnClickListener
            }
            if (!allowed || !canStart()) return@setOnClickListener
            if (state.enabled && !state.paused && localNotice()) return@setOnClickListener
            feedback(source)
            when {
                !state.enabled -> {
                    cancelPresses(false)
                    val review = SmartApproval(dock, { this.dock === dock && allowed && !destroyed && canStart() },
                        ::dismissApproval, setup) {
                        // Publication and the worker result can arrive in either order.
                        if (!destroyed && state.enabled && state.paused) {
                            prepareSourceChange()
                            state.togglePause()
                            refreshKeyboard()
                        }
                    }
                    approval = review
                    review.show()
                }
                version != SmartRequests.version -> cancelPresses(false)
                else -> {
                    prepareSourceChange()
                    state.togglePause(whileComposing = typed != null)
                    SmartRequests.selectLocal(app, state.paused)
                    refreshKeyboard()
                }
            }
        }
    }

    fun dismissApproval() {
        approval?.dismiss()
        approval = null
    }

    fun canCarry(field: Long, editor: InputConnection, value: String): Boolean =
        !writing && connection === editor && typed?.field == field && typed?.spelling == value &&
            allowed && state.canSend && version == SmartRequests.version

    class Bookmark(val version: Long, val source: Long, val draft: SmartDraft, val preview: SmartCompletions.Preview) {
        fun forQuickReturn(field: Long): Bookmark {
            val value = SmartDraft(field, draft.language, draft.spelling, confirmed = draft.confirmed)
            return Bookmark(version, source, value, SmartCompletions.Preview(preview.labels, true))
        }
    }

    fun canReuse(mark: Bookmark) = !destroyed && !applying && state.enabled && !state.paused &&
        version == SmartRequests.version && version == mark.version && sourceRevision == mark.source

    // A reply may be queued behind a finger or bound to a hidden row
    // while the user browses the grid. Only carry a page they could see.
    private val displayed get() = reviewing ?: strip?.root?.drawn

    fun bookmark(): Bookmark? = typed?.takeIf { allowed && state.canSend && version == SmartRequests.version }
        ?.let { Bookmark(version, sourceRevision, it, state.preview(displayed)) }

    // Return only a displayed answer for this verified quick draft. The
    // previous network operation, timer and automatic-send right stay retired.
    fun resumeQuickDraft(mark: Bookmark, owner: InputConnection, field: Long) {
        if (mark.draft.workspace != null) return
        resume(mark.forQuickReturn(field), owner)
    }

    fun resume(mark: Bookmark?, owner: InputConnection, target: SmartDraft? = null) {
        if (mark == null || !allowed || !state.enabled || version != mark.version ||
            version != SmartRequests.version || writing != (target != null)
        ) return
        val value = target ?: SmartDraft(
            mark.draft.field, mark.draft.language, mark.draft.spelling, confirmed = mark.draft.confirmed,
        )
        if ((target != null && target !== mark.draft) || !owns(value, owner)) return
        typed = value
        connection = owner
        // A change made in Write must retire a parked quick answer too.
        // The spelling can return, but reusing it now needs a fresh request.
        state.resume(value, if (mark.source == sourceRevision) mark.preview else SmartCompletions.Preview(null, true))
    }

    fun show(
        eligible: Boolean, chat: SuzakuChat? = null, spelling: Boolean = false,
        workspace: WritingDraft? = null, editor: InputConnection? = null, practice: Boolean = false,
    ) {
        val mode = when {
            chat == null -> 0
            chat.pending != 0L -> R.string.keyboard_chat_busy
            chat.plan != null -> R.string.keyboard_review
            chat.answer != null && chat.text.isEmpty() && !chat.showCommands && chat.notice == null ->
                R.string.keyboard_reply
            chat.grant != null -> R.string.keyboard_chat
            else -> R.string.keyboard_local
        }
        val changed = writing != (workspace != null) || (workspace != null && typed !== workspace.seed)
        if (!changed && allowed == eligible && mode == chatMode && spelling == hasSpelling &&
            practice == localPractice) return
        localPractice = practice
        chatMode = mode
        hasSpelling = spelling
        val stop = allowed && !eligible
        if (stop || changed) dismissApproval()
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
        val updated = SmartDraft(previous.field, language, previous.spelling, confirmed = previous.confirmed)
        typed = updated
        state.edit(updated, automatic = false)
    }

    /** The old star must not be actionable between closing chat and the
     * worker publishing the new grant. Only model actions pause here. */
    fun applyLevel(previous: AssistantAccess.Grant, level: SmartLevel, sender: AssistantAccess.Grant?): Boolean {
        if (applying || destroyed) return false
        val report = dock?.pendingLevelNotice(level.label) ?: return false
        val previousVersion = SmartRequests.version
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
                // Do not confirm a preset already replaced by another profile.
                if (!ok || SmartRequests.version == previousVersion + 2) report(ok)
            }
        }
        return true
    }

    /** Backspace can dismiss a pending answer but never starts a generation.
     * A restored, pasted or dictated draft cannot become authorized just by
     * adding or deleting a character at the end. */
    fun edit(
        field: Long, owner: InputConnection, language: String, previous: String, text: String,
        insert: Boolean, confirmed: String, reuse: Bookmark?,
    ) {
        // A key can arrive after the worker starts (or finishes) the write
        // but before the main thread sees the change. Keep tracking local
        // edits during this one transition. Dispatch stays disabled until
        // accessChanged checks the new grant and the live field together.
        val generation = SmartRequests.version
        val awaitingTune = applying && generation - version in 1L..2L
        if (!allowed || text.isEmpty() || (state.enabled && version != generation && !awaitingTune) ||
            (previous.isNotEmpty() && (connection !== owner || typed?.field != field || typed?.spelling != previous))
        ) return clear()
        closeReview()
        connection = owner
        val value = SmartDraft(field, language, text, confirmed = confirmed)
        typed = value
        // Both selecting a word and immediately undoing it reuse a displayed
        // answer. Recheck ownership after the call into the editor. A grant
        // or source change never restores an answer from an older session.
        if (reuse != null && !insert && !writing && canReuse(reuse) &&
            field == reuse.draft.field && language == reuse.draft.language && owns(value, owner)
        ) {
            val matching = reuse.preview.labels?.filter { it.startsWith(confirmed) && it.length > confirmed.length }
            state.resume(value, SmartCompletions.Preview(matching?.ifEmpty { null }, reuse.preview.manual))
            return
        }
        // Unapproved typing stays in this editor only. Nothing reaches the
        // request scheduler until a grant exists.
        if (state.enabled) state.edit(value, automatic = insert && !applying)
    }

    fun clear() {
        dismissApproval()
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
        SmartRequests.removeStatus(styleChanged)
        if (SmartRequests.onAccessChanged === reload) SmartRequests.onAccessChanged = null
        if (SmartRequests.onWorkerReturned === returned) SmartRequests.onWorkerReturned = null
        clear()
        strip = null
        dock = null
    }

    private fun render() {
        // Do not reshuffle an unchanged spelling under the user's thumbs.
        // On release read live state again, never replay a captured answer.
        if (state.choices != null && strip?.awaitingAnswer() == true &&
            dock?.waitForRelease(::render) == true
        ) return
        dock?.let { view ->
            val tier = state.level?.label ?: R.string.keyboard_custom
            when {
                chatMode != 0 -> view.showMode(chatMode)
                !allowed || !state.enabled -> view.showMode(R.string.keyboard_local)
                state.paused -> view.showMode(R.string.keyboard_pause)
                localNotice() -> view.showMode(R.string.keyboard_local)
                preferHybrid && !writing -> view.showMode(when {
                    state.needsAttention -> R.string.hybrid_issue
                    state.tapOnly || state.manualOnly -> R.string.hybrid_tap
                    else -> R.string.hybrid_auto
                })
                state.loading || roundBusy -> view.showMode(R.string.keyboard_request, tier)
                state.needsAttention -> view.showMode(R.string.keyboard_issue)
                writing || state.tapOnly || state.manualOnly -> view.showMode(R.string.keyboard_tap, tier)
                else -> view.showMode(R.string.keyboard_auto, tier)
            }
        }
        if (allowed && state.enabled && strip == null) dock?.let { strip = Strip(it) }
        dock?.let { host ->
            val canChangeStyle = allowed && state.enabled && !writing && !localPractice && !localOnly()
            val action = when {
                localPractice -> R.string.smart_try_description
                !state.enabled -> R.string.smart_start
                state.paused && preferHybrid && canChangeStyle -> R.string.hybrid_resume
                state.paused && canChangeStyle -> R.string.ai_resume_with_hybrid
                state.paused -> R.string.smart_resume
                localNotice() -> if (writing) R.string.smart_write_local else R.string.smart_start_protected
                hybridMode -> R.string.hybrid_pause
                canChangeStyle -> R.string.ai_pause_with_hybrid
                else -> R.string.smart_pause
            }
            host.showCandidateSource(usesModel, allowed || localPractice, action, hybrid)
            host.findViewById<View>(R.id.smartPause).apply {
                isEnabled = !applying && isClickable
                isLongClickable = canChangeStyle
            }
        }
        strip?.bind()
        syncGrid()
    }

    // Pasted and restored drafts can have text but no authorized typing
    // session. Avoid suggesting that these drafts are available to send.
    private fun localOnly() = (typed != null || hasSpelling) && !state.canSend

    // A live spelling like "1" can qualify on its next letter. Show
    // the selected mode and let the user pause it before that edit.
    // Neither a protected Quick spelling nor Write can auto-send on edit.
    private fun localNotice() = localOnly() && (writing || typed == null)

    val usesModel get() = allowed && state.enabled && !state.paused && !localOnly()
    private val hybridMode get() = preferHybrid && usesModel && !writing && chatMode == 0
    val hybrid get() = hybridMode && state.canSend
    val modelOnly get() = usesModel && !hybrid

    val expandable get() = state.choices.takeIf {
        usesModel && !destroyed && !writing && !applying && reviewing == null && version == SmartRequests.version &&
            it === strip?.offered
    }

    // The full grid can still offer a clipped model answer for review.
    val foldedLead get() = expandable?.takeIf { strip?.root?.leadFits == true }

    fun firstDirect(): SmartChoices? = strip?.root?.firstDirect()?.takeIf { usesModel && state.accepts(it) }

    private inner class Strip(private val host: SuzakuKeyboardDock) {
        val root = host.findViewById<ViewStub>(R.id.smartStripStub).inflate() as SmartCandidateRail
        private var lastAction: Any? = null
        private var lastDraft: SmartDraft? = null
        private var lastVersion = -1L
        private var wasHybrid = false
        var offered: SmartChoices? = null
            private set

        fun awaitingAnswer() = (wasHybrid && hybrid || root.holdingStop) &&
            lastDraft === typed && lastVersion == version && offered == null && reviewing == null

        // The local strip preserves the browsing anchor away from the start.
        // Re-read the current offer once back at the leading edge, never
        // carry the answer that happened to arrive during that gesture.
        private fun reconcileLead() {
            if (current(root) && hybrid && !host.waitForRelease(::render)) syncGrid()
        }

        init {
            root.onLeadFitChanged = ::reconcileLead
            val neighbours = host.findViewById<SuzakuCandidateScrollView>(R.id.candidateScroll)
            neighbours.setOnScrollChangeListener { _, x, _, from, _ ->
                if (x == 0 && from != 0 && hybrid) neighbours.post { reconcileLead() }
            }
            root.onStep = { source, page, step ->
                if (current(source) && usesModel && state.accepts(page)) selectPart(source, page, step)
            }
            root.onChoice = { source, page, slot, inspect ->
                if (current(source) && state.accepts(page)) {
                    if (inspect) review(source, page, slot) else choose(source, page, slot)
                }
            }
            root.onStatus = { source ->
                if (current(source) && usesModel) {
                    val page = state.choices
                    // A response can already be ready while the user still
                    // sees Stop. Finish that action, never a fresh request.
                    if (root.showingStop) {
                        if (lastDraft === typed && lastVersion == version &&
                            (state.loading || page != null && state.accepts(page))
                        ) {
                            feedback(source)
                            state.interrupt()
                        }
                    } else if (page == null) {
                        feedback(source)
                        state.trigger()
                    } else if (page === reviewing && state.accepts(page)) closeReview()
                }
            }
        }

        private fun current(source: View) = strip === this && !applying && !destroyed &&
            source.isShown && source.isAttachedToWindow && version == SmartRequests.version

        fun bind() {
            val show = usesModel
            root.visibility = if (show) View.VISIBLE else View.GONE
            val result = state.choices.takeIf { show }
            val expanded = result != null && result === reviewing
            val label = when {
                !show -> ""
                applying -> root.context.getString(R.string.tune_applying)
                state.loading -> root.context.getString(R.string.smart_wait)
                expanded -> roundStatus ?: root.context.getString(when {
                    typed?.workspace?.fullFor != null -> R.string.writing_full_review
                    result?.item?.grouped == true -> R.string.smart_slide
                    else -> R.string.smart_fold
                })
                result != null -> result.preview()
                state.problem != null -> root.context.getString(smartError(state.problem, tapToRetry = true))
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
                hybrid && state.scheduled -> root.context.getString(R.string.hybrid_soon_hint)
                state.manualOnly -> root.context.getString(R.string.smart_manual)
                else -> root.context.getString(R.string.smart_now)
            }
            val dual = hybrid
            val identity = if (expanded) label else result ?: label
            if (lastAction == identity && lastDraft === typed && lastVersion == version && wasHybrid == dual) return
            lastAction = identity
            lastDraft = typed
            lastVersion = version
            wasHybrid = dual
            offered = result?.takeUnless { expanded }
            val short = when {
                dual && offered != null -> HybridCandidates.preview(checkNotNull(offered))
                !dual || result != null || applying -> label
                state.loading -> root.context.getString(R.string.hybrid_wait)
                state.scheduled -> root.context.getString(R.string.hybrid_soon)
                state.problem != null -> root.context.getString(R.string.hybrid_retry)
                else -> root.context.getString(R.string.hybrid_ask)
            }
            root.bind(short, offered, state.loading, !applying, state.canSend, dual, label)
        }
    }
}

internal fun smartError(code: String?, tapToRetry: Boolean = false) = when (code) {
    "config" -> R.string.smart_config
    "denied" -> R.string.smart_denied
    "rate", "quota" -> R.string.smart_rate
    "profile" -> R.string.smart_profile
    "timeout" -> R.string.smart_timeout
    "invalid" -> if (tapToRetry) R.string.smart_retry_invalid else R.string.smart_invalid
    "length" -> R.string.writing_no_room
    "empty" -> if (tapToRetry) R.string.smart_retry_empty else R.string.smart_empty
    "busy" -> R.string.smart_busy
    "cancelled" -> R.string.smart_cancelled
    else -> if (tapToRetry) R.string.smart_unavailable else R.string.smart_connection
}
