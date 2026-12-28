package dev.suzaku.android.ime

import android.app.Application
import android.content.ClipData

/** Only the disposable instrumentation app has this injection point. */
internal class ImePreviewApplication : Application(), SmartPreview, VoicePreview, ClipboardPreview {
    @Volatile override var sampleClipboard: (() -> ClipData?)? = null

    @Volatile var speech: VoiceInput? = null
    override fun voiceInput() = speech

    @Volatile var sample: ((String, String, String, Boolean) -> Array<String>)? = null
    @Volatile var chat: ((Array<String>) -> Array<String>)? = null

    override fun chatPreview(endpoint: String, turns: Array<String>): Array<String>? {
        if (endpoint != CHAT_ENDPOINT) return null
        return chat?.invoke(turns) ?: arrayOf("unavailable")
    }

    override fun preview(endpoint: String, language: String, spelling: String, before: String, full: Boolean): Array<String>? {
        if (endpoint != PREVIEW_ENDPOINT) return null
        return sample?.invoke(language, spelling, before, full) ?: arrayOf("unavailable")
    }

    companion object {
        const val PREVIEW_ENDPOINT = "https://smart.example.invalid/v1/chat/completions"
        const val CHAT_ENDPOINT = "https://chat.example.invalid/completions"
    }
}
