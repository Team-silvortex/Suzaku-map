package dev.suzaku.android.ime

import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.inputmethod.CursorAnchorInfo
import android.view.inputmethod.InputConnection
import java.lang.ref.WeakReference
import java.util.concurrent.SynchronousQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/**
 * One voluntary hide on the same live connection. Leave the composing span
 * in the editor. Only an exact cursor anchor can return it to the engine.
 * No read of the surrounding paragraph and no replacement in the host.
 */
internal class SuzakuHiddenDraft(
    val draft: SuzakuRotationDraft,
    val choices: SmartKeyboard.Bookmark?,
    private var previousCaret: Int?,
) {
    // A host may batch both typing and partial conversions until after
    // closing. Its last caret can still describe the previous spelling.
    // A later move back to that position is never an unreported edit.
    fun selectionReported() {
        previousCaret = null
    }

    fun canKeepAt(caret: Int) =
        draft.sameCaret(caret, caret) || caret == previousCaret

    fun canHideRange(start: Int) =
        start == draft.start || start < 0 && previousCaret == draft.start

    private val handler = Handler(Looper.getMainLooper())
    private var expire: Runnable? = null
    private var hiddenAt = -1L
    private var verifyingAt = -1L
    val checking get() = verifyingAt >= 0

    fun hide(discard: () -> Unit) {
        hiddenAt = SystemClock.elapsedRealtime()
        expire = Runnable { discard() }.also { handler.postDelayed(it, RETENTION_MS) }
    }

    fun cancel() {
        expire?.let(handler::removeCallbacks)
        expire = null
        verifyingAt = -1L
    }

    fun check(connection: InputConnection) {
        val deadline = expire ?: return
        if (checking) return
        val now = SystemClock.elapsedRealtime()
        // Handler delays use uptime, which stops during deep sleep.
        val age = now - hiddenAt
        if (age !in 0L until RETENTION_MS) return deadline.run()
        verifyingAt = now
        // Some app connections can block for seconds. Never queue another
        // editor behind one of them or delay the next key.
        handler.postDelayed(deadline, minOf(VERIFY_MS, RETENTION_MS - age))
        // A stalled editor must not keep the retired spelling or choices alive.
        val saved = WeakReference(this)
        val main = handler
        verifier.execute {
            val accepted = try {
                connection.requestCursorUpdates(InputConnection.CURSOR_UPDATE_IMMEDIATE)
            } catch (_: RuntimeException) {
                false
            }
            if (!accepted) main.post { saved.get()?.expire?.run() }
        }
    }

    fun matches(anchor: CursorAnchorInfo): Boolean =
        verifyingAt >= 0 && SystemClock.elapsedRealtime() - verifyingAt in 0L until VERIFY_MS &&
            SystemClock.elapsedRealtime() - hiddenAt in 0L until RETENTION_MS &&
            draft.sameCaret(anchor.selectionStart, anchor.selectionEnd) &&
            anchor.composingTextStart == draft.start && draft.spelling.contentEquals(anchor.composingText)

    companion object {
        private const val RETENTION_MS = 60_000L
        private const val VERIFY_MS = 500L
        private val verifier = ThreadPoolExecutor(
            0, 1, 5, TimeUnit.SECONDS, SynchronousQueue(),
            { task -> Thread(task, "SuzakuCursor") }, ThreadPoolExecutor.DiscardPolicy(),
        )
    }
}
