package dev.suzaku.android.ime

/**
 * Android can restart a TextView's connection with or without a rotation,
 * losing the composing span but leaving the letters and caret in place.
 * Keep only the IME's own spelling and page for that immediate restart.
 * Never keep the EditorInfo, its surrounding text, or any input connection.
 */
internal class SuzakuRotationDraft(
    private val binding: Any,
    private val app: String,
    private val field: Int,
    private val inputType: Int,
    private val options: Int,
    private val language: SuzakuInputLanguage,
    val start: Int,
    val spelling: String,
    val page: Int,
    private val capturedAtMs: Long,
) {
    val end = start + spelling.length

    // A busy main looper can deliver the expiry callback late.
    fun freshAt(nowMs: Long) = nowMs - capturedAtMs in 0L until LIFETIME_MS

    fun sameCaret(left: Int, right: Int) =
        start >= 0 && end > start && left == end && right == end

    // The retiring editor may report removal of its composing span without
    // moving the selection. A user edit or another range cancels the handoff.
    fun isClosingRange(
        oldLeft: Int, oldRight: Int, left: Int, right: Int, rangeStart: Int, rangeEnd: Int,
    ) = sameCaret(oldLeft, oldRight) && sameCaret(left, right) && rangeStart == -1 && rangeEnd == -1

    // Check every boundary before looking at even the draft-length suffix
    // supplied by the restarted editor. A missing or partial match fails closed.
    fun matches(
        binding: Any?,
        app: String?,
        field: Int,
        inputType: Int,
        options: Int,
        language: SuzakuInputLanguage,
        left: Int,
        right: Int,
        initialSuffix: (Int) -> CharSequence?,
    ): Boolean = this.binding === binding && this.app == app && field > 0 && this.field == field &&
        this.inputType == inputType && this.options == options && this.language == language &&
        sameCaret(left, right) && spelling.contentEquals(initialSuffix(spelling.length))

    companion object {
        const val LIFETIME_MS = 1_000L
    }
}
