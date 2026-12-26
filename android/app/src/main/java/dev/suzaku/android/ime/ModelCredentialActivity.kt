package dev.suzaku.android.ime

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.os.Bundle
import android.view.View
import android.view.WindowManager
import android.net.Uri
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.TextView

internal fun Activity.excludeContentCapture() = window.decorView.excludeContentCapture()

internal fun View.excludeContentCapture() {
    if (android.os.Build.VERSION.SDK_INT >= 30) {
        importantForContentCapture = View.IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS
    }
}

/** Personal BYOK setup. The secure form never restores, displays or passes
 * an existing bearer to a view, an Intent or an external browser. */
class ModelCredentialActivity : Activity() {
    internal companion object {
        const val SET_UP_TYPING = "dev.suzaku.android.ime.SET_UP_TYPING"
    }

    private val endpoint by lazy { findViewById<EditText>(R.id.credentialEndpoint) }
    private val token by lazy { findViewById<EditText>(R.id.credentialToken) }
    private val status by lazy { findViewById<TextView>(R.id.credentialStatus) }
    private val save by lazy { button(R.id.credentialSave) }
    private val edit by lazy { button(R.id.credentialEdit) }
    private val remove by lazy { button(R.id.credentialDelete) }
    private val share by lazy { button(R.id.credentialShare) }
    private val receive by lazy { button(R.id.credentialReceive) }
    private val done by lazy { button(R.id.credentialDone) }
    private var saved: ModelCredentialStore.Entry? = null
    private var tasks: ByokTasks? = null
    private var template: ByokTemplate? = null
    private var slot: Int? = null
    private var navigation: ByokServicePanel? = null
    private var unavailable = false
    private var editing = false
    private var epoch = 0L
    private var confirm: AlertDialog? = null
    private enum class Page(val tab: Int) {
        SERVICE(R.id.tabService), MODEL(R.id.tabModel), TYPING(R.id.tabTyping), CHAT(R.id.tabChat)
    }
    private var page = Page.SERVICE
    private val pagesAvailable get() = tasks != null && saved != null && !editing

    // Switching pages changes only which part of the proposal is visible.
    // Keep one model editor, one set of controls and two independent grants.
    private fun selectPage(next: Page) {
        val previous = page
        page = if (pagesAvailable) next else Page.SERVICE
        if (page != previous) currentFocus?.let {
            getSystemService(InputMethodManager::class.java)?.hideSoftInputFromWindow(it.windowToken, 0)
            it.clearFocus()
        }
        val service = page == Page.SERVICE
        val model = page == Page.MODEL
        part(R.id.setupTabs).visible(pagesAvailable)
        part(R.id.servicePage).visible(service)
        tasks?.show(!service)
        part(R.id.tryCard).visible(model)
        part(R.id.grantCard).visible(!service && !model)
        part(R.id.typingPage).visible(page == Page.TYPING)
        part(R.id.chatPage).visible(page == Page.CHAT)
        Page.entries.forEach { button(it.tab).isSelected = it == page }
        if (page != previous) part(R.id.credentialScroll).scrollTo(0, 0)
    }

    internal fun editModel() = selectPage(Page.MODEL)

    private fun button(id: Int): Button = findViewById(id)
    private fun part(id: Int): View = findViewById(id)

