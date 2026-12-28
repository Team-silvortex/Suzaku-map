package dev.suzaku.android.ime

import android.os.Handler
import android.os.Looper
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.Executor
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * An editor may take seconds to report its capitalization mode. Only one
 * query travels to the editor at a time. New keystrokes replace the waiting
 * query and invalidate any answer already on the way back to the keyboard.
 * All state below is owned by the IME thread. Only readMode runs off it.
 */
internal class SuzakuCursorCaps(
    private val worker: Executor = ThreadPoolExecutor(
        0, 1, 5, TimeUnit.SECONDS, ArrayBlockingQueue(1),
        { task -> Thread(task, "SuzakuCaps") },
    ),
    private val main: Executor = Executor { handler.post(it) },
) {
    private companion object {
        val handler by lazy { Handler(Looper.getMainLooper()) }
    }

    private class Query(val readMode: () -> Int, val apply: (Boolean) -> Unit)
    private var latest: Query? = null
    private var running = false

    fun request(readMode: () -> Int, apply: (Boolean) -> Unit) {
        latest = Query(readMode, apply)
        if (!running) start()
    }

    fun cancel() {
        latest = null
    }

    private fun start() {
        val query = latest ?: return
        running = true
        worker.execute {
            val mode = try {
                query.readMode()
            } catch (_: RuntimeException) {
                // An editor can close its connection between dispatch and read.
                null
            }
            main.execute {
                running = false
                if (query === latest) {
                    latest = null
                    if (mode != null) query.apply(mode != 0)
                } else {
                    start()
                }
            }
        }
    }
}
