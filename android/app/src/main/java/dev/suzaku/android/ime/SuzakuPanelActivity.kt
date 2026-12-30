package dev.suzaku.android.ime

import android.app.Activity
import android.content.Context
import android.database.ContentObserver
import android.os.Handler
import android.os.Looper
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.WindowInsets
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.CompoundButton
import android.widget.EditText
import android.widget.TextView

private const val MODEL_SETUP = 71

/** The local exercise never changes its policy. Its keyboard can ask the
 * foreground activity to focus the separate trial field, with no payload. */
class LocalPracticeField(context: Context, attrs: android.util.AttributeSet?) : EditText(context, attrs) {
    internal companion object {
        const val TRY_AI = "dev.suzaku.android.ime.TRY_AI"
    }

    internal var tryTyping: (() -> Unit)? = null

    override fun onPrivateIMECommand(action: String, data: Bundle?): Boolean {
        if (action != TRY_AI) return super.onPrivateIMECommand(action, data)
        if (!BuildConfig.ASSISTANT_ONLINE || !isShown || !hasFocus() || !hasWindowFocus()) return false
        val open = tryTyping ?: return false
        open()
        return true
    }
}

/** Navigation between two surfaces in this process. A tap requests one empty
 * tool, never a microphone start or a send. Rebinding the same exercise must
 * not replay it. No view, editor content or connection survives here. */
internal enum class PracticeTool {
    ASSISTANT, VOICE;

    companion object {
        const val SHOW = "dev.suzaku.android.ime.SHOW_PRACTICE_TOOL"
        private var instance = 0L
        private var request: Pair<String, PracticeTool>? = null

        fun bind(editor: EditText) {
            editor.privateImeOptions = "$SHOW.${++instance}"
            editor.setOnFocusChangeListener { _, focused -> if (!focused) cancel(editor) }
        }

        fun request(editor: EditText, tool: PracticeTool?) {
            request = tool?.let { checkNotNull(editor.privateImeOptions) to it }
        }

        fun pending(editor: EditText) = request?.first?.let { it == editor.privateImeOptions } == true

        fun cancel(editor: EditText) {
            if (pending(editor)) request = null
        }

        fun take(info: EditorInfo?, app: String): PracticeTool? {
            val (owner, tool) = request ?: return null
            if (info?.packageName != app || info.fieldId != R.id.assistantPractice ||
                info.privateImeOptions != owner) return null
            request = null
            return tool
        }
    }
}

class SuzakuPanelActivity : Activity() {
    private enum class Section(val tab: Int, val body: Int) {
        HOME(R.id.panelTabHome, R.id.setupScroll),
        TYPING(R.id.panelTabTyping, R.id.typingScroll),
        THEME(R.id.panelTabTheme, R.id.themeScroll),
        TOOLS(R.id.panelTabTools, R.id.toolsScroll)
    }
    private var section = Section.HOME
    private lateinit var setupStatus: TextView
    private lateinit var showImePickerButton: Button
    private lateinit var panelSettingsAutoCapitalization: CompoundButton
    private lateinit var panelSettingsNumberRow: CompoundButton
    private lateinit var panelSettingsHapticFeedback: CompoundButton
    private lateinit var panelSettingsStatus: TextView
    private lateinit var settingsStore: SuzakuImeSettingsStore
    private lateinit var appearance: SuzakuAppearancePicker
    private lateinit var examples: KeyboardExamples
    private val layouts = listOf(
        R.id.panelHandLeft to SuzakuHand.LEFT,
        R.id.panelHandFull to SuzakuHand.FULL,
        R.id.panelHandRight to SuzakuHand.RIGHT,
    )
    private lateinit var renderedSkin: SuzakuSkin
    private var syncingSettingsControls = false
    private var smartEnabled = false
    private var localSelected = false
    private var tapOnly = false
    private var modelRead = 0
    private var tryAfterSetup = false
    private var practiceKeyboardPending = false
    private val modelStatus: () -> Unit = ::refreshModelCard
    private lateinit var shortcuts: SuzakuShortcutControls
    private lateinit var speech: VoiceSetup
    private lateinit var practice: EditText
    private val refreshShortcuts: () -> Unit = {
        shortcuts.refresh()
        refreshSetupStatus()
    }

