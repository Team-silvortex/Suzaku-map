package dev.suzaku.android.ime

import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2

/** Wheel rendering never turns a model choice into a native candidate index. */
internal interface FanSource {
    val labels: List<String>
    val selectedIndex: Int
}

/** A view of one immutable source. Only its original slots may be committed. */
internal data class CandidateItem(
    val label: String, val slots: List<Int>, val preview: Boolean, val step: PinyinStep? = null,
) {
    val grouped get() = slots.size > 1
    val anchor get() = when {
        step != null -> "step:${step.accepted}"
        grouped -> "group:$label"
        else -> "text:$label"
    }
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
                !splitsNumber(first, end) && !splitsNumber(other, end) &&
                !extendsCharacter(first[end]) && !extendsCharacter(other[end])
            ) break
            end--
        }
        return prefix.take(end)
    }

    // A colon can separate a topic from a time or two parts of the
    // same time. Keep the digits together on both sides of the cut.
    private fun splitsNumber(text: String, end: Int): Boolean {
        val left = text[end - 1]
        val right = text[end]
        val separators = ".,:．，："
        return when {
            left.isDigit() -> right.isDigit() || (right in separators && text.getOrNull(end + 1)?.isDigit() == true)
            right.isDigit() -> left in separators && text.getOrNull(end - 2)?.isDigit() == true
            else -> false
        }
    }

    private fun extendsCharacter(c: Char) = c == '\u200d' || c in '\ufe00'..'\ufe0f' ||
        c.category == CharCategory.NON_SPACING_MARK || c.category == CharCategory.COMBINING_SPACING_MARK ||
        c.category == CharCategory.ENCLOSING_MARK

    // Model responses already form one small set. Keep even alternatives
    // with no common opening reachable from the same preview.
    fun alternatives(labels: List<String>): CandidateItem {
        require(labels.isNotEmpty())
        val first = labels.first()
        val prefix = labels.drop(1).map { stem(first, it) }.minByOrNull { it.length }.orEmpty()
        return CandidateItem(prefix, labels.indices.toList(), preview = true)
    }

    fun items(state: CandidateRenderState): List<CandidateItem> {
        if (state.mode != CandidateRenderMode.NATIVE) return emptyList()
        val labels = state.labels
        // Without a full conversion, keep the raw spelling reachable after
        // the usable words. Enter still targets the untouched native slot.
        val parts = state.parts
        if (parts.steps.isNotEmpty() && labels.singleOrNull() == state.spelling) return buildList {
            for (step in parts.steps) add(CandidateItem(step.label, emptyList(), preview = false, step = step))
            add(CandidateItem(parts.visible(state.spelling), listOf(0), preview = false))
        }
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
                    val preview = sizes[i] >= 48 && text != state.spelling
                    add(CandidateItem(if (preview) text else parts.visible(text), listOf(i), preview))
                    if (i == 0 && !preview) {
                        for (step in parts.steps) {
                            add(CandidateItem(step.label, emptyList(), preview = false, step = step))
                        }
                    }
                }
            }
        }
    }

    /** Two endings may still agree beyond the group stem. Return exact
     * suffixes so the sectors and the hub can share a UTF-16 position. */
    fun cues(item: CandidateItem, labels: List<String>): List<String> {
        val tails = item.slots.map { labels[it].removePrefix(item.label).trimStart() }
        return tails.map { tail ->
            val skip = tails.maxOf { stem(tail, it).length }
            tail.drop(skip).trimStart().ifBlank { tail }
        }
    }

    /** A sector can show just the number when it distinguishes that choice
     * and the rest of the clause repeats. Keep the originals for the hub. */
    fun sectorNumbers(cues: List<String>): List<String?> {
        val numbers = cues.map { cue ->
            if (cue.firstOrNull()?.isDigit() != true) return@map null
            var end = 1
            while (end < cue.length && splitsNumber(cue, end)) end++
            cue.take(end)
        }
        return numbers.mapIndexed { i, number ->
            if (number == null || number == cues[i]) return@mapIndexed number
            val tail = cues[i].drop(number.length)
            if (tail.first() !in ",;!?。，、！？；" || numbers.count { it == number } != 1) return@mapIndexed null
            number.takeIf {
                cues.indices.any { j ->
                    val other = numbers[j]
                    i != j && other != null && cues[j].length == other.length + tail.length && cues[j].endsWith(tail)
                }
            }
        }
    }
}

/** Angle increases left to right across an upright semicircle. */
internal class FanArc(var radius: Float, var inner: Float, val count: Int) {
    // The guide has its own hit band, between the sector labels and the
    // scrollable sentence. Both bands share exactly the same angular stops.
    var railWidth = 0f
    val track get() = inner - railWidth / 2
    val hub get() = (inner - railWidth).coerceAtLeast(1f)
    fun angle(index: Int) = PI * (index + 0.5) / count

    fun direction(dx: Float, dy: Float): Double? {
        val squared = dx * dx + dy * dy
        if (count < 2 || radius <= inner || dy > 0 || squared !in hub * hub..radius * radius) return null
        val angle = atan2(-dy.toDouble(), -dx.toDouble())
        return if (angle < 0) PI else angle
    }

    fun slot(dx: Float, dy: Float, holding: Int? = null): Int? {
        val angle = direction(dx, dy) ?: return null
        // A few degrees of hysteresis on a drag prevent alternating haptics
        // when a thumb comes to rest directly over a sector boundary.
        if (holding != null && holding in 0 until count &&
            abs(angle - this.angle(holding)) < PI * 0.57 / count
        ) return holding
        return (angle * count / PI).toInt().coerceIn(0, count - 1)
    }
}
