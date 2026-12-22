package dev.suzaku.android.ime

import kotlin.math.PI
import kotlin.math.atan2

/** A view of one immutable native page. Only the original slots may be committed. */
internal data class CandidateItem(val label: String, val slots: List<Int>, val preview: Boolean) {
    val grouped get() = slots.size > 1
    val anchor get() = if (grouped) "group:$label" else "text:$label"
}

internal object SuzakuContinuations {
    // Avoid measuring a whole dictionary entry on every edit. CJK uses a full
    // cell and Latin roughly half. Single words and the draft stay one-tap.
    private fun wide(c: Char) = c in '\u3040'..'\u30ff' || c in '\u3400'..'\u9fff' ||
        c in '\u3000'..'\u303f' || c in '\uff01'..'\uff60'

    private fun width(text: String): Int {
        var width = 0
        for (c in text) {
            width += if (wide(c)) 2 else 1
            if (width >= 48) break
        }
        return width
    }

    // End at a word or CJK character boundary. In particular never display a
    // partial Latin word, number, surrogate pair or emoji as the shared stem.
    private fun stem(first: String, other: String): String {
        val prefix = first.commonPrefixWith(other)
        if (prefix.length == minOf(first.length, other.length)) return ""
        var end = prefix.length
        while (end > 0) {
            val c = prefix[end - 1]
            if ((wide(c) || c.isWhitespace() || c in ",.:;!?") &&
                !extendsCharacter(first[end]) && !extendsCharacter(other[end])
            ) break
            end--
        }
        return prefix.take(end)
    }

    private fun extendsCharacter(c: Char) = c == '\u200d' || c in '\ufe00'..'\ufe0f' ||
        c.category == CharCategory.NON_SPACING_MARK || c.category == CharCategory.COMBINING_SPACING_MARK ||
        c.category == CharCategory.ENCLOSING_MARK

    fun items(state: CandidateRenderState): List<CandidateItem> {
        if (state.mode != CandidateRenderMode.NATIVE) return emptyList()
        val labels = state.labels
        val sizes = labels.map(::width)
        // A separate exact conversion must never be swallowed by its longer forms.
        val eligible = labels.indices.filter { i ->
            sizes[i] >= 16 && labels[i] != state.spelling &&
                labels.none { it.length > labels[i].length && it.startsWith(labels[i]) }
        }
        val covered = BooleanArray(labels.size)
        return buildList {
            for ((i, text) in labels.withIndex()) {
                if (covered[i]) continue
                val prefix = if (i in eligible) eligible.asSequence()
                    .filter { it > i && !covered[it] }
                    .map { stem(text, labels[it]) }
                    .filter { width(it.trimEnd { c -> !c.isLetterOrDigit() }) >= 6 }
                    .minByOrNull(String::length)
                else null
                if (prefix != null) {
                    val slots = eligible.filter { it >= i && !covered[it] && labels[it].startsWith(prefix) }
                    slots.forEach { covered[it] = true }
                    add(CandidateItem(prefix, slots, preview = true))
                } else {
                    add(CandidateItem(text, listOf(i), preview = sizes[i] >= 48 && text != state.spelling))
                }
            }
        }
    }

    /** Two endings may still agree beyond the group stem. Start the small
     * label near their first difference. The hub always uses the whole text. */
    fun cues(item: CandidateItem, labels: List<String>): List<String> {
        val tails = item.slots.map { labels[it].removePrefix(item.label).trimStart() }
        return tails.map { tail ->
            val skip = tails.maxOf { stem(tail, it).length }
            tail.drop(skip).trimStart().ifBlank { tail }
        }
    }
}

/** Angle increases left to right across an upright semicircle. */
internal class FanArc(var radius: Float, var inner: Float, val count: Int) {
    fun angle(index: Int) = PI * (index + 0.5) / count

    fun slot(dx: Float, dy: Float): Int? {
        val squared = dx * dx + dy * dy
        if (count < 2 || radius <= inner || dy > 0 || squared !in inner * inner..radius * radius) return null
        val angle = atan2(-dy.toDouble(), -dx.toDouble())
        return ((if (angle < 0) PI else angle) * count / PI).toInt().coerceIn(0, count - 1)
    }
}
