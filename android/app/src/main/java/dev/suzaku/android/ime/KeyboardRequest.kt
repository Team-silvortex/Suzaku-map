package dev.suzaku.android.ime

import android.content.res.ColorStateList
import android.text.Editable
import android.text.TextWatcher
import android.view.View
import android.view.ViewStub
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView

/** A short, in-memory conversation on a settings tab. It borrows the
 * existing chat grant, speech policy and transport, with no target editor. */
internal class KeyboardRequest(
    private val screen: SuzakuPanelActivity,
    root: View,
    store: SuzakuImeSettingsStore,
    private val recipient: AssistantAccess.Grant,
    private val active: () -> Boolean,
    private val decide: (KeyboardPreferences, KeyboardChange, Boolean) -> Unit,
) {
    private val chat = SuzakuChat(store.languages, false, readPreferences = store::snapshot, settingsOnly = true)
        .apply { grant = recipient }
    private val title = root.findViewById<TextView>(R.id.examplePrompt)
    private val hint = root.findViewById<TextView>(R.id.exampleHint)
    private val card = root.findViewById<LinearLayout>(R.id.exampleCard)
    private val samples = root.findViewById<View>(R.id.exampleChoices)
    private val body = root.findViewById<ViewStub>(R.id.exampleRequest).inflate()
    private val field = body.findViewById<EditText>(R.id.keyboardQuestion)
    private val mic = body.findViewById<Button>(R.id.keyboardSpeak)
    private val send = body.findViewById<Button>(R.id.keyboardAsk)
    private val stop = body.findViewById<Button>(R.id.keyboardStop)
    private val finish = body.findViewById<Button>(R.id.keyboardFinish)
    private var rendered: KeyboardChange? = null
    private var updating = false
    private var closed = false

    init {
        hint.accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        field.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) {
                if (updating || closed) return
                mic.cancelPendingInputEvents()
                send.cancelPendingInputEvents()
                chat.editQuestion(s.toString())
                render()
            }
        })
        mic.onTap {
            hideEditor()
            chat.speakOnce(screen, ::live, ::submit) { render(syncText = true) }
        }
        send.onTap { submit() }
        stop.onTap {
            chat.cancel()
            render()
        }
        finish.onTap { chat.dictation?.finish?.invoke() }
        render()
    }

    private fun live() = !closed && active()

    private fun Button.onTap(run: () -> Unit) = setOnClickListener {
        if (isEnabled && isShown && isAttachedToWindow && live()) run()
    }

    private fun Button.emphasize(primary: Boolean) {
        if (tag == primary) return
        tag = primary
        setBackgroundResource(if (primary) R.drawable.assistant_button else R.drawable.tool_button_bg)
        val ink = screen.skinColor(if (primary) R.attr.skinOnAccent else R.attr.skinStrong)
        setTextColor(ink)
        compoundDrawableTintList = ColorStateList.valueOf(ink)
    }

    private fun hideEditor() {
        if (!field.hasFocus()) return
        screen.getSystemService(InputMethodManager::class.java)?.hideSoftInputFromWindow(field.windowToken, 0)
        field.clearFocus()
    }

    // A transient overlay can take window focus without pausing the Activity.
    // Cancel the active turn now, so a dropped callback cannot leave Stop up
    // forever. Keep the question available for an explicit retry.
    fun interruptTurn() {
        if (closed || (chat.pending == 0L && chat.dictation == null)) return
        chat.cancel()
        render()
    }

    fun close() {
        closed = true
        chat.clear()
        hideEditor()
        field.text.clear()
        card.cancelPendingInputEvents()
    }

    private fun submit() {
        if (!live() || chat.pending != 0L || chat.grant != recipient || chat.text.isBlank()) return
        hideEditor()
        chat.send { grant, turns ->
            AssistantRequests.send(screen, grant, turns, settingsOnly = true) { id, response ->
                if (live() && chat.receive(id, response)) render(syncText = true)
            }
        }
        render(syncText = true)
    }

    private fun render(syncText: Boolean = false) {
        if (closed) return
        if (syncText && field.text.toString() != chat.text) {
            updating = true
            field.setText(chat.text)
            field.setSelection(field.length())
            updating = false
        }
        val turn = chat.dictation
        val processing = turn?.phase == SuzakuVoicePhase.PROCESSING
        val waiting = chat.pending != 0L
        val busy = waiting || turn != null
        val plan = (chat.plan as? KeyboardChange)?.takeUnless { busy }
        if (plan !== rendered) {
            card.cancelPendingInputEvents()
            card.removeAllViews()
            rendered = plan
            if (plan != null) {
                val original = chat.preferences
                card.reviewCard(original, plan) { apply ->
                    if (live() && chat.plan === plan && rendered === plan) decide(original, plan, apply)
                }
            }
        }
        val valid = field.text.toString() == chat.text && chat.grant == recipient
        val followUp = plan != null || chat.answer != null
        val idle = !followUp && !busy && field.text.isBlank()
        samples.visible(idle)
        body.findViewById<View>(R.id.keyboardSamples).visible(idle)
        mic.visible(!busy)
        send.visible(!busy)
        mic.isEnabled = valid && !chat.command
        mic.alpha = if (mic.isEnabled) 1f else 0.5f
        mic.emphasize(plan == null && mic.isEnabled && chat.text.isBlank())
        mic.setText(if (chat.directQuestion) R.string.voice_mic_ask else R.string.voice_mic)
        mic.contentDescription = screen.getString(if (chat.directQuestion) R.string.voice_mic_ask_hint else R.string.voice_mic_hint)
        send.isEnabled = valid && chat.text.isNotBlank()
        send.alpha = if (send.isEnabled) 1f else 0.5f
        send.emphasize(plan == null && send.isEnabled)
        send.setText(if (chat.command) R.string.assistant_prepare else R.string.assistant_send)
        stop.visible(busy)
        finish.visible(turn != null)
        finish.isEnabled = !processing
        finish.setText(when {
            processing -> R.string.voice_processing
            chat.directQuestion -> R.string.voice_done_ask
            else -> R.string.voice_done
        })
        field.setHint(if (followUp) R.string.keyboard_question_again else R.string.keyboard_question_hint)
        title.setText(when {
            plan != null -> R.string.keyboard_question_review
            !busy && chat.notice == null && !chat.command && chat.answer != null -> R.string.keyboard_question_reply
            else -> R.string.keyboard_question_title
        })
        hint.text = when {
            turn != null -> {
                val phase = when {
                    processing -> R.string.voice_status_processing
                    chat.directQuestion -> R.string.voice_asking
                    else -> R.string.voice_drafting
                }
                screen.getString(phase) + if (turn.partial.isBlank()) "" else "\n" + turn.partial
            }
            waiting -> screen.getString(R.string.assistant_pending, recipient.model)
            chat.notice != null -> screen.getString(checkNotNull(chat.notice))
            chat.command -> screen.getString(R.string.keyboard_offline_samples)
            chat.answer != null -> chat.answer
            else -> screen.getString(if (chat.directQuestion) R.string.keyboard_question_ask
                else R.string.keyboard_question_manual, recipient.model)
        }
    }
}
