package dev.suzaku.android.ime

import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

/** Hosts the settings conversation and local lessons. Examples always use
 * the native command parser, even when a chat grant is active. */
internal class KeyboardExamples(
    private val screen: SuzakuPanelActivity,
    private val store: SuzakuImeSettingsStore,
    private val saved: () -> Unit,
    private val setupChat: () -> Unit,
) {
    private val inflater = screen.layoutInflater
    private val typing = screen.findViewById<Button>(R.id.typingExamples)
    private val theme = screen.findViewById<Button>(R.id.themeExamples)
    private var grant: AssistantAccess.Grant? = null
    private var conversation: KeyboardRequest? = null
    private var lesson: View? = null
    private var options: View? = null

    init {
        typing.setOnClickListener { toggle(typing, R.id.typingOptions) }
        theme.setOnClickListener { toggle(theme, R.id.themeOptions) }
    }

    fun showGrant(next: AssistantAccess.Grant?) {
        if (grant == next) return
        grant = next
        // Never move a draft, a voice callback or a pending review to
        // another recipient. A local example needs no service.
        if (conversation != null) close()
        else if (lesson?.findViewById<View>(R.id.exampleReview) == null && options != null) show()
    }

    fun interruptTurn() {
        conversation?.interruptTurn()
    }

    fun close() {
        val old = lesson ?: return
        lesson = null
        conversation?.close()
        conversation = null
        old.cancelPendingInputEvents()
        (old.parent as LinearLayout).removeView(old)
        options?.visible(true)
        options = null
        typing.setText(R.string.keyboard_examples)
        theme.setText(R.string.keyboard_examples)
    }

    private fun toggle(button: Button, id: Int) {
        if (!button.isShown || !screen.hasWindowFocus()) return
        if (lesson != null) return close()
        button.setText(R.string.keyboard_examples_close)
        options = screen.findViewById<View>(id).apply { visible(false) }
        show()
    }

    // Every preview gets new buttons. A delayed tap belongs to that exact
    // preview, even when a subsequent example requests the same setting.
    private fun show(example: Example? = null, notice: Int? = null) {
        val page = options ?: return
        val host = page.parent as LinearLayout
        conversation?.close()
        conversation = null
        lesson?.let { host.removeView(it) }
        val view = inflater.inflate(R.layout.keyboard_examples, host, false)
        lesson = view
        host.addView(view)
        val before = store.snapshot()
        val prompt = view.findViewById<TextView>(R.id.examplePrompt)
        val hint = view.findViewById<TextView>(R.id.exampleHint)
        val choices = view.findViewById<LinearLayout>(R.id.exampleChoices)
        fun active() = lesson === view && view.isShown && view.isAttachedToWindow && screen.hasWindowFocus()
        fun decide(original: KeyboardPreferences, change: KeyboardChange, apply: Boolean) {
            if (!active()) return
            if (!apply) return show(notice = R.string.keyboard_change_kept)
            if (!store.applyReviewed(original, change)) return show(notice = R.string.keyboard_examples_changed)
            close()
            saved()
            Toast.makeText(screen, R.string.keyboard_change_saved, Toast.LENGTH_SHORT).show()
        }
        if (example == null) {
            val recipient = grant
            if (recipient != null) {
                conversation = KeyboardRequest(screen, view, store, recipient, ::active, ::decide)
            } else if (BuildConfig.ASSISTANT_ONLINE) {
                view.findViewById<Button>(R.id.exampleChatSetup).apply {
                    visible(true)
                    setOnClickListener { if (active()) setupChat() }
                }
            } else hint.setText(R.string.keyboard_offline_samples)
            if (notice != null) prompt.setText(notice)
            for (item in samples(page.id == R.id.themeOptions, before)) {
                val button = inflater.inflate(R.layout.keyboard_example, choices, false) as Button
                button.setText(item.label)
                button.setOnClickListener { if (active()) show(item) }
                choices.addView(button)
            }
            return
        }
        val command = example.change.command()
        val change = if (SuzakuNativeBridge.loaded) {
            SuzakuNativeBridge.nativeAssistantCommand(command)?.let(ChatPlan::parse) as? KeyboardChange
        } else null
        if (change == null || change.command() != command) {
            prompt.setText(R.string.assistant_command_unknown)
            hint.text = command
            return
        }
        prompt.setText(example.label)
        hint.text = screen.getString(R.string.keyboard_examples_command, command)
        view.findViewById<LinearLayout>(R.id.exampleCard).reviewCard(before, change) { apply ->
            decide(before, change, apply)
        }
    }

    private class Example(val label: Int, val change: KeyboardChange)

    private fun samples(colors: Boolean, before: KeyboardPreferences): List<Example> {
        if (colors) {
            val style = before.appearance
            return listOf(
                if (style.manual == SuzakuSkin.BAIHU && !style.followSystem)
                    Example(R.string.keyboard_try_suzaku, KeyboardChange.Theme(SuzakuSkin.SUZAKU))
                else Example(R.string.keyboard_try_baihu, KeyboardChange.Theme(SuzakuSkin.BAIHU)),
                if (style.followSystem && style.light == SuzakuSkin.BAIHU && style.dark == SuzakuSkin.XUANWU)
                    Example(R.string.keyboard_try_pair_alt, KeyboardChange.DayNight(SuzakuSkin.SUZAKU, SuzakuSkin.QINGLONG))
                else Example(R.string.keyboard_try_pair, KeyboardChange.DayNight(SuzakuSkin.BAIHU, SuzakuSkin.XUANWU)),
                Example(R.string.keyboard_try_system, KeyboardChange.Theme(null)),
            )
        }
        fun toggle(option: KeyboardChange.Option, on: Int, off: Int): Example {
            val next = !option.read(before.settings)
            return Example(if (next) on else off, KeyboardChange.Switch(option, next))
        }
        return listOf(
            when (before.hand) {
                SuzakuHand.FULL -> Example(R.string.keyboard_try_right, KeyboardChange.Hand(SuzakuHand.RIGHT))
                SuzakuHand.RIGHT -> Example(R.string.keyboard_try_left, KeyboardChange.Hand(SuzakuHand.LEFT))
                SuzakuHand.LEFT -> Example(R.string.keyboard_try_full, KeyboardChange.Hand(SuzakuHand.FULL))
            },
            toggle(KeyboardChange.Option.NUMBERS, R.string.keyboard_try_numbers, R.string.keyboard_try_hide_numbers),
            toggle(KeyboardChange.Option.HAPTICS, R.string.keyboard_try_haptics, R.string.keyboard_try_quiet),
            toggle(KeyboardChange.Option.AUTO_CAPS, R.string.keyboard_try_autocap, R.string.keyboard_try_lowercase),
        )
    }
}

/** Create a new pair of decision buttons for every plan. A press that
 * started on one proposal must never confirm a replacement. */
internal fun LinearLayout.reviewCard(
    before: KeyboardPreferences, change: KeyboardChange, decide: (Boolean) -> Unit,
) {
    val view = android.view.LayoutInflater.from(context).inflate(R.layout.keyboard_review, this, false)
    addView(view)
    view.findViewById<TextView>(R.id.exampleReview).text = context.keyboardReview(before, change)
    fun bind(id: Int, apply: Boolean) {
        view.findViewById<Button>(id).apply {
            isEnabled = !apply || before != change.preview(before)
            setOnClickListener {
                if (isEnabled && isAttachedToWindow && isShown && view.parent === this@reviewCard) decide(apply)
            }
        }
    }
    bind(R.id.exampleApply, true)
    bind(R.id.exampleKeep, false)
}