    private val keyboardObserver = object : ContentObserver(Handler(Looper.getMainLooper())) {
        override fun onChange(selfChange: Boolean) {
            refreshSetupStatus()
            speech.refresh()
        }
    }

    override fun onStart() {
        super.onStart()
        ShortcutStatus.observe(refreshShortcuts)
        if (BuildConfig.ASSISTANT_ONLINE) SmartRequests.observeStatus(modelStatus)
        contentResolver.registerContentObserver(
            Settings.Secure.getUriFor(Settings.Secure.DEFAULT_INPUT_METHOD), false, keyboardObserver,
        )
    }

    override fun onStop() {
        practiceKeyboardPending = false
        modelRead++
        if (BuildConfig.ASSISTANT_ONLINE) SmartRequests.removeStatus(modelStatus)
        ShortcutStatus.remove(refreshShortcuts)
        contentResolver.unregisterContentObserver(keyboardObserver)
        super.onStop()
    }

    override fun onDestroy() {
        speech.close()
        shortcuts.close()
        super.onDestroy()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        settingsStore = SuzakuImeSettingsStore(this)
        renderedSkin = activeSkin()
        setTheme(renderedSkin.style)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_panel)
        excludeContentCapture()
        bindViews()
        practice = findViewById(R.id.assistantPractice)
        PracticeTool.bind(practice)
        findViewById<LocalPracticeField>(R.id.practiceField).tryTyping = {
            if (section == Section.HOME && imeSetupStatus().selected) setAssistantPractice(true)
        }
        shortcuts = SuzakuShortcutControls(this)
        speech = VoiceSetup(this, ::refreshModelCard)
        configureSetupActions()
        configurePreferenceControls()
        Section.entries.forEach { page ->
            findViewById<Button>(page.tab).setOnClickListener { select(page) }
        }
        val restored = Section.entries.firstOrNull { it.name == savedInstanceState?.getString("section") }
        if (restored != null) select(restored) else navigate(intent, initial = true)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        navigate(intent)
    }

    private fun navigate(intent: Intent, initial: Boolean = false) {
        when (intent.action) {
            VoiceSetup.ACTION -> showVoiceSetup()
            Intent.ACTION_APPLICATION_PREFERENCES -> select(Section.TYPING)
            else -> if (initial) select(Section.HOME)
        }
    }

    private fun showVoiceSetup() {
        select(Section.TYPING)
        speech.open()
    }

    override fun onPause() {
        practiceKeyboardPending = false
        PracticeTool.cancel(practice)
        examples.close()
        super.onPause()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putString("section", section.name)
        super.onSaveInstanceState(outState)
    }

    private fun select(next: Section) {
        examples.close()
        if (section != next) {
            practiceKeyboardPending = false
            tryAfterSetup = false
            // Keep the private and smart exercises separate and in memory.
            // Switching pages never transfers or submits either draft.
            (currentFocus as? EditText)?.let { editor ->
                getSystemService(InputMethodManager::class.java)?.hideSoftInputFromWindow(editor.windowToken, 0)
                editor.clearFocus()
            }
        }
        section = next
        Section.entries.forEach { page ->
            findViewById<Button>(page.tab).isSelected = page == section
            findViewById<View>(page.body).visibility = if (page == section) View.VISIBLE else View.GONE
        }
        if (section == Section.TOOLS) refreshDetails()
        if (section == Section.TYPING || section == Section.THEME) syncPreferenceControls(settingsStore.load())
    }

    override fun onResume() {
        super.onResume()
        if (renderedSkin != activeSkin()) {
            recreate()
            return
        }
        shortcuts.resume()
        speech.refresh()
        refreshSetupStatus()
        refreshModelCard()
        syncPreferenceControls(settingsStore.load())
        refreshDetails()
    }

    @Deprecated("Activity permission callback for API 29")
    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, results: IntArray) {
        if (requestCode == VoiceSetup.PERMISSION_REQUEST && !isFinishing) speech.permissionResult()
    }

    private fun bindViews() {
        setupStatus = findViewById(R.id.setupStatus)
        showImePickerButton = findViewById(R.id.showImePickerButton)
        panelSettingsAutoCapitalization = findViewById(R.id.panelSettingsAutoCapitalization)
        panelSettingsNumberRow = findViewById(R.id.panelSettingsNumberRow)
        panelSettingsHapticFeedback = findViewById(R.id.panelSettingsHapticFeedback)
        panelSettingsStatus = findViewById(R.id.panelSettingsStatus)
    }

    // A switch back to another keyboard must not make these features disappear.
    // Let Android ask the user to select the keyboard. Do not grant anything
    // or carry a pending editor or tool across that selection.
    private fun openPracticeTool(tool: PracticeTool) {
        val status = imeSetupStatus()
        when {
            !status.selected -> SuzakuImeHandoff.perform(
                this, if (status.enabled) KeyboardAction.PICK else KeyboardAction.SETUP,
            )
            tool == PracticeTool.VOICE && !speech.ready() -> showVoiceSetup()
            else -> {
                if (section != Section.HOME) select(Section.HOME)
                setAssistantPractice(true, tool)
            }
        }
    }

    @Suppress("DEPRECATION")
    private fun configureSetupActions() {
        findViewById<Button>(R.id.homeAssistant).setOnClickListener {
            if (it.isShown) openPracticeTool(PracticeTool.ASSISTANT)
        }
        for (button in listOf(R.id.homeVoice, R.id.tryVoice)) {
            findViewById<Button>(button).setOnClickListener {
                if (it.isShown) openPracticeTool(PracticeTool.VOICE)
            }
        }
        findViewById<Button>(R.id.tryAssistant).setOnClickListener {
            val editor = findViewById<EditText>(R.id.assistantPractice)
            setAssistantPractice(editor.visibility != View.VISIBLE)
            refreshSetupStatus()
        }
        findViewById<Button>(R.id.manageCredential).setOnClickListener {
            startActivityForResult(Intent(this, ModelCredentialActivity::class.java), MODEL_SETUP)
        }
        for (action in listOf(R.id.openImeSettingsButton, R.id.manageKeyboards)) {
            findViewById<Button>(action).setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        }
        findViewById<Button>(R.id.restoreKeyboard).setOnClickListener {
            SuzakuImeHandoff.perform(this, KeyboardAction.PREVIOUS)
            refreshSetupStatus()
        }
        findViewById<View>(R.id.keyboardDetailsToggle).apply {
            contentDescription = getString(R.string.setup_details)
            setOnClickListener {
                val details = this@SuzakuPanelActivity.findViewById<View>(R.id.keyboardDetails)
                val open = details.visibility != View.VISIBLE
                details.visibility = if (open) View.VISIBLE else View.GONE
                findViewById<View>(R.id.keyboardDetailsArrow).rotation = if (open) 180f else 0f
                it.contentDescription = getString(if (open) R.string.setup_hide_details else R.string.setup_details)
                if (open) {
                    refreshDetails()
                    details.post {
                        if (details.isShown) details.requestRectangleOnScreen(
                            android.graphics.Rect(0, 0, details.width, details.height),
                        )
                    }
                }
            }
        }
    }

    // Keep the original practice editor private. Only an explicit tap creates an
    // ordinary input session, with no text copied from the protected editor.
    @Deprecated("Uses the framework activity result API with no AndroidX activity dependency")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == MODEL_SETUP) tryAfterSetup = resultCode == RESULT_OK
    }

    private fun refreshModelCard() {
        val setup = findViewById<Button>(R.id.manageCredential)
        val status = findViewById<TextView>(R.id.smartHomeStatus)
        if (!BuildConfig.ASSISTANT_ONLINE) {
            findViewById<TextView>(R.id.smartHomeTitle).setText(R.string.assistant_home)
            status.setText(R.string.byok_offline)
            setup.setText(R.string.credential_title)
            return
        }
        val request = ++modelRead
        val app = applicationContext
        byokWorker.execute {
            val services = ByokServices.read(app)
            runOnUiThread {
                if (request != modelRead || isFinishing || isDestroyed) return@runOnUiThread
                speech.showGrant(services.chat)
                examples.showGrant(services.chat)
                val grant = services.smart
                smartEnabled = grant != null
                localSelected = smartEnabled && SmartRequests.localSelected(app)
                val hybrid = SmartRequests.hybridSelected(app)
                tapOnly = grant?.typing?.automatic == false
                status.text = when {
                    localSelected && hybrid -> getString(R.string.hybrid_paused)
                    localSelected -> getString(R.string.byok_home_paused)
                    grant != null -> getString(if (hybrid) R.string.hybrid_home else R.string.byok_home_on, grant.model) + "\n" +
                        describeTyping(ByokProfile.from(grant))
                    services.chat != null -> getString(R.string.byok_home_chat, services.chat.model)
                    services.slots.isNotEmpty() -> getString(R.string.byok_home_saved)
                    else -> getString(R.string.byok_home_off)
                }
                setup.setText(if (services.slots.isNotEmpty()) R.string.byok_home_manage else R.string.byok_home_start)
                if (tryAfterSetup && section == Section.HOME && smartEnabled && imeSetupStatus().selected) {
                    setAssistantPractice(true)
                }
                tryAfterSetup = false
                practiceLabels()
            }
        }
    }

    private fun practiceLabels() {
        val editor = findViewById<EditText>(R.id.assistantPractice)
        val open = editor.visibility == View.VISIBLE
        findViewById<Button>(R.id.tryAssistant).setText(when {
            open -> R.string.byok_home_finish
            BuildConfig.ASSISTANT_ONLINE -> R.string.byok_home_practice
            else -> R.string.setup_assistant_try
        })
        findViewById<TextView>(R.id.smartHomeTip).apply {
            setText(when {
                localSelected && SmartRequests.hybridSelected(this@SuzakuPanelActivity) -> R.string.hybrid_local_tip
                localSelected -> R.string.byok_local_tip
                tapOnly -> R.string.tune_tap_tip
                else -> R.string.byok_home_tip
            })
            visible(open && smartEnabled)
        }
        editor.setHint(when {
            !smartEnabled && BuildConfig.ASSISTANT_ONLINE -> R.string.byok_first_hint
            !smartEnabled -> R.string.setup_assistant_hint
            localSelected -> R.string.byok_local_hint
            tapOnly -> R.string.tune_tap_hint
            else -> R.string.byok_home_hint
        })
    }

    private fun setAssistantPractice(open: Boolean, tool: PracticeTool? = null) {
        val editor = practice
        PracticeTool.cancel(editor)
        if (!open) {
            practiceKeyboardPending = false
            if (editor.hasFocus()) {
                getSystemService(InputMethodManager::class.java)?.hideSoftInputFromWindow(editor.windowToken, 0)
                editor.clearFocus()
            }
            editor.visibility = View.GONE
            practiceLabels()
            editor.text.clear()
            return
        }
        editor.visibility = View.VISIBLE
        practiceLabels()
        PracticeTool.request(editor, tool)
        practiceKeyboardPending = editor.requestFocus()
        if (!practiceKeyboardPending) PracticeTool.cancel(editor)
        showPracticeKeyboardIfReady()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) showPracticeKeyboardIfReady()
        else if (::examples.isInitialized) {
            PracticeTool.cancel(practice)
            examples.interruptTurn()
        }
    }

    // Returning from setup can focus the editor before Android serves our
    // window. Consume the explicit request once, without reopening on resume.
    private fun showPracticeKeyboardIfReady() {
        if (!practiceKeyboardPending || !hasWindowFocus()) return
        val editor = findViewById<EditText>(R.id.assistantPractice)
        editor.post {
            if (!practiceKeyboardPending || !editor.hasWindowFocus()) return@post
            practiceKeyboardPending = false
            if (!editor.isShown || !editor.isFocused || isFinishing || isDestroyed) return@post
            if (Build.VERSION.SDK_INT >= 30) {
                editor.windowInsetsController?.show(WindowInsets.Type.ime())
            } else {
                getSystemService(InputMethodManager::class.java)?.showSoftInput(editor, 0)
            }
            // A second tap in the same editor does not start a new input view.
            // The IME checks the local one-shot request for both paths.
            if (PracticeTool.pending(editor) && imeSetupStatus().selected) {
                getSystemService(InputMethodManager::class.java)?.sendAppPrivateCommand(editor, PracticeTool.SHOW, null)
            }
        }
    }

    private fun activeSkin() = settingsStore.appearance.resolve(resources.configuration.uiMode)

    private fun configurePreferenceControls() {
        examples = KeyboardExamples(this, settingsStore, ::preferencesChanged) {
            startActivity(Intent(this, ModelCredentialActivity::class.java))
        }
        appearance = SuzakuAppearancePicker(findViewById(R.id.themeScroll), settingsStore, ::preferencesChanged)
        for ((id, hand) in layouts) {
            findViewById<Button>(id).setOnClickListener {
                if (it.isShown) applyPreference(KeyboardChange.Hand(hand))
            }
        }
        panelSettingsAutoCapitalization.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyPreference(KeyboardChange.Switch(KeyboardChange.Option.AUTO_CAPS, enabled))
            }
        }
        panelSettingsNumberRow.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyPreference(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, enabled))
            }
        }
        panelSettingsHapticFeedback.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyPreference(KeyboardChange.Switch(KeyboardChange.Option.HAPTICS, enabled))
            }
        }
        findViewById<Button>(R.id.panelSettingsResetButton).setOnClickListener {
            syncPreferenceControls(settingsStore.resetTyping())
            panelSettingsStatus.text = getString(R.string.settings_defaults_restored)
        }
    }

    private fun applyPreference(change: KeyboardChange) {
        if (settingsStore.applyReviewed(settingsStore.snapshot(), change)) preferencesChanged()
        else syncPreferenceControls(settingsStore.load())
    }

    private fun preferencesChanged() {
        syncPreferenceControls(settingsStore.load())
        panelSettingsStatus.text = getString(R.string.settings_saved)
        if (renderedSkin != activeSkin()) recreate()
    }

    private fun syncPreferenceControls(settings: SuzakuImeSettings) {
        appearance.sync()
        val selected = settingsStore.hand
        for ((id, hand) in layouts) findViewById<Button>(id).isSelected = hand == selected
        syncingSettingsControls = true
        panelSettingsAutoCapitalization.isChecked = settings.autoCapitalization
        panelSettingsNumberRow.isChecked = settings.numberRow
        panelSettingsHapticFeedback.isChecked = settings.hapticFeedback
        syncingSettingsControls = false
        panelSettingsStatus.text = getString(R.string.setup_settings_loaded)
    }

    private fun refreshSetupStatus() {
        val status = imeSetupStatus()
        if (!status.selected) {
            practiceKeyboardPending = false
            PracticeTool.cancel(practice)
        }
        findViewById<TextView>(R.id.setupHint).setText(when (status.state) {
            SuzakuImeSetupState.DISABLED -> R.string.setup_intro
            SuzakuImeSetupState.ENABLED -> R.string.setup_select_for_tools
            SuzakuImeSetupState.ACTIVE -> R.string.setup_hint_ready
        })
        findViewById<View>(R.id.openImeSettingsButton).visibility =
            if (status.state == SuzakuImeSetupState.DISABLED) View.VISIBLE else View.GONE
        findViewById<View>(R.id.restoreKeyboard).visibility = if (status.selected) View.VISIBLE else View.GONE
        showImePickerButton.visibility = if (status.enabled || status.selected) View.VISIBLE else View.GONE
        val action = if (status.selected) KeyboardAction.PICK else status.action(SuzakuShortcutService.available)
        showImePickerButton.setText(action.label)
        showImePickerButton.setOnClickListener {
            SuzakuImeHandoff.perform(this, action)
            refreshSetupStatus()
        }
        setupStatus.text = getString(
            when (status.state) {
                SuzakuImeSetupState.DISABLED -> R.string.setup_status_disabled
                SuzakuImeSetupState.ENABLED -> R.string.setup_status_enabled
                SuzakuImeSetupState.ACTIVE -> R.string.setup_status_active
            }
        )
        // Switching keyboards must not finish the exercise, move the cursor
        // or clear the active editor. Only the user's Finish action does that.
        val practicing = findViewById<View>(R.id.assistantPractice).visibility == View.VISIBLE
        findViewById<Button>(R.id.tryAssistant).visibility =
            if (status.selected || practicing) View.VISIBLE else View.GONE
    }

    // Keep JNI loading and implementation details out of normal setup.
    private fun refreshDetails() {
        if (!findViewById<View>(R.id.keyboardDetails).isShown) return
        val languages = settingsStore.languages
        findViewById<TextView>(R.id.detailVersion).text =
            getString(R.string.details_build, BuildConfig.VERSION_NAME, BuildConfig.VERSION_CODE)
        findViewById<TextView>(R.id.detailEngine).setText(
            if (SuzakuNativeBridge.loaded) R.string.details_engine_ok else R.string.details_engine_error
        )
        findViewById<TextView>(R.id.detailLanguages).text =
            getString(R.string.details_pair, languages.current.label, languages.previous.label)
        findViewById<TextView>(R.id.detailAssistant).setText(assistantBuildLabel())
    }
}
