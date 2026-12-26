package dev.suzaku.android.ime

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer

enum class SuzakuVoicePhase {
    IDLE, STARTING, LISTENING, HEARING, PROCESSING, READY, ERROR,
}

internal class VoiceUpdate(
    val phase: SuzakuVoicePhase, val transcript: String = "", val error: Int? = null,
)

internal interface VoiceInput {
    fun start(language: String, listener: RecognitionListener)
    fun stop()
    fun close(cancel: Boolean)
}

// Only the debug instrumentation application implements this port. Its
// synthetic input does not acquire a microphone or contact a speech service.
internal interface VoicePreview {
    fun voiceInput(): VoiceInput?
}

internal fun Context.previewSpeech(): VoiceInput? =
    if (BuildConfig.DEBUG) (applicationContext as? VoicePreview)?.voiceInput() else null

private class AndroidVoiceInput(context: Context) : VoiceInput {
    private val service = SpeechRecognizer.createSpeechRecognizer(context)

    override fun start(language: String, listener: RecognitionListener) {
        service.setRecognitionListener(listener)
        service.startListening(Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, language)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
        })
    }

    override fun stop() = service.stopListening()

    override fun close(cancel: Boolean) {
        try {
            if (cancel) service.cancel()
        } finally {
            service.destroy()
        }
    }
}

/** One service and one listener per utterance. Android may deliver a final
 * after Stop or a stale callback after Cancel. Detach before closing the
 * service, including on errors and before handing the final to the caller. */
internal class SuzakuVoiceRecognizer(
    private val context: Context,
    private val update: (VoiceUpdate) -> Unit,
) {
    private val main = Handler(Looper.getMainLooper())
    private var current: Turn? = null
    val active get() = current != null
    val isListening get() = current?.processing == false

    fun start(language: SuzakuInputLanguage) {
        if (active) return
        val preview = context.previewSpeech()
        if (preview == null && !context.canUseMicrophone()) {
            update(VoiceUpdate(SuzakuVoicePhase.ERROR, error = R.string.voice_permission_needed))
            return
        }
        val source = preview ?: runCatching {
            if (available(context)) AndroidVoiceInput(context) else null
        }.getOrNull()
        if (source == null) {
            update(VoiceUpdate(SuzakuVoicePhase.ERROR, error = R.string.voice_missing))
            return
        }
        val locale = when (language) {
            SuzakuInputLanguage.CHINESE -> "zh-CN"
            SuzakuInputLanguage.ENGLISH -> "en-US"
            SuzakuInputLanguage.JAPANESE -> "ja-JP"
        }
        val turn = Turn(source)
        current = turn
        main.postDelayed(turn.expire, 30_000L)
        update(VoiceUpdate(SuzakuVoicePhase.STARTING))
        if (current === turn) runCatching { source.start(locale, turn) }
            .onFailure { turn.fail(R.string.voice_failed) }
    }

    fun cancel() {
        current?.detach(cancel = true)
    }

    fun stop() {
        val turn = current ?: return
        if (turn.processing) return
        turn.finishing()
        if (current === turn) runCatching { turn.source.stop() }
            .onFailure { turn.fail(R.string.voice_failed) }
    }

    private inner class Turn(val source: VoiceInput) : RecognitionListener {
        var processing = false
        val expire = Runnable { fail(R.string.voice_timeout) }

        fun detach(cancel: Boolean) {
            if (current !== this) return
            current = null
            main.removeCallbacks(expire)
            runCatching { source.close(cancel) }
        }

        fun fail(message: Int) {
            if (current !== this) return
            detach(cancel = true)
            update(VoiceUpdate(SuzakuVoicePhase.ERROR, error = message))
        }

        fun finishing() {
            if (current !== this || processing) return
            processing = true
            main.removeCallbacks(expire)
            main.postDelayed(expire, 8_000L)
            update(VoiceUpdate(SuzakuVoicePhase.PROCESSING))
        }

        override fun onReadyForSpeech(params: Bundle?) {
            if (current === this && !processing) update(VoiceUpdate(SuzakuVoicePhase.LISTENING))
        }

        override fun onBeginningOfSpeech() {
            if (current === this && !processing) update(VoiceUpdate(SuzakuVoicePhase.HEARING))
        }

        override fun onEndOfSpeech() = finishing()
        override fun onRmsChanged(rmsdB: Float) = Unit
        override fun onBufferReceived(buffer: ByteArray?) = Unit
        override fun onEvent(eventType: Int, params: Bundle?) = Unit

        override fun onError(error: Int) = fail(when (error) {
            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS -> R.string.voice_permission_needed
            SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT -> R.string.voice_network
            SpeechRecognizer.ERROR_NO_MATCH -> R.string.voice_no_match
            SpeechRecognizer.ERROR_RECOGNIZER_BUSY -> R.string.voice_busy
            SpeechRecognizer.ERROR_SPEECH_TIMEOUT -> R.string.voice_timeout
            SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED, SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE ->
                R.string.voice_language_missing
            else -> R.string.voice_failed
        })

        override fun onResults(results: Bundle?) {
            if (current !== this) return
            val text = best(results)
            if (text.isEmpty()) return fail(R.string.voice_no_match)
            if (text.codePointCount(0, text.length) > 1024 || text.any(Char::isISOControl)) {
                return fail(R.string.voice_invalid)
            }
            detach(cancel = false)
            update(VoiceUpdate(SuzakuVoicePhase.READY, text))
        }

        override fun onPartialResults(partialResults: Bundle?) {
            if (current !== this || processing) return
            val text = best(partialResults)
            if (text.isNotEmpty() && text.length <= 2048) update(VoiceUpdate(SuzakuVoicePhase.HEARING, text))
        }

        private fun best(bundle: Bundle?): String = bundle
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)?.firstOrNull().orEmpty().trim()
    }

    companion object {
        fun available(context: Context) =
            runCatching { SpeechRecognizer.isRecognitionAvailable(context) }.getOrDefault(false)
    }
}

/** The two assistant surfaces share the same single-utterance policy.
 * No partial, old recognizer or spoken command can start a model call. */
internal fun SuzakuChat.speakOnce(
    context: Context,
    active: () -> Boolean,
    submit: () -> Unit,
    update: () -> Unit,
) {
    if (!active()) return
    lateinit var turn: SuzakuChat.Dictation
    val speech = SuzakuVoiceRecognizer(context) { event ->
        if (dictation === turn) {
            if (!active()) stopDictation()
            else if (hear(turn, event)) submit()
            else update()
        }
    }
    turn = listen(speech::stop, speech::cancel) ?: return
    speech.start(language)
}
