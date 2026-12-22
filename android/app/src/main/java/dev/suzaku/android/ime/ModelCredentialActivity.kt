package dev.suzaku.android.ime

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.os.Bundle
import android.view.View
import android.view.WindowManager
import android.widget.ArrayAdapter
import android.widget.Spinner
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import java.util.concurrent.Executors

internal fun Activity.excludeContentCapture() {
    if (android.os.Build.VERSION.SDK_INT >= 30) {
        window.decorView.importantForContentCapture =
            android.view.View.IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS
    }
}

/** Local storage and an optional, separate consent. No test call or IME session. */
class ModelCredentialActivity : Activity() {
    private lateinit var endpoint: EditText
    private lateinit var token: EditText
    private lateinit var status: TextView
    private lateinit var save: Button
    private lateinit var remove: Button
    private lateinit var share: Button
    private lateinit var receive: Button
    private var saved: ModelCredentialStore.Entry? = null
    private var grant: AssistantAccess.Grant? = null
    private val model by lazy { findViewById<EditText>(R.id.assistantModel) }
    private val protocol by lazy { findViewById<Spinner>(R.id.assistantProtocol) }
    private val chatStatus by lazy { findViewById<TextView>(R.id.assistantConfigStatus) }
    private val enableChat by lazy { findViewById<Button>(R.id.assistantEnable) }
    private val disableChat by lazy { findViewById<Button>(R.id.assistantDisable) }
    private var epoch = 0L
    private var confirm: AlertDialog? = null

