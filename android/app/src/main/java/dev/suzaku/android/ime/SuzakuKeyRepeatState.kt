package dev.suzaku.android.ime

internal class SuzakuKeyRepeatState(
    val initialDelayMillis: Long = 380L,
    val repeatIntervalMillis: Long = 65L,
) {
    var isActive: Boolean = false
        private set
    var hasRepeated: Boolean = false
        private set
    private var pendingDeletes = 0

    init {
        require(initialDelayMillis > 0L)
        require(repeatIntervalMillis > 0L)
    }

    fun begin(): Long {
        isActive = true
        hasRepeated = false
        pendingDeletes = 0
        return initialDelayMillis
    }

    // A host deletion consumes one Unicode scalar, while Android reports
    // cursor offsets in UTF-16. An editor may acknowledge several at once.
    fun expectHostDeletion() {
        if (isActive && hasRepeated) pendingDeletes++
    }

    fun acknowledgesDeletion(old: Int, new: Int): Boolean {
        if (pendingDeletes == 0 || new < 0 || new >= old) return false
        val distance = old - new
        if (distance > pendingDeletes * 2) return false
        pendingDeletes = (pendingDeletes - distance).coerceAtLeast(0)
        return true
    }

    fun tick(): Long? {
        if (!isActive) {
            return null
        }
        hasRepeated = true
        return repeatIntervalMillis
    }

    fun finish(): Boolean {
        val repeated = isActive && hasRepeated
        isActive = false
        hasRepeated = false
        pendingDeletes = 0
        return repeated
    }
}
