package dev.suzaku.android.ime

import android.app.Activity
import android.database.ContentObserver
import android.os.Handler
import android.os.Looper
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.CompoundButton
import android.widget.EditText
import android.widget.TextView

class SuzakuPanelActivity : Activity() {
    private lateinit var setupStatus: TextView
    private lateinit var showImePickerButton: Button
    private lateinit var panelSettingsAutoCapitalization: CompoundButton
    private lateinit var panelSettingsNumberRow: CompoundButton
    private lateinit var panelSettingsHapticFeedback: CompoundButton
    private lateinit var panelSettingsStatus: TextView
    private lateinit var settingsStore: SuzakuImeSettingsStore
    private lateinit var appearance: SuzakuAppearancePicker
    private lateinit var renderedSkin: SuzakuSkin
    private var panelSettings = SuzakuImeSettings()
    private var syncingSettingsControls = false
    private lateinit var shortcuts: SuzakuShortcutControls
    private val refreshShortcuts: () -> Unit = {
        shortcuts.refresh()
        refreshSetupStatus()
    }

    private val keyboardObserver = object : ContentObserver(Handler(Looper.getMainLooper())) {
        override fun onChange(selfChange: Boolean) {
            refreshSetupStatus()
        }
    }

    override fun onStart() {
        super.onStart()
        ShortcutStatus.observe(refreshShortcuts)
        contentResolver.registerContentObserver(
            Settings.Secure.getUriFor(Settings.Secure.DEFAULT_INPUT_METHOD), false, keyboardObserver,
        )
    }

    override fun onStop() {
        ShortcutStatus.remove(refreshShortcuts)
        contentResolver.unregisterContentObserver(keyboardObserver)
        super.onStop()
    }

    override fun onDestroy() {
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
        shortcuts = SuzakuShortcutControls(this)
        configureSetupActions()
        configurePreferenceControls()
    }

    override fun onResume() {
        super.onResume()
        if (renderedSkin != activeSkin()) {
            recreate()
            return
        }
        shortcuts.resume()
        refreshSetupStatus()
        syncPreferenceControls(settingsStore.load())
        refreshDetails()
    }

    private fun bindViews() {
        setupStatus = findViewById(R.id.setupStatus)
        showImePickerButton = findViewById(R.id.showImePickerButton)
        panelSettingsAutoCapitalization = findViewById(R.id.panelSettingsAutoCapitalization)
        panelSettingsNumberRow = findViewById(R.id.panelSettingsNumberRow)
        panelSettingsHapticFeedback = findViewById(R.id.panelSettingsHapticFeedback)
        panelSettingsStatus = findViewById(R.id.panelSettingsStatus)
    }

    private fun configureSetupActions() {
        findViewById<Button>(R.id.tryAssistant).setOnClickListener {
            val editor = findViewById<EditText>(R.id.assistantPractice)
            setAssistantPractice(editor.visibility != View.VISIBLE)
            refreshSetupStatus()
        }
        findViewById<Button>(R.id.manageCredential).setOnClickListener {
            startActivity(Intent(this, ModelCredentialActivity::class.java))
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
    private fun setAssistantPractice(open: Boolean) {
        val editor = findViewById<EditText>(R.id.assistantPractice)
        val keyboard = getSystemService(InputMethodManager::class.java)
        findViewById<Button>(R.id.tryAssistant).setText(
            if (open) R.string.setup_assistant_finish else R.string.setup_assistant_try
        )
        if (!open) {
            if (editor.hasFocus()) {
                keyboard?.hideSoftInputFromWindow(editor.windowToken, 0)
                editor.clearFocus()
            }
            editor.visibility = View.GONE
            editor.text.clear()
            return
        }
        editor.visibility = View.VISIBLE
        editor.requestFocus()
        editor.post {
            if (editor.isShown && editor.hasFocus()) keyboard?.showSoftInput(editor, 0)
        }
    }

    private fun activeSkin() = settingsStore.appearance.resolve(resources.configuration.uiMode)

    private fun configurePreferenceControls() {
        appearance = SuzakuAppearancePicker(findViewById(R.id.setupScroll), settingsStore) {
            panelSettingsStatus.text = getString(R.string.settings_saved)
            if (renderedSkin != activeSkin()) recreate()
        }
        panelSettingsAutoCapitalization.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                savePanelSettings(panelSettings.copy(autoCapitalization = enabled))
            }
        }
        panelSettingsNumberRow.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                savePanelSettings(panelSettings.copy(numberRow = enabled))
            }
        }
        panelSettingsHapticFeedback.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                savePanelSettings(panelSettings.copy(hapticFeedback = enabled))
            }
        }
        findViewById<Button>(R.id.panelSettingsResetButton).setOnClickListener {
            syncPreferenceControls(settingsStore.reset())
            panelSettingsStatus.text = getString(R.string.settings_defaults_restored)
            if (renderedSkin != activeSkin()) recreate()
        }
    }

    private fun savePanelSettings(updated: SuzakuImeSettings) {
        panelSettings = updated
        settingsStore.save(updated)
        panelSettingsStatus.text = getString(R.string.settings_saved)
    }

    private fun syncPreferenceControls(settings: SuzakuImeSettings) {
        panelSettings = settings
        appearance.sync()
        syncingSettingsControls = true
        panelSettingsAutoCapitalization.isChecked = settings.autoCapitalization
        panelSettingsNumberRow.isChecked = settings.numberRow
        panelSettingsHapticFeedback.isChecked = settings.hapticFeedback
        syncingSettingsControls = false
        panelSettingsStatus.text = getString(R.string.setup_settings_loaded)
    }

    private fun refreshSetupStatus() {
        val status = imeSetupStatus()
        findViewById<TextView>(R.id.setupHint).setText(
            if (status.state == SuzakuImeSetupState.DISABLED) R.string.setup_intro else R.string.setup_hint_ready
        )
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
