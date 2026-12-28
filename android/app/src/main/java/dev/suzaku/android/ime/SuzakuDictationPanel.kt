package dev.suzaku.android.ime

import android.content.Context
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView

internal enum class DictationTarget {
    PRACTICE, BLOCKED, ASSISTANT, APPEND, INSERT;

    val allowed get() = this != PRACTICE && this != BLOCKED
}

internal enum class DictationAction { LISTEN_OR_STOP, SETUP, USE, CLOSE }

/** An utterance and its preview live on a single inflated drawer. Only a
 * user gesture can request speech or insertion. The service owns the field
 * and checks eligibility again before either action. */
internal class SuzakuDictationPanel(
    private val context: Context,
    val drawer: View,
    private val isCurrent: () -> Boolean,
    private val target: () -> DictationTarget,
    private val onAction: (DictationAction) -> Unit,
) {
    private val voiceStatus: TextView = drawer.findViewById(R.id.voiceStatus)
    private val voicePrivacyHint: TextView = drawer.findViewById(R.id.voicePrivacyHint)
    private val voiceLevelRow: LinearLayout = drawer.findViewById(R.id.voiceLevelRow)
    private val voiceTranscriptInput: EditText = drawer.findViewById(R.id.voiceTranscriptInput)
    private val voiceListenButton: SuzakuActionButton = drawer.findViewById(R.id.voiceListenButton)
    private val voiceUseTranscriptButton: Button = drawer.findViewById(R.id.voiceUseTranscriptButton)
    private val voiceClearButton: Button = drawer.findViewById(R.id.voiceClearButton)
    private val voiceLevelMeter = SuzakuVoiceLevelMeter(
        voiceLevelRow,
        listOf(
            drawer.findViewById(R.id.voiceLevelBar1),
            drawer.findViewById(R.id.voiceLevelBar2),
            drawer.findViewById(R.id.voiceLevelBar3),
            drawer.findViewById(R.id.voiceLevelBar4),
        ),
    )

    private val captions get() = drawer.resources
    val transcript get() = voiceTranscriptInput.text.toString().trim()

    fun showInsertFailure() = voiceStatus.setText(R.string.voice_insert_failed)

    private val recognizer = SuzakuVoiceRecognizer(context, ::onSpeech)
    val ready get() = context.canUseMicrophone() || context.previewSpeech() != null
    val active get() = recognizer.active
    val listening get() = recognizer.isListening
    var phase = SuzakuVoicePhase.IDLE
        private set

    init {
        listOf(voiceListenButton, voiceUseTranscriptButton, voiceClearButton)
            .forEach(::styleDrawerAction)
        voiceUseTranscriptButton.apply {
            setBackgroundResource(R.drawable.assistant_button)
            setTextColor(context.skinColor(R.attr.skinOnAccent))
            filterTouchesWhenObscured = true
        }
        voiceTranscriptInput.onInput {
            if (isCurrent()) updateActions()
        }
        voiceListenButton.filterTouchesWhenObscured = true
        voiceListenButton.setOnClickListener {
            if (isCurrent() && it.isShown) {
                onAction(if (!active && !ready) DictationAction.SETUP else DictationAction.LISTEN_OR_STOP)
            }
        }
        voiceUseTranscriptButton.requireContainedTap()
        voiceUseTranscriptButton.setOnClickListener {
            if (isCurrent() && it.isShown && it.isEnabled && !active) onAction(DictationAction.USE)
        }
        voiceClearButton.requireContainedTap()
        voiceClearButton.setOnClickListener {
            if (isCurrent() && it.isShown) onAction(DictationAction.CLOSE)
        }
    }

    fun listenOrStop(language: SuzakuInputLanguage) {
        if (listening) recognizer.stop() else recognizer.start(language)
    }

    fun hideMeter() = voiceLevelMeter.refresh(phase, false)

    fun cancel() {
        recognizer.cancel()
        phase = SuzakuVoicePhase.IDLE
        hideMeter()
        voiceTranscriptInput.apply {
            text.clear()
            setHint(R.string.voice_sample_hint)
        }
    }

    private fun onSpeech(event: VoiceUpdate) {
        if (!isCurrent()) return
        phase = event.phase
        val input = voiceTranscriptInput
        if (event.phase == SuzakuVoicePhase.STARTING) input.text.clear()
        if (event.phase == SuzakuVoicePhase.READY) {
            input.setText(event.transcript)
            input.setSelection(event.transcript.length)
        }
        if (event.phase == SuzakuVoicePhase.HEARING && event.transcript.isNotEmpty()) {
            input.hint = event.transcript
        } else if (!active) {
            input.setHint(R.string.voice_sample_hint)
        }
        if (event.error != null) voiceStatus.setText(event.error)
        render()
    }

    private fun updateActions(destination: DictationTarget = target()) {
        // The notice and the transcript share the space between the status
        // and actions. Long results scroll inside the preview alone.
        val preview = voiceTranscriptInput
        val hasWords = preview.text.isNotBlank()
        val showPreview = hasWords || phase == SuzakuVoicePhase.HEARING ||
            phase == SuzakuVoicePhase.PROCESSING || phase == SuzakuVoicePhase.READY
        voicePrivacyHint.visible(!showPreview)
        preview.visible(showPreview)
        val action = when {
            destination == DictationTarget.ASSISTANT -> R.string.assistant_insert_voice
            destination == DictationTarget.APPEND -> R.string.voice_append
            else -> R.string.voice_use_transcript
        }
        setTextIfChanged(voiceUseTranscriptButton, captions.getString(action))
        setEnabledState(
            voiceUseTranscriptButton,
            destination.allowed && !active && hasWords,
            disabledAlpha = 0.45f,
        )
    }

    fun render() {
        syncVoiceStatusFromPhase()
        val destination = target()
        val eligible = destination.allowed
        val setup = eligible && !recognizer.active && !ready
        voiceLevelRow.visible(recognizer.active)
        val label = when {
            recognizer.isListening -> R.string.voice_stop
            setup -> R.string.voice_setup_action
            voiceTranscriptInput.text.isNotBlank() -> R.string.voice_retry
            else -> R.string.voice_listen
        }
        val button = voiceListenButton
        if (button.tag != label) {
            button.changeAction()
            button.tag = label
            button.text = captions.getString(label)
        }
        setEnabledState(
            voiceListenButton,
            eligible && phase != SuzakuVoicePhase.PROCESSING,
            disabledAlpha = 0.45f,
        )
        updateActions(destination)
        voicePrivacyHint.setText(when {
            destination == DictationTarget.PRACTICE -> R.string.voice_local_practice
            !eligible -> R.string.voice_private
            setup -> R.string.voice_permission_needed
            else -> R.string.assistant_voice_hint
        })
        if (!eligible) voiceStatus.setText(R.string.voice_status_blocked)
        else if (setup) voiceStatus.setText(R.string.voice_status_permission)
        voiceLevelMeter.refresh(phase, isCurrent())
    }

    private fun syncVoiceStatusFromPhase() {
        val status = when (phase) {
            SuzakuVoicePhase.IDLE -> captions.getString(R.string.voice_status_idle)
            SuzakuVoicePhase.STARTING -> captions.getString(R.string.voice_status_starting)
            SuzakuVoicePhase.LISTENING -> captions.getString(R.string.voice_status_listening)
            SuzakuVoicePhase.HEARING -> captions.getString(R.string.voice_status_hearing)
            SuzakuVoicePhase.PROCESSING -> captions.getString(R.string.voice_status_processing)
            SuzakuVoicePhase.READY -> captions.getString(R.string.voice_status_ready)
            SuzakuVoicePhase.ERROR -> voiceStatus.text?.takeIf { it.isNotBlank() }
                ?: captions.getString(R.string.voice_status_idle)
        }
        setTextIfChanged(voiceStatus, status)
    }
}
