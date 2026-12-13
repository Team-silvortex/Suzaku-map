package dev.suzaku.android.ime

/** A restarted field can reuse its connection, and a callback can replace it synchronously. */
internal class SuzakuEditorCallbacks<C : Any>(private val current: () -> C?) {
    var generation = 0L
        private set

    fun invalidate() {
        generation++
    }

    fun owns(field: Long, connection: C?) =
        field == generation && connection != null && current() === connection

    // Only a refusal in the original editor permits the plain text fallback.
    // Recheck after both calls before allowing the caller to clear rendered choices.
    fun dispatch(action: (C) -> Boolean, fallback: (C) -> Unit): Boolean {
        val field = generation
        val connection = current() ?: return false
        if (!action(connection)) {
            if (!owns(field, connection)) return false
            fallback(connection)
        }
        return owns(field, connection)
    }
}
