package dev.suzaku.android.ime

import java.text.BreakIterator
import java.util.Locale
import java.util.regex.Pattern

/** Boundaries in an owned string, expressed in Android's UTF-16 offsets.
 * Keep the iterator local. It retains its input, which may be a draft. */
internal class SuzakuTextElements(private val text: String) {
    private val iterator = if (fallback == null) {
        BreakIterator.getCharacterInstance(Locale.ROOT).also { it.setText(text) }
    } else null

    fun lastStart(): Int = iterator?.preceding(text.length) ?: scan(text.lastIndex, forward = false)

    fun beforeOrAt(offset: Int): Int {
        val breaks = iterator
        if (breaks == null) return scan(offset, forward = false)
        return if (breaks.isBoundary(offset)) offset else breaks.preceding(offset)
    }

    fun afterOrAt(offset: Int): Int {
        val breaks = iterator
        if (breaks == null) return scan(offset, forward = true)
        return if (breaks.isBoundary(offset)) offset else breaks.following(offset)
    }

    // Older desktop JDKs split emoji sequences in their character iterator.
    // Scan from the start there so an odd run of regional indicators pairs
    // correctly. Android 10 has the opposite limitation in its regex engine.
    private fun scan(offset: Int, forward: Boolean): Int {
        val groups = checkNotNull(fallback).matcher(text)
        while (groups.find()) {
            if (groups.end() < offset) continue
            if (offset == groups.start() || offset == groups.end()) return offset
            return if (forward) groups.end() else groups.start()
        }
        return text.length
    }

    companion object {
        private val fallback = BreakIterator.getCharacterInstance(Locale.ROOT).run {
            val pair = "🇯🇵"
            setText(pair)
            if (next() == pair.length) null else Pattern.compile("""\X""")
        }
    }
}
