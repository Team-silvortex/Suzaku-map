package dev.suzaku.android.ime

import android.accessibilityservice.AccessibilityService
import android.content.ComponentName
import android.content.Intent
import android.os.Build
import android.view.accessibility.AccessibilityEvent
import android.view.inputmethod.InputMethodManager
import java.lang.ref.WeakReference

/**
 * Optional user-initiated keyboard selection, API 30+. The service never
 * selects anything on connect, app focus, screen changes or an incoming intent.
 * The only possible target is this build's already-enabled keyboard.
 */
class SuzakuShortcutService : AccessibilityService() {
    override fun onServiceConnected() {
        super.onServiceConnected()
        connected = WeakReference(this)
        ShortcutStatus.changed()
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) = Unit
    override fun onInterrupt() = Unit

    private fun detach() {
        if (connected?.get() !== this) return
        connected = null
        ShortcutStatus.changed()
    }

    override fun onUnbind(intent: Intent?): Boolean {
        detach()
        return super.onUnbind(intent)
    }

    override fun onDestroy() {
        detach()
        super.onDestroy()
    }

    internal companion object {
        private var connected: WeakReference<SuzakuShortcutService>? = null
        val available get() = Build.VERSION.SDK_INT >= 30 && connected?.get() != null

        fun turnOff() {
            connected?.get()?.let {
                it.disableSelf()
                it.detach()
            }
        }

        fun activateOwnKeyboard(): Boolean {
            if (Build.VERSION.SDK_INT < 30) return false
            val service = connected?.get() ?: return false
            val self = ComponentName(service, SuzakuInputMethodService::class.java)
            return try {
                val method = service.getSystemService(InputMethodManager::class.java)
                    ?.enabledInputMethodList?.firstOrNull { it.component == self } ?: return false
                service.softKeyboardController.switchToInputMethod(method.id)
            } catch (_: SecurityException) {
                false
            } catch (_: IllegalStateException) {
                false
            }
        }
    }
}

/** Both services and the visible app run on the same main thread. */
internal object ShortcutStatus {
    private val observers = mutableSetOf<() -> Unit>()
    fun observe(observer: () -> Unit) { observers.add(observer) }
    fun remove(observer: () -> Unit) { observers.remove(observer) }
    fun changed() { observers.toList().forEach { it() } }
}
