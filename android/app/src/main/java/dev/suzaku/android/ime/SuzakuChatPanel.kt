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
    private val chat: SuzakuChat,
    private val replacesDraft: Boolean,
    private val active: () -> Boolean,
    private val feedback: (View) -> Unit,
    private val refresh: () -> Unit,
    private val submit: () -> Unit,
    private val applyPlan: (ChatPlan) -> Unit,
    private val expand: (Boolean) -> Unit,
) {
    private val context = dock.context
    private val compact = dock.geometry.compact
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
    private val scroll = ScrollView(context).apply {
        isSaveEnabled = false
        isFillViewport = true
        addView(result)
    }
    private val controls = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
    }
    private val choices = LinearLayout(context).apply {
        orientation = LinearLayout.HORIZONTAL
    }
    private val commands = HorizontalScrollView(context).apply {
        id = R.id.assistantChoices
        isHorizontalScrollBarEnabled = false
        addView(choices)
    }
    var expanded = false
        private set
    private var currentControls: List<Any?>? = null
    private var renderedDraft = ""

    init {
        root.addView(scroll, LinearLayout.LayoutParams(-1, px(48)))
        root.addView(commands, LinearLayout.LayoutParams(-1, px(44)))
        root.addView(controls, LinearLayout.LayoutParams(-1, px(44)))
        for ((caption, command) in listOf(
            "EN" to "/input en", "中" to "/input zh", "日" to "/input ja",
            "‹" to "/page previous", "›" to "/page next", "/clear" to "/clear",
        )) {
            val button = button(View.NO_ID, caption, false) {
                chat.previewCommand(command)
                refresh()
            }
            button.contentDescription = command
            choices.addView(button, LinearLayout.LayoutParams(px(if (caption.length > 2) 76 else 49), -1)
                .apply { marginEnd = px(4) })
        }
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
            setBackgroundResource(if (primary) R.drawable.assistant_button else R.drawable.tool_button_bg)
            setTextColor(context.skinColor(if (primary) R.attr.skinOnAccent else R.attr.skinStrong))
            if (primary) setTypeface(null, Typeface.BOLD)
            text = caption
            minWidth = 0
            minHeight = 0
            setPadding(px(3), 0, px(3), 0)
            maxLines = 1
            setAutoSizeTextTypeUniformWithConfiguration(10, 14, 1, TypedValue.COMPLEX_UNIT_SP)
            setOnClickListener {
                if (active() && isShown && isAttachedToWindow && isEnabled) {
                    feedback(it)
                    action()
                }
            }
        }

    private fun summary(plan: ChatPlan): String = when (plan) {
        is ChatPlan.Language -> label(R.string.assistant_review_language, plan.language.label)
        is ChatPlan.Page -> label(if (plan.delta == 1) R.string.assistant_review_next else R.string.assistant_review_previous)
        is ChatPlan.Append -> label(R.string.assistant_review_append, plan.text)
        is ChatPlan.Replace -> label(R.string.assistant_review_replace, plan.text)
        ChatPlan.Clear -> label(R.string.assistant_review_clear)
    }

    private fun message(): String {
        val grant = chat.grant
        val pending = chat.pending != 0L
        val answer = chat.answer
        val plan = chat.plan
        val notice = chat.notice
        return when {
            pending -> label(R.string.assistant_pending, grant?.model.orEmpty())
            chat.showCommands -> label(R.string.assistant_help)
            notice != null -> label(notice)
            plan != null -> if (answer != null && chat.text.isEmpty())
                label(R.string.assistant_reply, summary(plan), answer) else summary(plan)
            expanded && chat.text.isNotEmpty() -> chat.text
            answer != null -> label(R.string.assistant_answer_for, chat.question.orEmpty(), answer)
            chat.checking -> label(R.string.assistant_loading)
            grant != null -> label(R.string.assistant_ready, grant.model)
            BuildConfig.ASSISTANT_ONLINE -> label(R.string.assistant_off)
            else -> label(R.string.assistant_local)
        }
    }

    fun render() {
        val plan = chat.plan
        val pending = chat.pending != 0L
        val canSend = chat.grant != null && !chat.command
        val choicesOpen = chat.showCommands
        commands.visibility = if (choicesOpen) View.VISIBLE else View.GONE
        val text = message()
        if (text != result.text) {
            result.text = text
            scroll.scrollTo(0, 0)
        }
        val height = when {
            expanded -> drawerHeight + if (compact) 20 else 42
            compact -> if (choicesOpen) 0 else 40
            choicesOpen || plan != null || chat.answer != null -> 76
            else -> 50
        }
        if (scroll.layoutParams.height != px(height)) {
            scroll.layoutParams = scroll.layoutParams.apply { this.height = px(height) }
        }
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
        val state = listOf(plan, chat.pending, chat.grant, chat.checking, choicesOpen, draft.isBlank(),
            chat.answer, chat.command)
        if (currentControls == state) return
        currentControls = state
        controls.cancelPendingInputEvents()
        controls.removeAllViews()
        fun add(id: Int, name: Int, primary: Boolean = false, enabled: Boolean = true, action: () -> Unit) {
            val view = button(id, label(name), primary, action)
            view.isEnabled = enabled
            view.alpha = if (enabled) 1f else 0.55f
            controls.addView(view, LinearLayout.LayoutParams(0, -1, if (primary) 1.25f else 1f).apply {
                if (controls.childCount > 0) marginStart = px(4)
            })
        }
        if (!pending) add(R.id.assistantCommands, if (choicesOpen) R.string.assistant_back else R.string.assistant_more) {
            chat.commands()
            refresh()
        }
        add(R.id.assistantClear, R.string.assistant_erase) {
            chat.clear()
            setExpanded(false)
            refresh()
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
                    else -> R.string.assistant_apply
                }
                add(R.id.assistantApply, caption, true) { if (plan === chat.plan) applyPlan(plan) }
            }
            chat.answer != null && chat.text.isEmpty() -> add(R.id.assistantReview, R.string.assistant_prepare, true) {
                chat.reviewText(chat.answer.orEmpty())
                refresh()
            }
            canSend -> add(R.id.assistantSend, R.string.assistant_send, true, chat.text.isNotBlank()) { submit() }
            else -> add(R.id.assistantPreview, R.string.assistant_prepare, true,
                !chat.checking && chat.text.isNotBlank()) { submit() }
        }
    }
}
