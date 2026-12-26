package dev.suzaku.android.ime

import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.SpeechRecognizer

/** Main-looper fake. Intentionally delivers callbacks after close, just like
 * a slow speech service with messages already queued on the binder. */
internal class SyntheticSpeech : VoiceInput {
    lateinit var listener: RecognitionListener
    val languages = mutableListOf<String>()
    var stops = 0
    var cancelled = 0
    var closed = 0

    override fun start(language: String, listener: RecognitionListener) {
        this.listener = listener
        languages.add(language)
        listener.onReadyForSpeech(null)
    }

    fun words(value: String) = Bundle().apply {
        putStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION, arrayListOf(value))
    }

    fun partial(value: String) = listener.onPartialResults(words(value))
    fun finishWith(value: String) = listener.onResults(words(value))

    override fun stop() { stops++ }
    override fun close(cancel: Boolean) {
        if (cancel) cancelled++
        closed++
    }
}
