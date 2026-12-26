package dev.suzaku.android.ime

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import android.view.View
import android.widget.Button
import android.widget.CompoundButton
import android.widget.TextView
import android.widget.Toast

internal fun Context.canUseMicrophone() =
    checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

/** Only an explicit press in the launcher requests permission. Opening this
 * page or returning from Android settings cannot start a microphone or a model. */
internal class VoiceSetup(private val screen: Activity, private val reload: () -> Unit) {
    private val setup = screen.findViewById<Button>(R.id.voiceSetup)
    private val body = screen.findViewById<View>(R.id.voiceOptions)
    private val hint = screen.findViewById<TextView>(R.id.voiceSetupHint)
    private val allow = screen.findViewById<Button>(R.id.allowVoice)
    private val practice = screen.findViewById<Button>(R.id.tryVoice)
    private val direct = screen.findViewById<CompoundButton>(R.id.directVoice)
    private val mode = screen.findViewById<TextView>(R.id.voiceModeHint)
    private var grant: AssistantAccess.Grant? = null
    private var denied = false
    private var saving = false
    private var dialog: AlertDialog? = null

    init {
        setup.setOnClickListener {
            if (body.visibility == View.VISIBLE) body.visible(false) else open()
        }
        allow.setOnClickListener {
            if (!allow.isShown || screen.canUseMicrophone()) return@setOnClickListener
            if (needsSettings()) {
                val details = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                    Uri.fromParts("package", screen.packageName, null))
                try {
                    screen.startActivity(details)
                } catch (_: android.content.ActivityNotFoundException) {
                    hint.setText(R.string.voice_denied)
                } catch (_: SecurityException) {
                    hint.setText(R.string.voice_denied)
                }
            } else {
                screen.requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), PERMISSION_REQUEST)
            }
        }
        direct.setOnClickListener {
            val owner = grant
            // The switch reflects the persisted value, never a pending dialog.
            refresh()
            if (owner != null && direct.isShown && direct.isEnabled) {
                if (owner.directVoice) save(owner, false) else explain(owner)
            }
        }
    }

    fun ready() = screen.previewSpeech() != null ||
        (screen.canUseMicrophone() && SuzakuVoiceRecognizer.available(screen))

    private fun needsSettings() = denied &&
        !screen.shouldShowRequestPermissionRationale(Manifest.permission.RECORD_AUDIO)

    fun open() {
        body.visible(true)
        refresh()
        body.post {
            if (!body.isShown) return@post
            val target = when {
                allow.isShown -> allow
                practice.isShown -> practice
                else -> hint
            }
            body.requestRectangleOnScreen(android.graphics.Rect(0, 0, body.width, target.bottom))
        }
    }

    fun permissionResult() {
        denied = !screen.canUseMicrophone()
        refresh()
    }

    fun showGrant(value: AssistantAccess.Grant?) {
        if (value != grant) close()
        grant = value
        refresh()
    }

    fun refresh() {
        val permission = screen.canUseMicrophone()
        if (permission) denied = false
        val auto = grant?.directVoice == true
        setup.setText(when {
            !permission -> R.string.voice_setup
            auto -> R.string.voice_setup_auto
            else -> R.string.voice_setup_review
        })
        if (body.visibility != View.VISIBLE) return
        val available = SuzakuVoiceRecognizer.available(screen)
        hint.setText(when {
            !available -> R.string.voice_missing
            denied -> R.string.voice_denied
            !permission -> R.string.voice_disclosure
            else -> R.string.voice_instructions
        })
        allow.visible(!permission && available)
        allow.setText(if (needsSettings()) R.string.voice_in_settings else R.string.voice_permission_button)
        practice.visible(permission && available && screen.imeSetupStatus().selected)
        direct.visible(BuildConfig.ASSISTANT_ONLINE)
        direct.isChecked = auto
        direct.isEnabled = !saving && grant != null && (auto || permission && available)
        mode.visible(BuildConfig.ASSISTANT_ONLINE)
        mode.text = when {
            grant == null -> screen.getString(R.string.voice_needs_chat)
            auto -> screen.getString(R.string.voice_direct_on, grant?.model)
            else -> screen.getString(R.string.voice_review_on)
        }
    }

    private fun explain(owner: AssistantAccess.Grant) {
        close()
        dialog = AlertDialog.Builder(screen)
            .setTitle(R.string.voice_confirm)
            .setMessage(screen.getString(R.string.voice_consent, owner.slot + 1, owner.model))
            .setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton(R.string.voice_enable) { _, _ ->
                if (screen.canUseMicrophone() && owner == grant) save(owner, true)
            }.show()
        dialog?.getButton(AlertDialog.BUTTON_POSITIVE)?.filterTouchesWhenObscured = true
    }

    private fun save(owner: AssistantAccess.Grant, enabled: Boolean) {
        saving = true
        refresh()
        val app = screen.applicationContext
        byokWorker.execute {
            val success = runCatching { AssistantAccess(app).setDirectVoice(owner, enabled) }.isSuccess
            screen.runOnUiThread {
                if (screen.isFinishing || screen.isDestroyed) return@runOnUiThread
                saving = false
                if (!success) Toast.makeText(screen, R.string.voice_save_failed, Toast.LENGTH_LONG).show()
                reload()
            }
        }
    }

    fun close() {
        dialog?.dismiss()
        dialog = null
    }

    companion object {
        const val ACTION = "dev.suzaku.android.ime.VOICE_SETTINGS"
        const val PERMISSION_REQUEST = 72
    }
}
