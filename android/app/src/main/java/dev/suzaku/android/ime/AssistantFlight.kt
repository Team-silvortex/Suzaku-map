package dev.suzaku.android.ime

/** One outstanding physical call per task. Cancellation retires the result
 * immediately. Only the returning worker can release the slot. The callbacks
 * below only operate on native cancellation tickets, never on model I/O. */
internal class AssistantFlight(
    private val clock: () -> Long,
    private val stop: (Long) -> Unit,
) {
    enum class Outcome { RESULT, STOPPED, TIMEOUT, IGNORE }

    private var executing = 0L
    private var valid = false
    private var reported = false
    private var started = 0L
    private var timeout = 0L

    @Synchronized
    fun begin(id: Long, timeoutMs: Long, start: (Long) -> Boolean): Boolean {
        if (id <= 0 || executing != 0L || timeoutMs <= 0) return false
        started = clock()
        if (!start(id)) return false
        timeout = timeoutMs
        executing = id
        valid = true
        reported = false
        return true
    }

    @Synchronized
    fun current(id: Long) = id == executing && valid && clock() - started < timeout

    @Synchronized
    fun cancel(id: Long = executing) {
        if (id == executing && valid) {
            valid = false
            stop(id)
        }
    }

    // A Handler timeout may arrive without a worker result, or may run
    // after a queued completion. Check elapsed time on both paths.
    @Synchronized
    fun poll(id: Long, completed: Boolean): Outcome {
        if (id == 0L || executing != id) return Outcome.IGNORE
        val outcome = when {
            reported -> Outcome.IGNORE
            !valid -> Outcome.STOPPED
            clock() - started >= timeout -> Outcome.TIMEOUT
            completed -> Outcome.RESULT
            else -> return Outcome.IGNORE
        }
        cancel(id)
        reported = true
        if (completed) executing = 0L
        return outcome
    }

    companion object {
        // Matches AssistantPolicy::default() in src/assistant/config.rs.
        const val TIMEOUT_MS = 30_000L
    }
}
