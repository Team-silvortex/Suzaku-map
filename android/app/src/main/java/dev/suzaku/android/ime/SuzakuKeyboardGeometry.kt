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
internal class SuzakuKeyboardGeometry(height: Int, shortSide: Int = 0, width: Int = 0) {
    val compact = height in 1..499
    // A second vertical strip would cover the space bar on a short phone.
    // Leave at least a small portrait keyboard beside the conversation.
    val sideAssistant = compact && width >= 560

    // Just above the compact cutoff, stacking the command hint over the
    // controls can still hide the editor. Budget for the header, commands,
    // five short rows, system bars and a double-size line in the host.
    val compactCommands = !sideAssistant && height in 1 until (110 + 170 + 5 * 30 + 72 + 60)

    // A wide window can put chat next to the keys. Dictation still
    // replaces the keys in that same window and can grow with the text.
    fun editorReserve(fontScale: Float, dictating: Boolean = false): Int =
        if (sideAssistant && !dictating) 0 else (16 + 22 * fontScale).toInt().coerceIn(40, 64)

    fun assistantWidth(available: Int, hand: SuzakuHand): Int {
        if (!sideAssistant) return 0
        val keys = if (hand == SuzakuHand.FULL) available * 55 / 100 else minOf(384, available - 248)
        return (available - maxOf(300, keys)).coerceAtLeast(0)
    }

    // Small portrait windows can be short AND narrow. Height controls the
    // drawer, while width decides whether tools fit beside the spelling.
    val foldTools = width in 1..439 || (!compact && shortSide in 1..439)
    val handInTools = width in 1..299
    // In landscape the tools already share the spelling row. Leave
    // those 50 dp to the editor and keep at least 120 dp for speech.
    val dictationFloor = (if (compact && !foldTools) 110 else 160) + 120
    // A folded header has four 48 dp keys and 6 dp of margins beside
    // the assistant and draft. Allow a full target for expansion and
    // another for the spelling. The other layouts keep their own tools.
    private val headerControls = when {
        foldTools -> 4 * 48 + 6
        compact -> 344
        else -> 58
    }

    private fun assistantBudget(panel: Int) = panel - headerControls - 2 * 48

    fun inlineExpansion(panel: Int, assistant: Int) = assistant <= assistantBudget(panel)

    /** Keep the key in one place even when there are no suggestions yet.
     * Borrow only spare width, leaving room for both 2 dp spelling insets
     * whenever the measured caption fits. Otherwise keep expansion in More. */
    fun assistantKeyWidth(panel: Int, preferred: Int, caption: Int): Int {
        val budget = assistantBudget(panel)
        if (!foldTools || budget < caption) return preferred
        return minOf(preferred, maxOf(caption, budget - 4))
    }

    val gap = if (compact || foldTools) 3 else 5
    val handTarget = 48
    // During rotation the host can see the old portrait IME height before
    // it receives the landscape one. Budget for both on a short phone.
    // Reserve two 24 dp system bars and a line of text in the editor.
    private val shortHeight = when {
        compact -> height
        foldTools -> shortSide
        else -> 0
    }
    val trimEdges = shortHeight in 1 until (110 + 5 * 33 + 72)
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

    fun rowHeight(rows: Int): Int {
        val normal = keyHeight(rows) + gap
        if (!trimEdges || rows < 5) return normal
        // The two 48 dp controls remain full size. Only spend the extra
        // key spacing when the editor still has room for a caret.
        return ((shortHeight - 96 - 72) / rows).coerceIn(30, normal)
    }

    fun panelWidth(available: Int, hand: SuzakuHand): Int {
        if (hand == SuzakuHand.FULL) return available
        val minimum = if (compact && !foldTools) 368 else 300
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