    override fun onCreate(state: Bundle?) {
        setTheme(SuzakuImeSettingsStore(this).appearance.resolve(resources.configuration.uiMode).style)
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        setContentView(R.layout.activity_credential)
        excludeContentCapture()
        endpoint = findViewById(R.id.credentialEndpoint)
        token = findViewById(R.id.credentialToken)
        status = findViewById(R.id.credentialStatus)
        save = findViewById(R.id.credentialSave)
        remove = findViewById(R.id.credentialDelete)
        share = findViewById(R.id.credentialShare)
        receive = findViewById(R.id.credentialReceive)
        if (BuildConfig.ASSISTANT_ONLINE) {
            findViewById<View>(R.id.assistantConfig).visibility = View.VISIBLE
            protocol.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, AssistantAccess.protocols)
            enableChat.setOnClickListener { enableAssistant() }
            disableChat.setOnClickListener { submit(null) { AssistantAccess(applicationContext).disable() } }
        }
        share.setOnClickListener { startPairing(true) }
        receive.setOnClickListener { startPairing(false) }
        findViewById<Button>(R.id.credentialHistory).setOnClickListener { showHistory() }
        findViewById<Button>(R.id.credentialDone).setOnClickListener { finish() }
        save.setOnClickListener {
            if (saved == null) saveCredential()
            else confirm(R.string.credential_replace, R.string.credential_replace_warning, ::saveCredential)
        }
        remove.setOnClickListener {
            confirm(R.string.credential_delete, R.string.credential_delete_warning) {
                token.setText("")
                val previous = saved
                submit(R.string.credential_deleted) { clear(previous) }
            }
        }
    }

    private fun enableAssistant() {
        val entry = saved ?: return
        val previous = grant
        val name = model.text.toString().trim()
        if (token.text.isNotEmpty() || endpoint.text.toString() != entry.endpoint || !AssistantAccess.validModel(name)) {
            chatStatus.setText(R.string.assistant_model_invalid)
            return
        }
        val format = AssistantAccess.protocols[protocol.selectedItemPosition]
        val warning = getString(R.string.assistant_warning, entry.endpoint, name, format)
        confirm(R.string.assistant_enable, warning) {
            submit(null) { AssistantAccess(applicationContext).enable(entry, name, format, previous) }
        }
    }

    private fun displayGrant(access: AssistantAccess.Grant?) {
        val value = access?.takeIf { it.binding == saved?.binding() }
        grant = value
        model.setText(value?.model.orEmpty())
        protocol.setSelection(AssistantAccess.protocols.indexOf(value?.protocol).coerceAtLeast(0))
        chatStatus.text = if (value == null) getString(R.string.assistant_inactive)
            else getString(R.string.assistant_active, value.model)
        enableChat.setText(if (value != null) R.string.assistant_update else R.string.assistant_enable)
        enableChat.isEnabled = saved != null
        disableChat.isEnabled = access != null
        disableChat.visibility = if (access != null) View.VISIBLE else View.GONE
    }

    private fun startPairing(sharing: Boolean) {
        val title = if (sharing) R.string.pair_share else R.string.pair_receive
        val warning = if (sharing) R.string.pair_share_warning else R.string.pair_import_warning
        confirm(title, warning) {
            token.setText("")
            startActivity(Intent(this, CredentialPairActivity::class.java)
                .putExtra(CredentialPairActivity.SHARE, sharing))
        }
    }

    private fun showHistory() {
        val request = epoch
        io.execute {
            val text = runCatching { PairingHistory(applicationContext).display() }
                .getOrNull() ?: getString(R.string.pair_history_error)
            runOnUiThread {
                if (epoch != request || isFinishing || isDestroyed) return@runOnUiThread
                confirm?.dismiss()
                confirm = AlertDialog.Builder(this)
                    .setTitle(R.string.pair_history)
                    .setMessage(getString(R.string.pair_history_intro) + "\n\n" +
                        text.ifEmpty { getString(R.string.pair_history_empty) })
                    .setNegativeButton(android.R.string.cancel, null)
                    .setNeutralButton(R.string.pair_clear) { _, _ ->
                        confirm(R.string.pair_clear, R.string.pair_clear_warning) {
                            submit(R.string.pair_cleared) { PairingHistory(applicationContext).clear() }
                        }
                    }
                    .create().apply {
                        window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                        show()
                    }
            }
        }
    }

    private fun confirm(title: Int, warning: Int, action: () -> Unit) = confirm(title, getString(warning), action)

    private fun confirm(title: Int, warning: String, action: () -> Unit) {
        confirm?.dismiss()
        confirm = AlertDialog.Builder(this)
            .setTitle(title).setMessage(warning)
            .setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton(title) { _, _ -> action() }
            .create().apply {
                window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                show()
                getButton(AlertDialog.BUTTON_POSITIVE).filterTouchesWhenObscured = true
                getButton(AlertDialog.BUTTON_NEGATIVE).requestFocus()
            }
    }

    private fun saveCredential() {
        val url = endpoint.text.toString()
        if (!ModelCredential.validEndpoint(url)) {
            status.setText(R.string.credential_invalid_endpoint)
            return
        }
        val bytes = ModelCredential.copyToken(token.text)
        token.setText("")
        if (bytes == null) {
            status.setText(R.string.credential_invalid_token)
            return
        }
        val previous = saved
        submit(R.string.credential_saved) { save(url, bytes, previous) }
    }

    override fun onStart() {
        super.onStart()
        SuzakuBubbleService.privateScreen(this, true)
        submit(null) {}
    }

    override fun onStop() {
        epoch++
        confirm?.dismiss()
        confirm = null
        token.setText("")
        SuzakuBubbleService.privateScreen(this, false)
        super.onStop()
    }

    private fun submit(success: Int?, work: ModelCredentialStore.() -> Unit) {
        val request = ++epoch
        status.setText(R.string.credential_busy)
        if (BuildConfig.ASSISTANT_ONLINE) {
            enableChat.isEnabled = false
            disableChat.isEnabled = false
        }
        save.isEnabled = false
        share.isEnabled = false
        receive.isEnabled = false
        remove.isEnabled = false
        token.isEnabled = false
        endpoint.isEnabled = false
        val store = ModelCredentialStore(applicationContext)
        io.execute {
            val ok = try {
                store.work()
                true
            } catch (_: Exception) {
                false
            }
            val result = runCatching { store.entry() }
            val access = runCatching { AssistantAccess(applicationContext).read() }.getOrNull()
            runOnUiThread {
                if (request != epoch || isFinishing || isDestroyed) return@runOnUiThread
                saved = result.getOrNull()
                if (BuildConfig.ASSISTANT_ONLINE) displayGrant(access)
                endpoint.setText(saved?.endpoint.orEmpty())
                save.setText(if (saved == null) R.string.credential_save else R.string.credential_replace)
                save.isEnabled = result.isSuccess
                remove.isEnabled = result.isFailure || saved != null
                share.isEnabled = saved?.imported == false
                receive.isEnabled = result.isSuccess
                token.isEnabled = result.isSuccess
                endpoint.isEnabled = result.isSuccess
                status.setText(when {
                    result.isFailure -> R.string.credential_unavailable
                    !ok -> R.string.credential_failed
                    success != null -> success
                    saved?.imported == true -> R.string.pair_imported
                    saved != null -> R.string.credential_present
                    else -> R.string.credential_empty
                })
            }
        }
    }

    private companion object {
        // Serialize operations across recreation, including a pending save and its readback.
        val io = Executors.newSingleThreadExecutor { Thread(it, "SuzakuCredentials") }
    }
}
