package dev.suzaku.android.ime

internal data class SuzakuImeRenderSnapshot(
    val displayText: String,
    val selectedIndex: Int,
    val candidateLabels: List<String>,
    val page: Int = 0,
    val pages: Int = 0,
) {
    companion object {
        val EMPTY = SuzakuImeRenderSnapshot(
            displayText = "",
            selectedIndex = 0,
            candidateLabels = emptyList(),
        )

        // Native page indices and candidate indices are both zero-based.
        // -1 means the engine selection is on another page.
        fun fromPage(payload: Array<out String>): SuzakuImeRenderSnapshot {
            val text = payload.firstOrNull() ?: return EMPTY
            val invalid = EMPTY.copy(displayText = text)
            val page = payload.getOrNull(2)?.toIntOrNull() ?: return invalid
            val pages = payload.getOrNull(3)?.toIntOrNull() ?: return invalid
            if (page !in 0 until pages || payload.size !in 5..10) return invalid
            val labels = payload.asList().subList(4, payload.size)
            val selected = payload[1].toIntOrNull()?.takeIf { it in labels.indices } ?: -1
            return SuzakuImeRenderSnapshot(text, selected, labels, page, pages)
        }

        fun fromNativePayload(
            payload: Array<out String>,
            candidateLimit: Int = 6,
        ): SuzakuImeRenderSnapshot {
            if (payload.isEmpty()) {
                return EMPTY
            }
            return SuzakuImeRenderSnapshot(
                displayText = payload[0],
                selectedIndex = payload.getOrNull(1)?.toIntOrNull()?.coerceAtLeast(0) ?: 0,
                candidateLabels = payload.drop(2).take(candidateLimit.coerceAtLeast(0)),
            )
        }
    }
}
