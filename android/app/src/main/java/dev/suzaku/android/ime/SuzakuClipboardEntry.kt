package dev.suzaku.android.ime

import android.content.ClipData
import android.content.ClipDescription
import android.os.Build
import java.security.MessageDigest

/** A supplied reader owns empty and unavailable results too. Never fall back to the device. */
internal interface ClipboardPreview {
    val sampleClipboard: (() -> ClipData?)?
}

/** Only this stamp and the short preview survive until the drawer closes.
 * Copies can share a timestamp, a normalized preview or both. */
internal class ClipboardStamp(
    private val copiedAt: Long, private val sensitive: Boolean, value: CharSequence,
) {
    // Stream exact UTF-16 units. Hidden text needs no String copy on preview
    // and two malformed units cannot collapse to the same replacement glyph.
    private val digest = MessageDigest.getInstance("SHA-256").run {
        val bytes = ByteArray(2 * minOf(value.length, 1024))
        var offset = 0
        for (ch in value) {
            bytes[offset++] = ch.code.toByte()
            bytes[offset++] = (ch.code ushr 8).toByte()
            if (offset == bytes.size) {
                update(bytes)
                offset = 0
            }
        }
        update(bytes, 0, offset)
        digest()
    }

    fun matches(other: ClipboardStamp?): Boolean = other != null &&
        copiedAt == other.copiedAt && sensitive == other.sensitive && digest.contentEquals(other.digest)
}

/** A single synchronous read. Never resolve a URI, serialize an Intent or
 * send spans to the receiving editor. Never retain this object in the IME. */
internal class SuzakuClipboardEntry private constructor(
    val text: CharSequence?, val stamp: ClipboardStamp?, val snapshot: SuzakuClipboardSnapshot,
) {
    companion object {
        private val empty = SuzakuClipboardEntry(null, null, SuzakuClipboardPolicy.inspect(null, false))

        fun read(clip: ClipData?): SuzakuClipboardEntry {
            if (clip == null || clip.itemCount == 0) return empty
            val text = clip.getItemAt(0).text?.takeIf { it.isNotEmpty() } ?: return empty
            val key = if (Build.VERSION.SDK_INT >= 33) ClipDescription.EXTRA_IS_SENSITIVE
                else "android.content.extra.IS_SENSITIVE"
            val hidden = clip.description.extras?.getBoolean(key, false) == true
            val stamp = ClipboardStamp(clip.description.timestamp, hidden, text)
            val snapshot = SuzakuClipboardPolicy.inspect(
                text = if (hidden) null else text, secureInput = false,
                sensitiveContent = hidden, contentAvailable = true,
            )
            return SuzakuClipboardEntry(text, stamp, snapshot)
        }
    }
}