    override fun onCreate(state: Bundle?) {
        setTheme(SuzakuImeSettingsStore(this).appearance.resolve(resources.configuration.uiMode).style)
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        setContentView(R.layout.activity_credential)
        excludeContentCapture()
        slot = state?.takeIf { it.containsKey("service") }?.getInt("service")
            ?.takeIf { it in ModelCredentialStore.slots }
        if (BuildConfig.ASSISTANT_ONLINE) {
            page = Page.entries.firstOrNull { it.name == state?.getString("setupPage") } ?: Page.SERVICE
            tasks = ByokTasks(this)
            navigation = ByokServicePanel(this, byokWorker, state?.getBoolean("advanced") == true, ::mode, ::selectService)
            Page.entries.forEach { item ->
                button(item.tab).setOnClickListener { if (pagesAvailable) selectPage(item) }
            }
            button(R.id.goToTyping).setOnClickListener { selectPage(Page.TYPING) }
        } else {
            findViewById<TextView>(R.id.credentialTitle).setText(R.string.credential_title)
            findViewById<TextView>(R.id.credentialIntro).setText(R.string.credential_intro)
            findViewById<TextView>(R.id.endpointLabel).setText(R.string.byok_exact_endpoint)
            findViewById<TextView>(R.id.keyStep).setText(R.string.credential_token)
            template = ByokTemplate.CUSTOM
            part(R.id.providerChoice).visible(false)
            part(R.id.providerCustom).visible(false)
            part(R.id.showKeyHelp).visible(false)
        }
        ByokTemplate.entries.forEach { item ->
            button(item.button).setOnClickListener { provider(item) }
        }
        button(R.id.showKeyHelp).setOnClickListener {
            val show = part(R.id.keyHelp).visibility != View.VISIBLE
            part(R.id.keyHelp).visible(show)
            button(R.id.showKeyHelp).setText(if (show) R.string.byok_key_close else R.string.byok_key_help)
        }
        button(R.id.openKeyPage).setOnClickListener {
            when (template) {
                ByokTemplate.OPENAI -> browse("https://platform.openai.com/api-keys")
                ByokTemplate.DEEPSEEK -> browse("https://platform.deepseek.com/")
                else -> Unit
            }
        }
        button(R.id.openModelsPage).setOnClickListener {
            when (template) {
                ByokTemplate.OPENAI -> browse("https://developers.openai.com/api/docs/models")
                ByokTemplate.DEEPSEEK -> browse("https://api-docs.deepseek.com/")
                else -> Unit
            }
        }
        endpoint.onInput {
            // Editing the destination must never carry an unsubmitted key over
            // to a different recipient, including another custom API.
            if (token.text.isNotEmpty()) {
                token.setText("")
                token.error = getString(R.string.tune_key_cleared)
            }
            val exact = if (BuildConfig.ASSISTANT_ONLINE && endpoint.text.toString() != saved?.endpoint) {
                ByokProfile.endpoint(endpoint.text.toString())
            } else null
            val hint = findViewById<TextView>(R.id.fullDestination)
            hint.visible(exact != null && endpoint.text.toString() != exact)
            hint.text = if (exact == null) "" else getString(R.string.byok_destination, exact)
        }
        share.setOnClickListener { startPairing(true) }
        receive.setOnClickListener { startPairing(false) }
        button(R.id.credentialHistory).setOnClickListener { showHistory() }
        done.setOnClickListener {
            if (tasks?.active == true && !editing) setResult(RESULT_OK)
            finish()
        }
        edit.setOnClickListener {
            tasks?.stop()
            token.setText("")
            resetProvider()
            showEditor(!editing)
        }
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

    override fun onSaveInstanceState(out: Bundle) {
        slot?.let { out.putInt("service", it) }
        out.putBoolean("advanced", navigation?.advanced == true)
        out.putString("setupPage", page.name)
        super.onSaveInstanceState(out)
    }

    private fun mode(advanced: Boolean) {
        tasks?.mode(advanced)
        part(R.id.credentialManage).visible(unavailable || (saved != null && (advanced || editing)))
    }

    private fun selectService(next: Int) {
        token.setText("")
        slot = next
        editing = false
        template = null
        endpoint.setText("")
        submit(null, R.id.keyStep) {}
    }

    private fun resetProvider() {
        val choice = when {
            !BuildConfig.ASSISTANT_ONLINE -> ByokTemplate.CUSTOM
            saved != null -> ByokTemplate.forEndpoint(saved?.endpoint)
            else -> null
        }
        endpoint.setText(saved?.endpoint.takeIf { choice == ByokTemplate.CUSTOM }.orEmpty())
        provider(choice)
        part(R.id.keyHelp).visible(false)
        button(R.id.showKeyHelp).setText(R.string.byok_key_help)
    }

    private fun provider(choice: ByokTemplate?) {
        if (choice != template) {
            token.setText("")
            token.error = null
        }
        template = choice
        ByokTemplate.entries.forEach { button(it.button).markChoice(it == choice) }
        part(R.id.serviceFields).visible(choice != null)
        if (choice == null) return
        val preset = choice.endpoint != null
        val deepSeek = choice == ByokTemplate.DEEPSEEK
        findViewById<TextView>(R.id.openAIEndpoint).apply {
            visible(preset)
            text = choice.endpoint.orEmpty()
        }
        part(R.id.customEndpointForm).visible(!preset)
        part(R.id.openKeyPage).visible(preset)
        part(R.id.openModelsPage).visible(preset)
        button(R.id.openKeyPage).setText(if (deepSeek) R.string.byok_deepseek_console else R.string.byok_keys_link)
        button(R.id.openModelsPage).setText(if (deepSeek) R.string.byok_deepseek_models else R.string.byok_models_link)
        findViewById<TextView>(R.id.providerHelp).setText(choice.help)
    }

    private fun showEditor(show: Boolean) {
        editing = show
        edit.setText(if (show) R.string.byok_collapse else R.string.byok_edit)
        part(R.id.credentialForm).visible(show)
        selectPage(page)
        mode(navigation?.advanced ?: true)
        val ready = tasks?.active == true && !show
        done.setText(if (ready) R.string.byok_ready else R.string.byok_back)
        done.markChoice(ready)
    }

    private fun browse(address: String) {
        token.setText("")
        try {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(address)).addCategory(Intent.CATEGORY_BROWSABLE))
        } catch (_: android.content.ActivityNotFoundException) {
            status.setText(R.string.byok_browser_error)
        }
    }

    internal fun reveal(view: View) {
        view.post {
            if (view.isShown && !isFinishing && !isDestroyed) {
                val area = android.graphics.Rect(0, 0, view.width, view.height)
                view.requestRectangleOnScreen(area, false)
            }
        }
    }

    internal fun authorize(
        task: AssistantAccess.Task, entry: ModelCredentialStore.Entry, profile: ByokProfile,
        previous: AssistantAccess.Grant?,
    ) {
        val access = AssistantAccess(applicationContext, task)
        submit(null, R.id.grantCard) { access.enable(entry, profile.model, profile.protocol, previous, profile.typing) }
    }

    internal fun disable(task: AssistantAccess.Task, expected: AssistantAccess.Grant) {
        val access = AssistantAccess(applicationContext, task)
        submit(null, R.id.grantCard) { access.disable(expected) }
    }

    private fun startPairing(sharing: Boolean) {
        val title = if (sharing) R.string.pair_share else R.string.pair_receive
        val warning = if (sharing) R.string.pair_share_warning else R.string.pair_import_warning
        confirm(title, warning) {
            token.setText("")
            startActivity(Intent(this, CredentialPairActivity::class.java)
                .putExtra(CredentialPairActivity.SLOT, slot ?: return@confirm)
                .putExtra(CredentialPairActivity.SHARE, sharing))
        }
    }

    private fun showHistory() {
        val request = epoch
        byokWorker.execute {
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

    internal fun confirm(title: Int, warning: String, action: () -> Unit) {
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
        val selected = template ?: return
        val url = when {
            selected.endpoint != null -> selected.endpoint
            // Never reinterpret the scope of an existing credential or an offline transfer.
            !BuildConfig.ASSISTANT_ONLINE || endpoint.text.toString() == saved?.endpoint ->
                endpoint.text.toString().takeIf(ModelCredential::validEndpoint)
            else -> ByokProfile.endpoint(endpoint.text.toString())
        }
        if (url == null) {
            endpoint.error = getString(R.string.credential_invalid_endpoint)
            endpoint.requestFocus()
            return
        }
        val bytes = ModelCredential.copyToken(token.text)
        token.setText("")
        if (bytes == null) {
            token.error = getString(R.string.credential_invalid_token)
            token.requestFocus()
            return
        }
        getSystemService(InputMethodManager::class.java)?.hideSoftInputFromWindow(token.windowToken, 0)
        val previous = saved
        submit(R.string.credential_saved, R.id.tryCard) { save(url, bytes, previous) }
    }

    override fun onStart() {
        super.onStart()
        SuzakuBubbleService.privateScreen(this, true)
        submit(null) {}
    }

    override fun onStop() {
        epoch++
        navigation?.stop()
        tasks?.stop()
        confirm?.dismiss()
        confirm = null
        token.setText("")
        SuzakuBubbleService.privateScreen(this, false)
        super.onStop()
    }

    private fun submit(success: Int?, focus: Int = 0, work: ModelCredentialStore.() -> Unit) {
        val request = ++epoch
        status.setText(R.string.credential_busy)
        tasks?.stop()
        tasks?.lock(true)
        Page.entries.forEach { button(it.tab).isEnabled = false }
        navigation?.stop()
        navigation?.lock(true)
        listOf(save, edit, share, receive, remove, token, endpoint, done,
            button(R.id.credentialHistory)).forEach { it.isEnabled = false }
        ByokTemplate.entries.forEach { button(it.button).isEnabled = false }
        val requested = slot
        val app = applicationContext
        byokWorker.execute {
            val initial = requested ?: ByokServices.read(app).preferred
            val store = ModelCredentialStore(app, initial)
            val ok = runCatching { store.work() }.isSuccess
            val services = ByokServices.read(app)
            val current = if (ok && success == R.string.credential_deleted) services.preferred else initial
            val result = runCatching { ModelCredentialStore(app, current).entry() }
            val remembered = if (BuildConfig.ASSISTANT_ONLINE) {
                result.getOrNull()?.let { runCatching { ByokDefaults(app, current).read(it) }.getOrNull() }
            } else null
            runOnUiThread {
                if (request != epoch || isFinishing || isDestroyed) return@runOnUiThread
                val changed = saved != result.getOrNull() || slot == null
                slot = current
                saved = result.getOrNull()
                unavailable = result.isFailure
                tasks?.display(saved, services, remembered)
                navigation?.display(current, services)
                navigation?.lock(false)
                if (changed) {
                    token.setText("")
                    resetProvider()
                } else provider(template)
                val destination = findViewById<TextView>(R.id.savedEndpoint)
                destination.visible(saved != null)
                destination.text = saved?.endpoint.orEmpty()
                edit.visible(saved != null)
                edit.isEnabled = saved != null
                done.isEnabled = true
                Page.entries.forEach { button(it.tab).isEnabled = true }
                showEditor(result.isSuccess && (saved == null || (!changed && editing)))
                val forTyping = intent.action == SET_UP_TYPING && tasks != null
                if (forTyping && requested == null && services.slots.size > 1) {
                    // The user tapped Choose service in the keyboard. Do not
                    // silently route typing to the currently selected chat slot.
                    selectPage(Page.SERVICE)
                    navigation?.chooseForTyping()
                } else if (!ok || result.isFailure || success == R.string.credential_deleted) selectPage(Page.SERVICE)
                else if (success == R.string.credential_saved && tasks != null) selectPage(Page.MODEL)
                else if (forTyping && pagesAvailable && (focus == R.id.keyStep || requested == null)) {
                    val proposed = services.typingProposal(checkNotNull(saved), remembered)
                    selectPage(if (proposed.valid) Page.TYPING else Page.MODEL)
                }
                save.setText(if (saved == null) R.string.credential_save else R.string.credential_replace)
                save.isEnabled = result.isSuccess
                remove.isEnabled = result.isFailure || saved != null
                share.isEnabled = saved?.imported == false
                receive.isEnabled = result.isSuccess
                token.isEnabled = result.isSuccess
                endpoint.isEnabled = result.isSuccess
                button(R.id.credentialHistory).isEnabled = true
                ByokTemplate.entries.forEach { button(it.button).isEnabled = result.isSuccess }
                status.setText(when {
                    result.isFailure -> R.string.credential_unavailable
                    !ok -> R.string.credential_failed
                    success == R.string.credential_saved && tasks == null -> R.string.credential_present
                    success != null -> success
                    saved?.imported == true -> R.string.pair_imported
                    saved != null -> R.string.credential_present
                    tasks != null -> R.string.byok_new
                    else -> R.string.credential_empty
                })
                if (!ok || result.isFailure) reveal(status)
                else if (focus != 0 && tasks != null) reveal(part(focus))
            }
        }
    }

}
