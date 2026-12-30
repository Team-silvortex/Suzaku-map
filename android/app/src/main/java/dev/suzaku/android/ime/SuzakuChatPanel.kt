package dev.suzaku.android.ime

import android.graphics.Typeface
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.roundToInt

/** Inline, entirely inside the IME window. No EditText, window focus transfer
 * or secondary input connection. Controls belong to one chat and review. */
internal class SuzakuChatPanel(
    dock: SuzakuKeyboardDock,
    val chat: SuzakuChat,
    private val replacesDraft: Boolean,
    private val active: () -> Boolean,
    private val feedback: (View) -> Unit,
    private val refresh: () -> Unit,
    private val submit: () -> Unit,
    private val listen: () -> Unit,
    private val applyPlan: (ChatPlan) -> Unit,
    private val expand: (Boolean) -> Unit,
) {
    private val context = dock.context
    private val compact = dock.geometry.compact
    private val side = dock.geometry.sideAssistant
    private val drawerHeight = dock.geometry.drawerHeight
    private fun px(dp: Int) = (context.resources.displayMetrics.density * dp).roundToInt()
    private fun label(id: Int, vararg values: Any) = context.getString(id, *values)

    val root = LinearLayout(context).apply {
        id = R.id.assistantPanel
        orientation = LinearLayout.VERTICAL
        setBackgroundResource(R.drawable.gboard_compose_surface)
        setPadding(px(5), px(3), px(5), px(3))
        importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        isSaveEnabled = false
    }
    private val result = TextView(context).apply {
        id = R.id.assistantResult
        textSize = 15f
        setTextColor(context.skinColor(R.attr.skinInk))
        setPadding(px(6), px(3), px(6), px(3))
        gravity = Gravity.CENTER_VERTICAL
        isSaveEnabled = false
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        setOnClickListener {
            if (active() && isShown) setExpanded(!expanded)
        }
    }
    private val messageSize = result.textSize
    private var fitLocalText = false
    private val scroll = object : ScrollView(context) {
        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            // A five-change card can push the space bar off a short screen.
            // Reserve the keys and editor. Keep fixed side panels unchanged.
            val limit = px(resources.configuration.screenHeightDp / 3)
            val spec = if (fitLocalText && !side && MeasureSpec.getMode(heightMeasureSpec) == MeasureSpec.AT_MOST &&
                limit in 1 until MeasureSpec.getSize(heightMeasureSpec)) {
                MeasureSpec.makeMeasureSpec(limit, MeasureSpec.AT_MOST)
            } else heightMeasureSpec
            super.onMeasure(widthMeasureSpec, spec)
            if (!fitLocalText || measuredWidth == 0 || measuredHeight == 0) return
            // Short commands and local decisions should fit without scrolling.
            // Never shrink a model reply, expanded help or the user's question.
            val floor = px(14).toFloat()
            while (result.measuredHeight > measuredHeight && result.textSize > floor) {
                val scaled = result.textSize * measuredHeight / result.measuredHeight
                val size = maxOf(floor, minOf(scaled, result.textSize - 1f))
                result.setTextSize(TypedValue.COMPLEX_UNIT_PX, size)
                super.onMeasure(widthMeasureSpec, spec)
            }
        }
    }.apply {
        isSaveEnabled = false
        isFillViewport = true
        addView(result)
    }
    private val controls = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
    }
    // On a short phone without a side pane, Commands has only two actions.
    // Share that row with the hint instead of hiding it or pushing keys down.
    private val shortLine = if (dock.geometry.compactCommands) LinearLayout(context).apply {
        orientation = LinearLayout.VERTICAL
        isBaselineAligned = false
    } else null
    private val choices = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
    }
    private val commands = HorizontalScrollView(context).apply {
        id = R.id.assistantChoices
        isHorizontalScrollBarEnabled = false
        visibility = View.GONE
        addView(choices)
    }
    // The readback, presets and any approval belong to this visit. A later
    // settings change cannot silently grant this card a new editing baseline.
    private val typingVersion = SmartRequests.version
    val levelCurrent get() = typingVersion % 2L == 0L && typingVersion == SmartRequests.version
    private val levelKeys = mutableListOf<Button>()
    private var commandProfile: ByokProfile? = null
    var expanded = false
        private set
    private var currentControls: List<Any?>? = null
    private var renderedDraft = ""

    init {
        val body = shortLine ?: root
        body.addView(scroll, if (side) LinearLayout.LayoutParams(-1, 0, 1f) else LinearLayout.LayoutParams(-1, px(48)))
        root.addView(commands, LinearLayout.LayoutParams(-1, px(44)))
        body.addView(controls, LinearLayout.LayoutParams(-1, px(44)))
        if (shortLine != null) root.addView(shortLine, LinearLayout.LayoutParams(-1, -2))
    }

    /** Capture the layout at open. A late settings read must not move
     * commands under a finger while the strip is already visible. */
    private fun openCommands() {
        commands.scrollTo(0, 0)
        val profile = chat.typing?.let(ByokProfile::from)
        if (choices.childCount > 0 && commandProfile == profile) return
        commandProfile = profile
        choices.removeAllViews()
        levelKeys.clear()
        fun add(caption: String, command: String, level: SmartLevel? = null) {
            val item = button(View.NO_ID, caption, false) {
                if (level != null && !levelCurrent) return@button
                chat.previewCommand(command)
                setExpanded(false)
                refresh()
            }
            if (level == null) item.contentDescription = command else {
                levelKeys.add(item)
                item.markChoice(profile?.level == level)
            }
            choices.addView(item, LinearLayout.LayoutParams(px(if (caption.length > 2) 82 else 49), -1)
                .apply { marginEnd = px(4) })
        }
        if (profile != null) for (level in SmartLevel.entries) {
            add(label(level.label), "/tune " + level.code, level)
        }
        add("EN", "/input en")
        add("中", "/input zh")
        add("日", "/input ja")
        add("‹", "/page previous")
        add("›", "/page next")
        add(label(R.string.assistant_clear_draft), "/clear")
    }

    fun setExpanded(value: Boolean) {
        if (expanded == value) return
        expanded = value
        expand(value)
        render()
    }

    private fun button(viewId: Int, caption: String, primary: Boolean, action: () -> Unit) =
        Button(context).apply {
            id = viewId
            isAllCaps = false
            isSaveEnabled = false
            filterTouchesWhenObscured = true
            if (primary || viewId == R.id.assistantClear || viewId == R.id.assistantMic) requireContainedTap()
            setBackgroundResource(if (primary) R.drawable.assistant_button else R.drawable.tool_button_bg)
            setTextColor(context.skinColor(if (primary) R.attr.skinOnAccent else R.attr.skinStrong))
            if (primary) setTypeface(null, Typeface.BOLD)
            text = caption
            minWidth = 0
            minHeight = 0
            setPadding(px(3), 0, px(3), 0)
            // The four fixed controls also need to fit in a one-handed panel.
            // Keep short translations in proportion to the other actions.
            maxLines = if (' ' in caption && viewId != View.NO_ID) 2 else 1
            fitControlLabel(14, minDp = 10, maxDp = 16)
            setOnClickListener {
                if (active() && isShown && isAttachedToWindow && isEnabled) {
                    feedback(it)
                    action()
                }
            }
        }

    private fun summary(plan: ChatPlan): String = when (plan) {
        is KeyboardChange -> context.keyboardReview(chat.preferences, plan)
        is ChatPlan.Language -> label(R.string.assistant_review_language, plan.language.label)
        is ChatPlan.Page -> label(if (plan.delta == 1) R.string.assistant_review_next else R.string.assistant_review_previous)
        is ChatPlan.Append -> label(R.string.assistant_review_append, plan.text)
        is ChatPlan.Replace -> label(R.string.assistant_review_replace, plan.text)
        is ChatPlan.Tune -> {
            val target = chat.tuning(plan)
            when {
                chat.checking -> label(R.string.assistant_loading)
                target == null -> label(R.string.tune_off)
                target == chat.typing?.let(ByokProfile::from) -> label(R.string.tune_current, label(plan.level.label))
                else -> {
                    val options = target.typing
                    val trigger = label(if (options.automatic) R.string.tune_auto else R.string.tune_tap)
                    val reason = target.format?.adjustable == true
                    val brief = label(R.string.tune_review, label(plan.level.label), options.waitMs / 1000,
                        options.choices, trigger, label(if (reason) R.string.tune_reasoning else R.string.tune_limits_only))
                    if (!expanded) brief else {
                        val current = checkNotNull(chat.typing)
                        val detail = label(R.string.tune_changes, current.slot + 1, current.model,
                            context.describeTyping(ByokProfile.from(current), true), context.describeTyping(target, true))
                        brief + "\n" + detail
                    }
                }
            }
        }
        ChatPlan.Clear -> label(R.string.assistant_review_clear)
    }

    private fun levelCaption(profile: ByokProfile) =
        label(R.string.tune_commands, label(profile.level?.label ?: R.string.tune_user))

    private fun message(current: Boolean): String {
        val grant = chat.grant
        val pending = chat.pending != 0L
        val answer = chat.answer
        val plan = chat.plan
        val notice = chat.notice
        chat.dictation?.let { turn ->
            val state = when (turn.phase) {
                SuzakuVoicePhase.STARTING -> R.string.voice_status_starting
                SuzakuVoicePhase.PROCESSING -> R.string.voice_status_processing
                else -> if (chat.directQuestion) R.string.voice_asking else R.string.voice_drafting
            }
            return label(state) + if (turn.partial.isEmpty()) "" else "\n" + turn.partial
        }
        return when {
            pending -> label(R.string.assistant_pending, grant?.model.orEmpty())
            chat.showCommands -> {
                if (!current && commandProfile != null && !expanded) return label(R.string.tune_changed)
                val title = commandProfile?.let(::levelCaption) ?: label(R.string.assistant_local_commands)
                if (!expanded) label(R.string.assistant_command_hint, title) else {
                    val tuning = if (commandProfile == null || !current) "" else
                        "$title\n" + SmartLevel.entries.joinToString(" · ") { "/tune " + it.code } + "\n\n"
                    tuning + label(R.string.assistant_help)
                }
            }
            !current && (notice == R.string.tune_check || plan is ChatPlan.Tune) -> label(R.string.tune_changed)
            // The previous save could not be confirmed. Show the level
            // read on this visit, never the one from the old proposal.
            notice == R.string.tune_check -> {
                if (chat.checking) label(R.string.assistant_loading)
                else chat.typing?.let { levelCaption(ByokProfile.from(it)) } ?: label(notice)
            }
            notice != null -> label(notice)
            plan is KeyboardChange || (plan is ChatPlan.Tune && !expanded) -> summary(plan)
            plan != null -> if (answer != null && chat.text.isEmpty() && !(plan is ChatPlan.Replace && plan.text == answer))
                label(R.string.assistant_reply, summary(plan), answer) else summary(plan)
            expanded && chat.text.isNotEmpty() -> chat.text
            answer != null -> if (expanded) label(R.string.assistant_answer_for, chat.question.orEmpty(), answer) else answer
            chat.checking -> label(R.string.assistant_loading)
            grant != null -> label(R.string.assistant_ready, grant.model)
            BuildConfig.ASSISTANT_ONLINE && !expanded -> label(R.string.assistant_off_short)
            BuildConfig.ASSISTANT_ONLINE -> label(R.string.assistant_off)
            else -> label(R.string.assistant_local)
        }
    }

    private fun sizeMessage(plan: ChatPlan?, choicesOpen: Boolean, listening: Boolean) {
        if (shortLine != null) {
            val inline = choicesOpen && !expanded
            if (inline != (shortLine.orientation == LinearLayout.HORIZONTAL)) {
                shortLine.orientation = if (inline) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
                // Two lines of CJK at the legibility floor need most of 44 dp.
                val inset = px(if (inline) 1 else 3)
                result.setPadding(result.paddingLeft, inset, result.paddingRight, inset)
                scroll.layoutParams = if (inline) LinearLayout.LayoutParams(0, px(44), 1f)
                    else LinearLayout.LayoutParams(-1, px(40))
                // Two 48 dp buttons with the same gap as in the full row.
                controls.layoutParams = LinearLayout.LayoutParams(if (inline) px(100) else -1, px(44))
            }
            if (inline) return
        }
        val height = when {
            expanded -> drawerHeight + if (compact) 20 else 42
            compact -> 40
            choicesOpen || listening || plan != null || chat.answer != null -> 76
            else -> 50
        }
        val reviewHeight = if (plan is ChatPlan.Tune && !expanded) {
            (result.lineHeight * 3 + result.paddingTop + result.paddingBottom).coerceAtMost(px(if (compact) 74 else 116))
        } else 0
        // These short, local labels may wrap at large font scales. Keep the
        // entire decision visible. Never grow the panel to fit provider text.
        val fit = plan is KeyboardChange && !expanded
        val minimum = if (fit) px(height) else 0
        if (scroll.minimumHeight != minimum) scroll.minimumHeight = minimum
        val targetHeight = if (fit) LinearLayout.LayoutParams.WRAP_CONTENT else maxOf(px(height), reviewHeight)
        if (scroll.layoutParams.height != targetHeight) {
            scroll.layoutParams = scroll.layoutParams.apply { this.height = targetHeight }
        }
    }

    fun render() {
        val plan = chat.plan
        val turn = chat.dictation
        val finishing = turn?.phase == SuzakuVoicePhase.PROCESSING
        val pending = chat.pending != 0L
        val canSend = chat.grant != null && !chat.command
        val choicesOpen = chat.showCommands
        if (choicesOpen && commands.visibility != View.VISIBLE) openCommands()
        val current = levelCurrent
        if (choicesOpen && !current) for (key in levelKeys) {
            // Retire in place. Other commands may already be under a finger.
            if (!key.isEnabled) continue
            key.markChoice(false)
            key.isEnabled = false
            key.alpha = 0.55f
        }
        commands.visible(choicesOpen)
        val text = message(current)
        // Only fit local labels. An answer or a draft may
        // share this view later and must recover the user's full text size.
        val localHint = plan == null && chat.answer == null && !chat.checking && chat.grant == null
        val fit = !expanded && !pending && turn == null && (chat.notice == R.string.tune_check ||
            chat.notice == null && (choicesOpen || plan is KeyboardChange || plan is ChatPlan.Tune || localHint))
        if (fitLocalText != fit || text != result.text) {
            fitLocalText = fit
            result.setTextSize(TypedValue.COMPLEX_UNIT_PX, messageSize)
            // Loading and ready can occupy the same two lines. TextView can
            // reuse that height without asking the parent to fit the new label.
            if (fit) scroll.requestLayout()
        }
        if (text != result.text) {
            result.text = text
            scroll.scrollTo(0, 0)
        }
        if (!side) sizeMessage(plan, choicesOpen, turn != null)

        // Never reuse a pressed view as another action when an answer arrives,
        // consent finishes loading or the user clears/edits a proposal.
        val draft = chat.text
        if (draft != renderedDraft) {
            renderedDraft = draft
            // Another finger may still be holding Send/Preview. A release or
            // a posted click must never submit a message edited under it.
            controls.cancelPendingInputEvents()
            if ((0 until controls.childCount).any { controls.getChildAt(it).isPressed }) {
                currentControls = null
            }
        }
        val state = listOf(plan, chat.pending, chat.grant, chat.typing, chat.checking, choicesOpen, draft.isBlank(),
            chat.answer, chat.command, turn, finishing, chat.directQuestion,
            plan is ChatPlan.Tune && !current, (plan is ChatPlan.Settings || choicesOpen) && expanded)
        if (currentControls == state) return
        currentControls = state
        controls.cancelPendingInputEvents()
        controls.removeAllViews()
        fun add(id: Int, name: Int, primary: Boolean = false, enabled: Boolean = true, action: () -> Unit) {
            val shortHide = shortLine != null && !expanded && name == R.string.assistant_close_commands
            val view = button(id, label(if (shortHide) R.string.assistant_hide_short else name), primary, action)
            if (shortHide) view.contentDescription = label(name)
            if (id == R.id.assistantMic) {
                val mic = context.getDrawable(R.drawable.ic_ime_voice)
                mic?.setBounds(0, 0, px(17), px(17))
                view.setCompoundDrawablesRelative(mic, null, null, null)
                val pad = px(if (side) 2 else 5)
                view.setPadding(pad, 0, pad, 0)
                view.compoundDrawablePadding = px(2)
                view.contentDescription = label(if (chat.directQuestion) R.string.voice_mic_ask_hint else R.string.voice_mic_hint)
            }
            view.isEnabled = enabled
            view.alpha = if (enabled) 1f else 0.55f
            val weight = when {
                side && id == R.id.assistantMic -> 1.1f
                side && id == R.id.assistantClear -> 0.9f
                name == R.string.assistant_more -> 1.15f
                primary -> 1.15f
                else -> 1f
            }
            controls.addView(view, LinearLayout.LayoutParams(0, -1, weight).apply {
                if (controls.childCount > 0) marginStart = px(4)
            })
        }
        if (turn != null) {
            add(R.id.assistantVoiceCancel, android.R.string.cancel) {
                if (chat.dictation === turn) chat.stopDictation()
                refresh()
            }
            add(R.id.assistantVoiceDone, when {
                finishing -> R.string.voice_processing
                chat.directQuestion -> R.string.voice_done_ask
                else -> R.string.voice_done
            }, true, !finishing) {
                if (chat.dictation === turn) turn.finish()
            }
            return
        }
        if (!choicesOpen && !pending && !chat.command && plan !is ChatPlan.Tune) {
            add(R.id.assistantMic, if (chat.directQuestion) R.string.voice_mic_ask else R.string.voice_mic,
                enabled = !chat.checking) {
                setExpanded(false)
                listen()
            }
        }
        if (plan is ChatPlan.Settings) {
            val keep = if (plan is KeyboardChange) R.string.keyboard_change_cancel else R.string.tune_dismiss
            add(R.id.assistantDismissTuning, keep) {
                if (plan === chat.plan) chat.dismissChange()
                setExpanded(false)
                refresh()
            }
            if (plan is ChatPlan.Tune) {
                add(R.id.assistantTuningDetails, if (expanded) R.string.assistant_hide_details else R.string.tune_details,
                    enabled = current || expanded) {
                    setExpanded(!expanded)
                }
            }
        } else {
            if (!pending) add(R.id.assistantCommands, if (choicesOpen) R.string.assistant_close_commands else R.string.assistant_more) {
                chat.commands()
                setExpanded(false)
                refresh()
            }
            if (choicesOpen) {
                add(R.id.assistantCommandHelp, if (expanded) R.string.assistant_hide_help else R.string.assistant_show_help) {
                    setExpanded(!expanded)
                }
                return
            } else {
                add(R.id.assistantClear, R.string.assistant_erase) {
                    chat.clear()
                    setExpanded(false)
                    refresh()
                }
            }
        }
        when {
            pending -> add(R.id.assistantCancel, R.string.assistant_stop, true) {
                chat.cancel()
                refresh()
            }
            plan != null -> {
                val caption = when {
                    plan is ChatPlan.Replace && replacesDraft -> R.string.assistant_overwrite
                    plan is ChatPlan.Replace -> R.string.assistant_use
                    plan is ChatPlan.Tune -> when (plan.level) {
                        SmartLevel.QUICK -> R.string.tune_apply_quick
                        SmartLevel.BALANCED -> R.string.tune_apply_balanced
                        SmartLevel.DEEP -> R.string.tune_apply_deep
                    }
                    else -> R.string.assistant_apply
                }
                val enabled = (plan !is ChatPlan.Tune || current) &&
                    (plan !is ChatPlan.Settings || chat.changesSettings(plan))
                add(R.id.assistantApply, caption, true, enabled) { if (plan === chat.plan) applyPlan(plan) }
            }
            chat.answer != null && chat.text.isEmpty() -> add(R.id.assistantReview, R.string.assistant_review_text, true) {
                chat.reviewText(chat.answer.orEmpty())
                refresh()
            }
            canSend -> add(R.id.assistantSend, R.string.assistant_send, true, chat.text.isNotBlank()) { submit() }
            else -> add(R.id.assistantPreview, R.string.assistant_prepare, true,
                !chat.checking && chat.text.isNotBlank()) { submit() }
        }
    }
}
