package dev.suzaku.android.ime

internal object SuzakuCompositionSelectionPolicy {
    fun shouldCancel(
        hasComposition: Boolean,
        previousStart: Int,
        newSelectionStart: Int,
        newSelectionEnd: Int,
        composingStart: Int,
        composingEnd: Int,
    ): Boolean {
        if (!hasComposition) {
            return false
        }
        if (composingStart < 0 || composingEnd <= composingStart) {
            return true
        }
        // Typing can move the end. A new start retires the old spelling,
        // even when the caret did not move. A fresh word has no anchor yet.
        if (previousStart >= 0 && previousStart != composingStart) return true
        return newSelectionStart != composingEnd || newSelectionEnd != composingEnd
    }
}
