package dev.suzaku.android.ime

/** A cut in one verified conversion, never an index into the result list. */
internal data class PinyinStep(val label: String, val accepted: String, val remaining: String) {
    val spelling get() = accepted + remaining
}

/** Derive up to two taps from the first answer. Originals remain authoritative
 * for Enter, paging, the wheel and the final editor replacement. */
internal class PinyinParts private constructor(val confirmed: String, val steps: List<PinyinStep>) {
    fun visible(text: String) =
        if (confirmed.isNotEmpty() && text.length > confirmed.length) text.removePrefix(confirmed) else text

    companion object {
        val NONE = PinyinParts("", emptyList())

        private fun boundaries(reading: String, output: String?): Array<String>? = try {
            if (SuzakuNativeBridge.loaded) SuzakuNativeBridge.nativePinyinSegments(reading, output) else null
        } catch (_: UnsatisfiedLinkError) {
            // A previous native library can still offer the complete choices.
            null
        }

        fun derive(
            spelling: String, answer: String?, confirmed: String,
            lookup: (String, String?) -> Array<String>? = ::boundaries,
        ): PinyinParts {
            if (!spelling.startsWith(confirmed) || answer?.startsWith(confirmed) == false) return NONE
            val plain = if (confirmed.isEmpty()) NONE else PinyinParts(confirmed, emptyList())
            val reading = spelling.substring(confirmed.length)
            val output = answer?.substring(confirmed.length)
            if (reading.length !in 3..96 || reading.first().code > 127 ||
                output != null && (output.length !in 3..32 || output.first().code < 128)
            ) return plain
            val pairs = lookup(reading, output) ?: return plain
            if (pairs.size != 2 && pairs.size != 4) return plain
            val result = ArrayList<PinyinStep>(pairs.size / 2)
            var prior = ""
            var rest = reading
            for (i in pairs.indices step 2) {
                val label = pairs[i]
                val tail = pairs[i + 1]
                if (label.length <= prior.length || !label.startsWith(prior) ||
                    output != null && (label.length >= output.length || !output.startsWith(label)) ||
                    output == null && (label.codePointCount(0, label.length) !in 2..6 ||
                        label.codePoints().anyMatch { Character.UnicodeScript.of(it) != Character.UnicodeScript.HAN }) ||
                    tail.isEmpty() || tail.length >= rest.length || !rest.endsWith(tail)
                ) return plain
                result.add(PinyinStep(label, confirmed + label, tail))
                prior = label
                rest = tail
            }
            return PinyinParts(confirmed, result)
        }
    }
}

/** Only consecutive choices form an undo chain. Each step consumes some
 * of at most 96 reading characters. An ordinary edit keeps the accepted text
 * but releases the old spellings and model answers. Never retain a connection. */
internal class PinyinDraft private constructor(val confirmed: String, val undo: Undo?) {
    class Undo(
        val field: Long, val before: String, val step: PinyinStep, val prior: PinyinDraft,
        val answer: SmartKeyboard.Bookmark?,
    )

    fun accept(field: Long, before: String, step: PinyinStep, answer: SmartKeyboard.Bookmark?) =
        PinyinDraft(step.accepted, Undo(field, before, step, this, answer))

    fun withoutUndo() = if (undo == null) this else PinyinDraft(confirmed, null)

    // The service has verified the same field, spelling and caret. Rebind
    // the bounded chain, never the old press or the right to send on edit.
    // If the provider or source changed, keep only the user's accepted text.
    fun forVerifiedReturn(
        field: Long, spelling: String, canReuse: (SmartKeyboard.Bookmark) -> Boolean,
    ): PinyinDraft {
        if (confirmed.isEmpty() || !spelling.startsWith(confirmed)) return EMPTY
        val last = undo ?: return this
        if (last.step.spelling != spelling) return withoutUndo()
        val answer = last.answer?.let {
            if (it.draft.field != last.field || it.draft.spelling != last.before ||
                it.draft.workspace != null || !canReuse(it)
            ) return withoutUndo()
            it.forQuickReturn(field)
        }
        val prior = last.prior.forVerifiedReturn(field, last.before, canReuse)
        return prior.accept(field, last.before, last.step, answer)
    }

    fun edited(previous: String?, text: String): PinyinDraft =
        if (confirmed.isNotEmpty() && previous?.startsWith(confirmed) == true && text.startsWith(confirmed))
            PinyinDraft(confirmed, null)
        else EMPTY

    fun reversal(field: Long, spelling: String, model: Boolean) = undo?.takeIf {
        it.field == field && it.step.spelling == spelling && model == (it.answer != null)
    }

    companion object {
        val EMPTY = PinyinDraft("", null)
    }
}
