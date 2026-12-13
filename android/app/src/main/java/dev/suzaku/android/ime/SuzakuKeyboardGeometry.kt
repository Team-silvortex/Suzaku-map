package dev.suzaku.android.ime

internal enum class SuzakuHand(val code: String) {
    FULL("full"), LEFT("left"), RIGHT("right");

    fun next() = entries[(ordinal + 1) % entries.size]

    fun opposite() = when (this) {
        LEFT -> RIGHT
        RIGHT -> LEFT
        FULL -> null
    }

    companion object {
        fun fromCode(code: String?) = entries.firstOrNull { it.code == code } ?: FULL
    }
}

// All sizes here are in dp. Short windows need room above the IME for the
// editor, even with a fifth row. A landscape tablet can keep normal key sizes.
internal class SuzakuKeyboardGeometry(height: Int, shortSide: Int = 0) {
    val compact = height in 1..499
    val foldTools = !compact && shortSide in 1..439
    val gap = if (compact || foldTools) 3 else 5
    val handTarget = 48
    // The two-row header, margins and keyboard border occupy 110 dp.
    // Reserve 80 dp for the old navigation inset and status bar while
    // rotating. Once in landscape the editor gets that space for text.
    val drawerHeight = when {
        compact -> (height - 110 - 80).coerceIn(120, 254)
        foldTools -> (shortSide - 110 - 80).coerceAtLeast(120)
        else -> 310
    }

    fun keyHeight(rows: Int): Int {
        if (!compact && !foldTools) return 46
        return (drawerHeight / rows.coerceAtLeast(1) - gap).coerceIn(30, if (compact) 44 else 46)
    }

    fun panelWidth(available: Int, hand: SuzakuHand): Int {
        if (hand == SuzakuHand.FULL) return available
        val minimum = if (compact) 368 else 300
        return (available * 85 / 100).coerceIn(minimum, 384).coerceAtMost(available)
    }

    // Keep the controls beside the typing surface even on a wide tablet.
    // Never shrink the keys to make room for extra shortcuts.
    fun handRailLeft(available: Int, hand: SuzakuHand): Int? {
        val inset = panelWidth(available, hand) + 4
        if (inset + handTarget > available) return null
        return when (hand) {
            SuzakuHand.LEFT -> inset
            SuzakuHand.RIGHT -> available - inset - handTarget
            SuzakuHand.FULL -> null
        }
    }
}
