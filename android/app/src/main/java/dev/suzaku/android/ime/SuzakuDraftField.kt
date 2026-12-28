package dev.suzaku.android.ime

/**
 * Identity shared by typing, Write and voluntary hide. It can rule out a
 * different field. Restoring text still needs the surface's caret and draft
 * checks. Keep neither a connection nor an EditorInfo with surrounding text.
 */
internal class SuzakuDraftField private constructor(
    private val binding: Any,
    private val app: String,
    private val field: Int,
    private val inputType: Int,
    private val options: Int,
) {
    // A token identifies a live binding by reference, even if two bindings
    // compare equal. A data class would have the wrong equality here.
    fun matches(next: SuzakuDraftField?) = next != null && binding === next.binding &&
        app == next.app && field == next.field && inputType == next.inputType && options == next.options

    fun matchesAt(next: SuzakuDraftField?, caret: Int?, left: Int, right: Int) =
        matches(next) && caret != null && caret >= 0 && left == caret && right == caret

    companion object {
        fun identify(binding: Any?, app: String?, field: Int, inputType: Int, options: Int): SuzakuDraftField? {
            if (binding == null || app.isNullOrEmpty() || field <= 0) return null
            return SuzakuDraftField(binding, app, field, inputType, options)
        }
    }
}
