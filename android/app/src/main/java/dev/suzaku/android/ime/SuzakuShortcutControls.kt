package dev.suzaku.android.ime

import android.app.Activity
import android.app.AlertDialog
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.view.View
import android.widget.CompoundButton
import android.widget.TextView
import android.widget.Toast

/** Only the visible launcher can start a persistent bubble. A permission
 * previously granted by Android is not a request to start it on next boot. */
internal class SuzakuShortcutControls(private val screen: Activity) {
    private val quick = screen.findViewById<CompoundButton>(R.id.quickSwitch)
    private val quickHint = screen.findViewById<TextView>(R.id.quickSwitchHint)
    private val floating = screen.findViewById<CompoundButton>(R.id.showBubble)
    private var pendingOverlay = false
    private var notice: AlertDialog? = null

    init {
        if (Build.VERSION.SDK_INT < 30) {
            quick.visibility = View.GONE
            quickHint.visibility = View.GONE
        }
        quick.setOnClickListener {
            if (SuzakuShortcutService.available) {
                SuzakuShortcutService.turnOff()
            } else {
                explain(R.string.shortcut_title, R.string.shortcut_disclosure) {
                    launch(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))
                }
            }
            refresh()
        }
        floating.setOnClickListener {
            when {
                SuzakuBubbleService.running -> screen.stopService(Intent(screen, SuzakuBubbleService::class.java))
                Settings.canDrawOverlays(screen) -> startBubble()
                else -> explain(R.string.bubble_grant_title, R.string.bubble_grant_text) {
                    pendingOverlay = launch(Intent(
                        Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:" + screen.packageName)
                    ))
                }
            }
            refresh()
        }
    }

    private fun explain(title: Int, text: Int, agree: () -> Unit) {
        notice?.dismiss()
        notice = AlertDialog.Builder(screen).setTitle(title).setMessage(text)
            .setNegativeButton(R.string.shortcut_reject, null)
            .setPositiveButton(R.string.shortcut_accept) { _, _ -> agree() }
            .show()
        notice?.getButton(AlertDialog.BUTTON_POSITIVE)?.filterTouchesWhenObscured = true
    }

    private fun launch(intent: Intent): Boolean = try {
        screen.startActivity(intent)
        true
    } catch (_: ActivityNotFoundException) {
        Toast.makeText(screen, R.string.shortcut_unavailable, Toast.LENGTH_LONG).show()
        false
    } catch (_: SecurityException) {
        Toast.makeText(screen, R.string.shortcut_unavailable, Toast.LENGTH_LONG).show()
        false
    }

    private fun startBubble() {
        try {
            screen.startForegroundService(Intent(screen, SuzakuBubbleService::class.java))
        } catch (_: IllegalStateException) {
            showError()
        } catch (_: SecurityException) {
            showError()
        }
    }

    private fun showError() {
        Toast.makeText(screen, R.string.bubble_start_error, Toast.LENGTH_LONG).show()
    }

    fun resume() {
        if (pendingOverlay) {
            pendingOverlay = false
            if (Settings.canDrawOverlays(screen)) startBubble()
        }
        refresh()
    }

    fun refresh() {
        quick.isChecked = SuzakuShortcutService.available
        quickHint.setText(if (quick.isChecked) R.string.shortcut_live else R.string.shortcut_one_tap_note)
        floating.isChecked = SuzakuBubbleService.running
    }

    fun close() {
        notice?.dismiss()
        notice = null
        pendingOverlay = false
    }
}
