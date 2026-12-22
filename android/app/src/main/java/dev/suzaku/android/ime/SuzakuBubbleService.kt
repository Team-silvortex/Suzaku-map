package dev.suzaku.android.ime

import android.app.Activity
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.SharedPreferences
import android.content.pm.ServiceInfo
import android.content.res.Configuration
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import android.widget.Toast
import java.lang.ref.WeakReference
import java.util.WeakHashMap

/** A visible, user-started shortcut, independent of the current IME. It
 * never opens a keyboard, a credential, a network connection or a new task
 * on its own. A process restart is not permission to resume the overlay. */
class SuzakuBubbleService : Service() {
    private val store by lazy { SuzakuImeSettingsStore(this) }
    private var window: SuzakuBubbleWindow? = null
    private var visible = false
    private var stopping = false
    private val settingsListener = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
        // Changing language must not rebuild a window under the user's thumb.
        if (store.affectsBubble(key)) refresh()
    }
    private val screenState = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action == Intent.ACTION_SCREEN_OFF) hide() else refresh()
        }
    }

    override fun onBind(intent: Intent?) = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent == null || intent.action == STOP) {
            stop()
            return START_NOT_STICKY
        }
        if (window != null || stopping) return START_NOT_STICKY
        try {
            val notice = notification()
            if (Build.VERSION.SDK_INT >= 34) {
                startForeground(NOTIFICATION_ID, notice, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
            } else {
                startForeground(NOTIFICATION_ID, notice)
            }
        } catch (_: SecurityException) {
            unavailable()
            return START_NOT_STICKY
        } catch (_: IllegalStateException) {
            unavailable()
            return START_NOT_STICKY
        }
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_SCREEN_ON)
            addAction(Intent.ACTION_USER_PRESENT)
        }
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(screenState, filter, RECEIVER_NOT_EXPORTED)
        } else {
            registerReceiver(screenState, filter)
        }
        window = SuzakuBubbleWindow(this, store, ::stop)
        active = WeakReference(this)
        store.watch(settingsListener)
        refresh()
        ShortcutStatus.changed()
        return START_NOT_STICKY
    }

    private fun notification(): Notification {
        val manager = checkNotNull(getSystemService(NotificationManager::class.java))
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL, getString(R.string.bubble_channel), NotificationManager.IMPORTANCE_LOW)
        )
        val open = PendingIntent.getActivity(this, 0, Intent(this, SuzakuPanelActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE)
        val off = PendingIntent.getService(this, 1,
            Intent(this, SuzakuBubbleService::class.java).setAction(STOP), PendingIntent.FLAG_IMMUTABLE)
        return Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_bubble_status)
            .setContentTitle(getString(R.string.app_name))
            .setContentText(getString(R.string.bubble_notification))
            .setOngoing(true)
            .setContentIntent(open)
            .addAction(Notification.Action.Builder(null, getString(R.string.bubble_stop), off).build())
            .build()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        refresh(reconfigure = true)
    }

    private fun refresh(reconfigure: Boolean = false) {
        if (stopping || window == null) return
        if (!Settings.canDrawOverlays(this)) return unavailable()
        if (getSystemService(PowerManager::class.java)?.isInteractive != true ||
            getSystemService(KeyguardManager::class.java)?.isKeyguardLocked != false ||
            foldedIme?.get() != null || privateScreens.isNotEmpty()) {
            hide()
        } else {
            visible = true
            window?.avoidKeyboard(if (keyboardOwner?.get() != null) occupiedHeight else 0)
            window?.show(reconfigure)
        }
    }

    private fun hide() {
        if (!visible) return
        visible = false
        window?.hide()
    }

    private fun unavailable() {
        Toast.makeText(this, R.string.bubble_start_error, Toast.LENGTH_LONG).show()
        stop()
    }

    private fun stop() {
        stopping = true
        hide()
        stopSelf()
    }

    override fun onDestroy() {
        stopping = true
        hide()
        if (window != null) {
            store.unwatch(settingsListener)
            unregisterReceiver(screenState)
            window = null
        }
        if (active?.get() === this) active = null
        stopForeground(STOP_FOREGROUND_REMOVE)
        ShortcutStatus.changed()
        super.onDestroy()
    }

    internal companion object {
        private const val CHANNEL = "keyboard_switcher"
        private const val NOTIFICATION_ID = 47
        private const val STOP = "dev.suzaku.android.ime.STOP_BUBBLE"
        private var active: WeakReference<SuzakuBubbleService>? = null
        private var foldedIme: WeakReference<SuzakuInputMethodService>? = null
        private var keyboardOwner: WeakReference<SuzakuInputMethodService>? = null
        private var occupiedHeight = 0
        private val privateScreens = WeakHashMap<Activity, Boolean>()
        val running get() = active?.get()?.stopping == false

        fun keyboardHeight(ime: SuzakuInputMethodService, height: Int) {
            val owner = keyboardOwner?.get()
            if (height == 0 && owner !== ime) return
            if (owner === ime && occupiedHeight == height) return
            if (height == 0) keyboardOwner = null
            else if (owner !== ime) keyboardOwner = WeakReference(ime)
            occupiedHeight = height
            active?.get()?.window?.avoidKeyboard(height)
        }

        fun folded(ime: SuzakuInputMethodService, visible: Boolean) {
            if (visible) foldedIme = WeakReference(ime)
            else if (foldedIme?.get() === ime) foldedIme = null
            else return
            active?.get()?.refresh()
        }

        fun privateScreen(screen: Activity, visible: Boolean) {
            if (visible) privateScreens[screen] = true else privateScreens.remove(screen)
            active?.get()?.refresh()
        }
    }
}
