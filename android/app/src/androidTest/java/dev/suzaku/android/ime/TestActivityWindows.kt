package dev.suzaku.android.ime

import android.accessibilityservice.AccessibilityServiceInfo
import android.app.Activity
import android.app.Instrumentation
import android.os.SystemClock
import android.view.accessibility.AccessibilityWindowInfo
import java.util.concurrent.FutureTask

/** Propagate failures to the JUnit thread instead of crashing the debug app. */
internal fun <T> Instrumentation.testUi(block: () -> T): T {
    val task = FutureTask(block)
    runOnMainSync(task)
    return task.get()
}

/**
 * Close only the activities opened by this test, child first. A successful
 * finish() or an idle main queue can precede window detachment by several
 * frames. Never inspect the contents of the window that takes focus.
 */
internal fun Instrumentation.finishTestWindows(vararg stack: Activity?, timeoutMs: Long = 10_000) {
    val owners = stack.filterNotNull()
    if (owners.isEmpty()) return
    val deadline = SystemClock.uptimeMillis() + timeoutMs
    val automation = uiAutomation
    val info = checkNotNull(automation.serviceInfo)
    val flag = AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS
    if (info.flags and flag == 0) {
        info.flags = info.flags or flag
        automation.serviceInfo = info
    }
    fun focusedApplicationId() = automation.windows.firstOrNull {
        it.type == AccessibilityWindowInfo.TYPE_APPLICATION && it.isFocused
    }?.id
    fun Activity.closeOnce() {
        if (!isFinishing && !isDestroyed) finish()
    }
    fun close(owner: Activity) {
        val old = if (testUi { owner.hasWindowFocus() }) focusedApplicationId() else null
        testUi { owner.closeOnce() }
        var detached: Boolean
        do {
            detached = testUi { owner.window.peekDecorView()?.isAttachedToWindow != true }
            if (detached && focusedApplicationId()?.let { it != old } == true) return
            SystemClock.sleep(60)
        } while (SystemClock.uptimeMillis() < deadline)
        error("Window handoff timed out for ${owner.javaClass.simpleName}, detached=$detached")
    }
    try {
        owners.forEach { close(it) }
    } catch (failure: Throwable) {
        // Even a failed handoff must release any remaining parent.
        testUi { owners.forEach { it.closeOnce() } }
        throw failure
    }
}
