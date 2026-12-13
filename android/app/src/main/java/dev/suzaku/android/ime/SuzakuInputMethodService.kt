package dev.suzaku.android.ime

import android.animation.LayoutTransition
import android.annotation.SuppressLint
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.InsetDrawable
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.text.InputType
import android.view.Gravity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewStub
import android.view.inputmethod.CompletionInfo
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView

private enum class DrawerMode { KEYBOARD, VOICE, HANDWRITE, CLIPBOARD, SETTINGS }
private const val MAX_EDITOR_COMPLETIONS = 6

private data class ClipboardRead(
    val text: String?,
    val sensitive: Boolean,
    val hasContent: Boolean,
)

private data class CandidateChipBinding(
    val text: String,
    val primary: Boolean,
    val selected: Boolean,
    val index: Int,
    val continuous: Boolean,
)

private data class DrawerRenderState(
    val mode: DrawerMode,
    val panelExpanded: Boolean,
    val secureInput: Boolean,
    val suggestionsEnabled: Boolean,
    val voicePhase: SuzakuVoicePhase,
    val voiceListening: Boolean,
    val voiceAvailable: Boolean,
    val clipboardCanPaste: Boolean,
    val selectedHandwriteSeed: String?,
    val handwriteStatus: String,
)

class SuzakuInputMethodService : InputMethodService() {
    private lateinit var dock: SuzakuKeyboardDock
    private lateinit var pager: View
    private lateinit var previousPage: ImageButton
    private lateinit var nextPage: ImageButton
    private lateinit var pageNumber: TextView
    private var drawers: SuzakuDrawerViews? = null
    private val aux get() = checkNotNull(drawers)
    private var hand = SuzakuHand.FULL
    private var keyHeight = 46
    private var rebuildingEditor: EditorInfo? = null
    private var rebuildingConnection: InputConnection? = null
    private lateinit var composePreview: TextView
    private lateinit var inputLanguage: Button
    private var language = SuzakuInputLanguage.ENGLISH
    private val editor = SuzakuEditorCallbacks { currentInputConnection }
    private var composingStart = -1
    private var writingDraft = false
    private var nextWord: SuzakuNextWord? = null
    private val choiceUpdates = SuzakuChoiceUpdates()
    private lateinit var candidateScroll: SuzakuCandidateScrollView
    private lateinit var candidateStrip: LinearLayout
    private lateinit var keyboardDrawer: View
    private lateinit var keyboardRows: LinearLayout
    private lateinit var toolKeyboard: ImageButton
    private lateinit var toolVoice: ImageButton
    private lateinit var toolHandwrite: ImageButton
    private lateinit var toolClipboard: ImageButton
    private lateinit var toolSettings: ImageButton
    private lateinit var toolCollapse: ImageButton
    private lateinit var imePanel: View
    private lateinit var compactBubbleShell: View
    private lateinit var compactBubbleButton: ImageButton
    private lateinit var compactBubbleDot: View
    private var drawerMode = DrawerMode.KEYBOARD
    private var imePanelExpanded = false
    private var selectedHandwriteSeed: String? = null
    private var voicePhase = SuzakuVoicePhase.IDLE
    private var editorPolicy = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT)
    private var editorCompletions: List<CompletionInfo> = emptyList()
    private var lastCandidateRenderState: CandidateRenderState? = null
    private var editRenderPending = false
    private val renderLatestEdit = Runnable {
        if (editRenderPending) {
            editRenderPending = false
            refreshImeUi()
        }
    }
    private var lastDrawerRenderState: DrawerRenderState? = null
    private var nativePagingAvailable = true
    private var nativeCheckedCommitAvailable = true
    private var nativeActive = false
    private var clipboardSnapshot = SuzakuClipboardPolicy.inspect(null, secureInput = false)
    private var imeSettings = SuzakuImeSettings()
    private var syncingSettingsControls = false
    private val keyboardState = SuzakuKeyboardState()
    private var lastKeyboardRows: List<List<SuzakuSoftKey>>? = null
    private val backspaceRepeatState = SuzakuKeyRepeatState()
    private var backspaceRepeatView: View? = null
    private val keyTouch = SuzakuKeyTouch(::startBackspaceRepeat, ::finishBackspaceTouch)
    private val backspaceRepeatRunnable = object : Runnable {
        override fun run() {
            val view = backspaceRepeatView ?: return
            if (!view.isPressed || !view.isEnabled || !view.isShown) {
                stopBackspaceRepeat()
                return
            }
            val nextDelay = backspaceRepeatState.tick() ?: return
            tap(view)
            deleteLastCharacter()
            refreshAfterEdit()
            if (backspaceRepeatView === view) view.postDelayed(this, nextDelay)
        }
    }
    private val softKeyClickListener = View.OnClickListener { view ->
        val key = view.tag as? SuzakuSoftKey ?: return@OnClickListener
        tap(view)
        handleSoftKeyPress(key)
    }
    private val nativeCandidateClickListener = View.OnClickListener { view ->
        val index = (view.tag as? CandidateChipBinding)?.index ?: return@OnClickListener
        if (index < 0 || candidateStrip.getChildAt(2 * index) !== view) return@OnClickListener
        val intent = lastCandidateRenderState?.choose(index) ?: return@OnClickListener
        dispatchCandidate(view, intent)
    }
    private lateinit var settingsStore: SuzakuImeSettingsStore
    private lateinit var panelAnimator: SuzakuImePanelAnimator
    private var voiceRecognizer: SuzakuVoiceRecognizer? = null
    private lateinit var clipboardManager: ClipboardManager
    private val clipboardChangedListener = ClipboardManager.OnPrimaryClipChangedListener {
        if (
            drawers != null &&
            imePanelExpanded &&
            drawerMode == DrawerMode.CLIPBOARD
        ) {
            refreshClipboardDrawer()
        }
    }

    override fun onCreate() {
        super.onCreate()
        settingsStore = SuzakuImeSettingsStore(this)
        imeSettings = settingsStore.load()
        keyboardState.setNumberRowEnabled(imeSettings.numberRow)
    }

    override fun onEvaluateFullscreenMode() = false

    override fun onConfigurationChanged(newConfig: Configuration) {
        // Android synchronously restarts the same editor while rebuilding the
        // input view. Never retain a draft across a new connection or a later
        // restartInput, even if the package and field ID happen to match.
        cancelKeyPresses(updateAutomaticShift = false)
        rebuildingEditor = currentInputEditorInfo
        rebuildingConnection = currentInputConnection
        try {
            super.onConfigurationChanged(newConfig)
        } finally {
            rebuildingEditor = null
            rebuildingConnection = null
        }
    }

    private fun sameEditorDuringRebuild(editor: EditorInfo?) =
        editor != null && editor === rebuildingEditor && rebuildingConnection != null &&
            currentInputConnection === rebuildingConnection

    override fun onCreateInputView(): View {
        cancelEditRender()
        voiceRecognizer?.destroy()
        voiceRecognizer = null
        drawers = null
        val root = LayoutInflater.from(this).inflate(R.layout.input_view, null, false)
        setCandidatesViewShown(false)
        bindViews(root)
        configureKeyboardRows(keyboardRows)
        configureToolButtons()
        drawerMode = DrawerMode.KEYBOARD
        refreshPanelVisibility()
        return root
    }

    override fun onStartInput(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInput(attribute, restarting)
        val rebuilding = restarting && sameEditorDuringRebuild(attribute)
        if (restarting && !rebuilding && hasDraft()) currentInputConnection?.finishComposingText()
        resetField(keepDraft = rebuilding)
        // Android will immediately build and start a fresh view. Keep the active
        // session, spelling, page and shift state; never repaint the outgoing dock.
        if (rebuilding) return
        imeSettings = settingsStore.load()
        hand = settingsStore.hand
        if (::dock.isInitialized) dock.dock(hand)
        if (drawers != null) syncSettingsControls()
        setCandidatesViewShown(false)
        language = settingsStore.language
        resetKeyboardForEditor(attribute)
        // Passwords and direct fields can be the first editor after process
        // start. They do not need to load the native library or its dictionaries.
        if (editorPolicy.suggestionsEnabled) {
            nativeActive = SuzakuNativeBridge.nativeActivateSession()
            SuzakuNativeBridge.nativeSetInputLanguage(language.code)
            SuzakuLanguageWarmup.request(language)
        } else {
            deactivateSession()
        }
        if (::imePanel.isInitialized) refreshImeUi()
    }

    override fun onStartInputView(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(attribute, restarting)
        if (drawerMode != DrawerMode.KEYBOARD) cancelDrawerInput()
        drawerMode = DrawerMode.KEYBOARD
        dock.setToolsVisible(false)
        imePanelExpanded = true
        refreshPanelVisibility()
        refreshImeUi()
    }

    override fun onFinishInputView(finishingInput: Boolean) {
        if (!finishingInput && sameEditorDuringRebuild(currentInputEditorInfo)) return
        resetField()
        super.onFinishInputView(finishingInput)
    }

    override fun onFinishInput() {
        deactivateSession()
        resetField()
        super.onFinishInput()
    }

    private fun resetField(keepDraft: Boolean = false) {
        editor.invalidate()
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        editorCompletions = emptyList()
        if (!keepDraft) {
            choiceUpdates.clear()
            composingStart = -1
            nextWord = null
            if (nativeActive) SuzakuNativeBridge.nativeClearMarkedText()
        }
        if (!::imePanel.isInitialized) return
        dock.cancelPendingInputEvents()
        drawerMode = DrawerMode.KEYBOARD
        lastCandidateRenderState = null
        if (drawers == null) return
        voiceRecognizer?.cancel()
        refreshVoiceLevelMeter()
        aux.voiceTranscriptInput.setText("")
        voicePhase = SuzakuVoicePhase.IDLE
        selectedHandwriteSeed = null
        aux.handwriteCanvas.clearCanvas()
        aux.handwriteCandidateStrip.removeAllViews()
        aux.handwriteStatus.text = getString(R.string.handwrite_status_idle)
        clearClipboardPreview()
    }

    private fun deactivateSession() {
        if (!nativeActive) return
        SuzakuNativeBridge.nativeDeactivateSession()
        nativeActive = false
    }

    private fun setLanguage(next: SuzakuInputLanguage) {
        choiceUpdates.clear()
        discardNextWord()
        if (nativeActive && !SuzakuNativeBridge.nativeSetInputLanguage(next.code)) return
        language = next
        if (nativeActive) SuzakuLanguageWarmup.request(next)
        settingsStore.language = next
        if (!useAutomaticShift() && keyboardState.applyAutomaticShift(false)) {
            configureKeyboardRows(keyboardRows)
        }
        refreshAutomaticShift()
        refreshImeUi()
    }

    override fun onDestroy() {
        editor.invalidate()
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        editorCompletions = emptyList()
        if (::clipboardManager.isInitialized) {
            clipboardManager.removePrimaryClipChangedListener(clipboardChangedListener)
        }
        voiceRecognizer?.destroy()
        voiceRecognizer = null
        drawers = null
        deactivateSession()
        super.onDestroy()
    }

    override fun onDisplayCompletions(completions: Array<out CompletionInfo>?) {
        super.onDisplayCompletions(completions)
        editorCompletions = if (editorPolicy.editorCompletionsEnabled) {
            completions.orEmpty()
                .filter { it.text?.isNotBlank() == true }
                .take(MAX_EDITOR_COMPLETIONS)
        } else {
            emptyList()
        }
        lastCandidateRenderState = null
        if (::imePanel.isInitialized) {
            refreshImeUi()
        }
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(
            oldSelStart,
            oldSelEnd,
            newSelStart,
            newSelEnd,
            candidatesStart,
            candidatesEnd,
        )
        if (nativeActive) {
            if (choiceUpdates.consume(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)) {
                return
            }
            val hasComposition = SuzakuNativeBridge.nativeDisplayText().isNotEmpty()
            composingStart = if (hasComposition || writingDraft) candidatesStart else -1
            if (nextWord?.at(newSelStart, newSelEnd) == false) discardNextWord()
            if (
                SuzakuCompositionSelectionPolicy.shouldCancel(
                    hasComposition = hasComposition,
                    newSelectionStart = newSelStart,
                    newSelectionEnd = newSelEnd,
                    composingStart = candidatesStart,
                    composingEnd = candidatesEnd,
                )
            ) {
                composingStart = -1
                SuzakuNativeBridge.nativeClearMarkedText()
                selectedHandwriteSeed = null
                currentInputConnection?.finishComposingText()
                if (::imePanel.isInitialized) {
                    refreshImeUi()
                }
            }
        }
        if (::keyboardRows.isInitialized && !backspaceRepeatState.isActive) {
            refreshAutomaticShift()
        }
    }

    private fun bindViews(root: View) {
        dock = root as SuzakuKeyboardDock
        dock.dock(hand)
        pager = root.findViewById(R.id.candidatePager)
        pageNumber = root.findViewById(R.id.candidatePage)
        previousPage = root.findViewById(R.id.candidatePrevious)
        nextPage = root.findViewById(R.id.candidateNext)
        previousPage.setOnClickListener { changePage(it, -1) }
        nextPage.setOnClickListener { changePage(it, 1) }
        dock.onHandChange = { source, next ->
            cancelKeyPresses()
            tap(source)
            hand = next
            settingsStore.hand = hand
            dock.dock(hand)
        }
        imePanel = root.findViewById(R.id.imePanel)
        compactBubbleShell = root.findViewById(R.id.compactBubbleShell)
        compactBubbleButton = root.findViewById(R.id.compactBubbleButton)
        compactBubbleDot = root.findViewById(R.id.compactBubbleDot)
        composePreview = root.findViewById(R.id.composePreview)
        inputLanguage = root.findViewById(R.id.inputLanguage)
        inputLanguage.setOnClickListener {
            if (editorPolicy.suggestionsEnabled) {
                tap(it)
                setLanguage(language.next())
            }
        }
        candidateStrip = root.findViewById(R.id.candidateStrip)
        val scroll = candidateStrip.parent as SuzakuCandidateScrollView
        candidateScroll = scroll
        scroll.onPage = { changePage(scroll, it) }
        keyboardDrawer = root.findViewById(R.id.keyboardDrawer)
        keyboardRows = root.findViewById(R.id.keyboardRows)
        toolKeyboard = root.findViewById(R.id.toolKeyboard)
        toolVoice = root.findViewById(R.id.toolVoice)
        toolHandwrite = root.findViewById(R.id.toolHandwrite)
        toolClipboard = root.findViewById(R.id.toolClipboard)
        toolSettings = root.findViewById(R.id.toolSettings)
        toolCollapse = root.findViewById(R.id.toolCollapse)
        panelAnimator = SuzakuImePanelAnimator(imePanel, compactBubbleShell)
        lastCandidateRenderState = null
        lastDrawerRenderState = null
        lastKeyboardRows = null
    }

    private fun ensureDrawer(mode: DrawerMode) {
        if (mode == DrawerMode.KEYBOARD) return
        if (drawers == null) {
            val root = dock.findViewById<ViewStub>(R.id.auxiliaryStub).inflate()
            drawers = SuzakuDrawerViews(root)
            aux.handwriteCandidateStrip.layoutTransition = buildStripTransition()
            configureHandwriteDrawer()
            configureClipboardDrawer()
            configureSettingsDrawer()
        }
        if (mode == DrawerMode.VOICE && voiceRecognizer == null) configureVoiceDrawer()
        if (mode == DrawerMode.CLIPBOARD && !::clipboardManager.isInitialized) {
            clipboardManager = getSystemService(ClipboardManager::class.java)
            clipboardManager.addPrimaryClipChangedListener(clipboardChangedListener)
        }
    }

    private fun ownsDrawer(owner: SuzakuDrawerViews, mode: DrawerMode) =
        drawers === owner && drawerMode == mode && imePanelExpanded && !editorPolicy.secureInput

    private fun cancelDrawerInput() {
        drawers?.root?.cancelPendingInputEvents()
        when (drawerMode) {
            // stopListening can leave a final result pending after isListening turns false.
            DrawerMode.VOICE -> {
                voiceRecognizer?.cancel()
                voicePhase = SuzakuVoicePhase.IDLE
            }
            DrawerMode.HANDWRITE -> drawers?.handwriteCanvas?.cancelPendingStroke()
            else -> Unit
        }
    }

    private fun tap(view: View) = SuzakuTouchFeedback.tap(view, imeSettings.hapticFeedback)

    private fun configureToolButtons() {
        fun tool(button: ImageButton, action: () -> Unit) {
            styleToolButton(button)
            button.setOnClickListener {
                tap(it)
                action()
            }
        }
        val more = dock.findViewById<ImageButton>(R.id.toolMore)
        tool(more) {
            if (drawerMode != DrawerMode.KEYBOARD) expandIme(DrawerMode.KEYBOARD)
            else dock.setToolsVisible(!more.isSelected)
        }
        tool(toolKeyboard) { expandIme(DrawerMode.KEYBOARD) }
        tool(toolVoice) { expandIme(DrawerMode.VOICE) }
        tool(toolHandwrite) { expandIme(DrawerMode.HANDWRITE) }
        tool(toolClipboard) { expandIme(DrawerMode.CLIPBOARD) }
        tool(toolSettings) { expandIme(DrawerMode.SETTINGS) }
        tool(toolCollapse) { collapseIme() }
        compactBubbleButton.setOnClickListener {
            tap(it)
            expandIme(drawerMode)
        }
    }

    private fun configureVoiceDrawer() {
        val owner = aux
        styleActionButton(aux.voiceListenButton)
        styleActionButton(aux.voiceUseTranscriptButton)
        styleActionButton(aux.voiceCommitButton)
        styleActionButton(aux.voiceClearButton)
        val recognizer = SuzakuVoiceRecognizer(
            context = this,
            onStatus = statusUpdate@ { status ->
                if (!ownsDrawer(owner, DrawerMode.VOICE)) return@statusUpdate
                owner.voiceStatus.text = status
                updateVoiceListenButton()
            },
            onTranscript = transcriptUpdate@ { transcript ->
                if (!ownsDrawer(owner, DrawerMode.VOICE)) return@transcriptUpdate
                owner.voiceTranscriptInput.setText(transcript)
                owner.voiceTranscriptInput.setSelection(transcript.length)
                if (transcript.isNotBlank() && editorPolicy.suggestionsEnabled) {
                    replaceDraft(transcript)
                    refreshImeUi()
                }
            },
            onPhaseChanged = phaseUpdate@ { phase ->
                if (!ownsDrawer(owner, DrawerMode.VOICE)) return@phaseUpdate
                voicePhase = phase
                syncVoiceStatusFromPhase()
                refreshVoiceLevelMeter()
            },
        )

        voiceRecognizer = recognizer
        aux.voiceListenButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.VOICE)) return@setOnClickListener
            if (recognizer.isListening) {
                recognizer.stop()
            } else {
                recognizer.start()
            }
            updateVoiceListenButton()
            refreshVoiceLevelMeter()
        }
        aux.voiceUseTranscriptButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.VOICE)) return@setOnClickListener
            val transcript = aux.voiceTranscriptInput.text?.toString()?.trim().orEmpty()
            if (transcript.isNotEmpty()) {
                if (editorPolicy.suggestionsEnabled) {
                    replaceDraft(transcript)
                } else {
                    currentInputConnection?.commitText(transcript, 1)
                }
                aux.voiceStatus.text = getString(R.string.voice_status_applied)
                refreshImeUi()
            }
        }
        aux.voiceCommitButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.VOICE)) return@setOnClickListener
            if (commitSelected(force = true)) {
                aux.voiceStatus.text = getString(R.string.voice_status_committed)
                refreshImeUi()
            }
        }
        aux.voiceClearButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.VOICE)) return@setOnClickListener
            voiceRecognizer?.cancel()
            aux.voiceTranscriptInput.setText("")
            if (editorPolicy.suggestionsEnabled) replaceDraft("")
            voicePhase = SuzakuVoicePhase.IDLE
            syncVoiceStatusFromPhase()
            updateVoiceListenButton()
            refreshVoiceLevelMeter()
            refreshImeUi()
        }
        syncVoiceStatusFromPhase()
        updateVoiceListenButton()
        refreshVoiceLevelMeter()
    }

    private fun configureHandwriteDrawer() {
        val owner = aux
        styleActionButton(aux.handwriteApplyButton, compact = true)
        styleActionButton(aux.handwriteClearButton, compact = true)
        aux.handwriteCanvas.onStrokeStarted = {
            if (ownsDrawer(owner, DrawerMode.HANDWRITE)) {
                owner.handwriteStatus.text = getString(R.string.handwrite_status_writing)
            }
        }
        aux.handwriteCanvas.onStrokeCancelled = {
            owner.handwriteStatus.text = selectedHandwriteSeed?.let {
                getString(R.string.handwrite_status_ready, it)
            } ?: getString(R.string.handwrite_status_idle)
        }
        aux.handwriteCanvas.onStrokeFinished = secureStroke@ { strokes ->
            if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return@secureStroke
            owner.handwriteStatus.text = getString(R.string.handwrite_status_recognizing)
            val field = editor.generation
            val canvas = owner.handwriteCanvas
            val revision = canvas.revision
            canvas.post {
                if (field != editor.generation || revision != canvas.revision ||
                    !ownsDrawer(owner, DrawerMode.HANDWRITE)
                ) {
                    return@post
                }
                val seeds = SuzakuHandwriteRecognizer.candidateSeeds(strokes)
                refreshHandwriteCandidates(seeds)
                if (seeds.isNotEmpty()) {
                    applyHandwriteSeed(seeds.first(), auto = true, totalSeeds = seeds.size)
                }
            }
        }
        aux.handwriteApplyButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return@setOnClickListener
            selectedHandwriteSeed?.let { seed ->
                val field = editor.generation
                if (!applyHandwriteSeed(seed, auto = false, totalSeeds = owner.handwriteCandidateStrip.childCount)) {
                    return@setOnClickListener
                }
                if (editorPolicy.suggestionsEnabled) {
                    if (!commitSelected(force = true)) return@setOnClickListener
                } else {
                    val connection = currentInputConnection ?: return@setOnClickListener
                    if (!connection.commitText(seed, 1) || !editor.owns(field, connection)) return@setOnClickListener
                    selectedHandwriteSeed = null
                }
                owner.handwriteStatus.text = getString(R.string.handwrite_status_committed)
                refreshImeUi()
            }
        }
        aux.handwriteClearButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return@setOnClickListener
            aux.handwriteCanvas.clearCanvas()
            selectedHandwriteSeed = null
            aux.handwriteCandidateStrip.removeAllViews()
            aux.handwriteStatus.text = getString(R.string.handwrite_status_idle)
        }
    }

    private fun configureClipboardDrawer() {
        val owner = aux
        styleActionButton(aux.clipboardRefreshButton, compact = true)
        styleActionButton(aux.clipboardPasteButton, compact = true)
        owner.clipboardRefreshButton.setOnClickListener {
            if (ownsDrawer(owner, DrawerMode.CLIPBOARD)) refreshClipboardDrawer()
        }
        owner.clipboardPasteButton.setOnClickListener {
            if (ownsDrawer(owner, DrawerMode.CLIPBOARD)) pasteClipboard(owner)
        }
        clearClipboardPreview()
    }

    private fun configureSettingsDrawer() {
        styleActionButton(aux.settingsDiagnosticsButton, compact = true)
        styleActionButton(aux.settingsResetButton, compact = true)
        syncSettingsControls()

        aux.settingsAutoCapitalization.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyImeSettings(imeSettings.copy(autoCapitalization = enabled))
            }
        }
        aux.settingsNumberRow.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyImeSettings(imeSettings.copy(numberRow = enabled))
            }
        }
        aux.settingsHapticFeedback.setOnCheckedChangeListener { _, enabled ->
            if (!syncingSettingsControls) {
                applyImeSettings(imeSettings.copy(hapticFeedback = enabled))
            }
        }
        aux.settingsDiagnosticsButton.setOnClickListener {
            aux.settingsStatus.text = buildString {
                append(SuzakuNativeBridge.nativeRegistrationHint())
                append(" · ")
                append(SuzakuNativeBridge.nativeRegistrationTarget())
                append(" · ready=")
                append(SuzakuNativeBridge.nativeRegistrationReady())
            }
        }
        aux.settingsResetButton.setOnClickListener {
            imeSettings = settingsStore.reset()
            hand = settingsStore.hand
            dock.dock(hand)
            setLanguage(settingsStore.language)
            keyboardState.setNumberRowEnabled(imeSettings.numberRow)
            syncSettingsControls()
            keyboardState.applyAutomaticShift(false)
            refreshAutomaticShift()
            configureKeyboardRows(keyboardRows)
            aux.settingsStatus.text = getString(R.string.settings_defaults_restored)
        }
    }

    private fun applyImeSettings(updated: SuzakuImeSettings) {
        val previous = imeSettings
        imeSettings = updated
        settingsStore.save(updated)
        if (previous.hapticFeedback != updated.hapticFeedback) syncKeyHaptics()
        val numberRowChanged = keyboardState.setNumberRowEnabled(updated.numberRow)

        if (numberRowChanged) {
            configureKeyboardRows(keyboardRows)
        }
        if (previous.autoCapitalization != updated.autoCapitalization) {
            if (updated.autoCapitalization) {
                refreshAutomaticShift()
            } else if (keyboardState.applyAutomaticShift(false)) {
                configureKeyboardRows(keyboardRows)
            }
        }
        aux.settingsStatus.text = getString(R.string.settings_saved)
    }

    private fun syncSettingsControls() {
        syncingSettingsControls = true
        aux.settingsAutoCapitalization.isChecked = imeSettings.autoCapitalization
        aux.settingsNumberRow.isChecked = imeSettings.numberRow
        aux.settingsHapticFeedback.isChecked = imeSettings.hapticFeedback
        syncingSettingsControls = false
        syncKeyHaptics()
    }

    private fun syncKeyHaptics() {
        for (i in 0 until keyboardRows.childCount) {
            val row = keyboardRows.getChildAt(i) as LinearLayout
            for (j in 0 until row.childCount) {
                row.getChildAt(j).isHapticFeedbackEnabled = imeSettings.hapticFeedback
            }
        }
    }

    private fun configureKeyboardRows(container: LinearLayout) {
        val rows = keyboardState.rows()
        if (rows == lastKeyboardRows) {
            return
        }

        keyHeight = dock.geometry.keyHeight(rows.size)
        container.suppressLayout(true)
        try {
            if (canReuseKeyboardRows(container, rows)) {
                rows.forEachIndexed { rowIndex, keys ->
                    val row = container.getChildAt(rowIndex) as LinearLayout
                    keys.forEachIndexed { keyIndex, key ->
                        bindKeyboardButton(row.getChildAt(keyIndex) as Button, key)
                    }
                }
            } else {
                cancelKeyPresses(updateAutomaticShift = false)
                container.removeAllViews()
                rows.forEach { row -> container.addView(buildKeyboardRow(row)) }
            }
            lastKeyboardRows = rows
        } finally {
            container.suppressLayout(false)
            container.requestLayout()
        }
    }

    private fun canReuseKeyboardRows(
        container: LinearLayout,
        rows: List<List<SuzakuSoftKey>>,
    ): Boolean {
        if (container.childCount != rows.size) {
            return false
        }
        return rows.indices.all { rowIndex ->
            val row = container.getChildAt(rowIndex) as? LinearLayout ?: return@all false
            row.childCount == rows[rowIndex].size &&
                (0 until row.childCount).all { row.getChildAt(it) is Button }
        }
    }

    private fun buildKeyboardRow(keys: List<SuzakuSoftKey>): View {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            )
        }

        keys.forEach { key ->
            row.addView(Button(this).also { bindKeyboardButton(it, key) })
        }

        return row
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun bindKeyboardButton(button: Button, key: SuzakuSoftKey) {
        val previousKey = button.tag as? SuzakuSoftKey
        val params = button.layoutParams as? LinearLayout.LayoutParams
        if (params == null) {
            button.layoutParams = LinearLayout.LayoutParams(0, dp(keyHeight + dock.geometry.gap), key.weight)
        } else if (params.weight != key.weight) {
            params.weight = key.weight
            button.layoutParams = params
        }
        setTextIfChanged(button, key.label)
        if (button.contentDescription != key.accessibilityLabel) {
            button.contentDescription = key.accessibilityLabel
        }
        // Preserve a second thumb's letter across one-shot shift, never across a new action.
        if (previousKey != null &&
            (previousKey.action != key.action || previousKey.weight != key.weight ||
                !previousKey.value.equals(key.value, ignoreCase = true))
        ) {
            if (backspaceRepeatView === button) stopBackspaceRepeat(updateAutomaticShift = false)
            keyTouch.cancel(button)
        }
        button.tag = key
        if (previousKey == null) {
            button.isSingleLine = true
            button.stateListAnimator = null
            button.elevation = 0f
            button.minWidth = 0
            button.isAllCaps = false
            button.minHeight = 0
            button.isHapticFeedbackEnabled = imeSettings.hapticFeedback
            button.setOnClickListener(softKeyClickListener)
        }
        if (previousKey == null || previousKey.active != key.active) {
            // Let adjacent hit targets meet. Only the painted key cap is inset.
            val background = if (key.active) R.drawable.candidate_chip_selected else R.drawable.gboard_key_bg
            val horizontal = dp(3)
            val vertical = dp(dock.geometry.gap)
            button.background = InsetDrawable(
                getDrawable(background), horizontal / 2, vertical / 2,
                horizontal - horizontal / 2, vertical - vertical / 2,
            )
            button.setPadding(0, 0, 0, 0)
            button.setTextColor(Color.parseColor(if (key.active) "#962B21" else "#482B27"))
        }
        if (previousKey?.action != key.action) {
            button.textSize = when (key.action) {
                SuzakuSoftKeyAction.INSERT, SuzakuSoftKeyAction.COMMIT_LITERAL -> 19f
                SuzakuSoftKeyAction.SHIFT, SuzakuSoftKeyAction.BACKSPACE -> 18f
                else -> 14f
            }
            if (key.action == SuzakuSoftKeyAction.SWITCH_INPUT_METHOD) {
                button.setOnTouchListener(null)
                button.setOnLongClickListener {
                    showInputMethodPicker()
                    true
                }
            } else {
                button.setOnLongClickListener(null)
                button.isLongClickable = false
                button.setOnTouchListener(keyTouch)
            }
        }
    }

    private fun finishBackspaceTouch(view: View): Boolean {
        if (backspaceRepeatView !== view || !backspaceRepeatState.isActive) return false
        return !stopBackspaceRepeat()
    }

    private fun cancelKeyPresses(updateAutomaticShift: Boolean = true) {
        keyTouch.clear()
        stopBackspaceRepeat(updateAutomaticShift)
    }

    private fun startBackspaceRepeat(view: View) {
        stopBackspaceRepeat(updateAutomaticShift = false)
        backspaceRepeatView = view
        view.postDelayed(backspaceRepeatRunnable, backspaceRepeatState.begin())
    }

    private fun stopBackspaceRepeat(updateAutomaticShift: Boolean = true): Boolean {
        backspaceRepeatView?.isPressed = false
        backspaceRepeatView?.removeCallbacks(backspaceRepeatRunnable)
        backspaceRepeatView = null
        val repeated = backspaceRepeatState.finish()
        if (repeated && updateAutomaticShift) {
            refreshAutomaticShift()
        }
        return repeated
    }

    private fun handleSoftKeyPress(key: SuzakuSoftKey) {
        var textChanged = false
        when (val effect = keyboardState.press(key)) {
            is SuzakuKeyboardEffect.Insert -> {
                appendCharacter(effect.text)
                textChanged = true
                if (effect.keysChanged) {
                    configureKeyboardRows(keyboardRows)
                }
            }
            is SuzakuKeyboardEffect.CommitLiteral -> {
                discardNextWord()
                if (!hasDraft() || commitSelected(force = true)) {
                    currentInputConnection?.commitText(effect.text, 1)
                }
                textChanged = true
            }
            SuzakuKeyboardEffect.Backspace -> {
                deleteLastCharacter()
                textChanged = true
            }
            SuzakuKeyboardEffect.Enter -> {
                handleEnter()
                textChanged = true
            }
            SuzakuKeyboardEffect.Space -> {
                if (hasDraft()) {
                    appendCharacter(" ")
                } else {
                    val field = editor.generation
                    val connection = currentInputConnection ?: return discardNextWord()
                    // A local editor can report the caret synchronously from
                    // commitText. Register the expected move before delivery.
                    val continuation = nextWord?.afterSpace()
                    if (continuation == null) {
                        discardNextWord()
                    } else {
                        choiceUpdates.space(continuation.caret - 1)
                        nextWord = continuation
                    }
                    val written = connection.commitText(" ", 1)
                    if (!editor.owns(field, connection)) return
                    if (!written) discardNextWord()
                }
                textChanged = true
            }
            SuzakuKeyboardEffect.SwitchInputMethod -> switchInputMethod()
            SuzakuKeyboardEffect.KeysChanged -> configureKeyboardRows(keyboardRows)
        }
        if (textChanged) {
            refreshAfterEdit()
            refreshAutomaticShift()
        }
    }

    private fun switchInputMethod() {
        val switched = shouldOfferSwitchingToNextInputMethod() &&
            switchToNextInputMethod(false)
        if (!switched) {
            showInputMethodPicker()
        }
    }

    private fun showInputMethodPicker() {
        getSystemService(InputMethodManager::class.java)?.showInputMethodPicker()
    }

    private fun handleEnter() {
        // Finishing a draft must never double as pressing Send or Next.
        if (hasDraft()) {
            commitSelected(force = true)
            return
        }
        discardNextWord()
        val editorAction = editorPolicy.editorAction
        val hasEditorAction = editorAction != EditorInfo.IME_ACTION_NONE &&
            editorAction != EditorInfo.IME_ACTION_UNSPECIFIED
        editor.dispatch(
            action = { hasEditorAction && it.performEditorAction(editorAction) },
            fallback = { it.commitText("\n", 1) },
        )
    }

    private fun appendCharacter(key: String) {
        if (!editorPolicy.suggestionsEnabled) {
            currentInputConnection?.commitText(key, 1)
            return
        }
        val current = SuzakuNativeBridge.nativeDisplayText()
        replaceDraft(current + key, typing = true)
    }

    private fun deleteLastCharacter() {
        if (!editorPolicy.suggestionsEnabled) {
            currentInputConnection?.deleteSurroundingTextInCodePoints(1, 0)
            return
        }
        val current = SuzakuNativeBridge.nativeDisplayText()
        if (current.isEmpty()) {
            discardNextWord()
            currentInputConnection?.deleteSurroundingTextInCodePoints(1, 0)
            return
        }

        replaceDraft(dropLastTextElement(current))
    }

    private fun hasDraft() =
        nativeActive && SuzakuNativeBridge.nativeDisplayText().isNotEmpty()

    // Only set between a successful chip commit and the next composition.
    private fun discardNextWord() {
        if (nextWord == null) return
        choiceUpdates.clear()
        nextWord = null
        SuzakuNativeBridge.nativeClearMarkedText()
    }

    // Only edits write to the editor. A redraw or a language switch must not
    // reinsert text at a new cursor position or clear an unrelated selection.
    private fun replaceDraft(text: String, typing: Boolean = false): Boolean {
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.suggestionsEnabled) return false
        if (!typing || nextWord?.needsSpace == true) discardNextWord()
        val field = editor.generation
        if (text.isEmpty()) {
            if (hasDraft() && connection.commitText("", 1) && editor.owns(field, connection)) {
                choiceUpdates.clear()
                composingStart = -1
                SuzakuNativeBridge.nativeClearMarkedText()
                return true
            }
            return false
        }
        // Consume the one-shot choice before the editor can acknowledge
        // the first letter. That cursor move belongs to the new draft.
        val continuing = nextWord != null
        nextWord = null
        writingDraft = true
        val written = try {
            connection.setComposingText(text, 1)
        } finally {
            writingDraft = false
        }
        if (!editor.owns(field, connection)) return false
        if (written) return SuzakuNativeBridge.nativeReplaceMarkedText(text)
        if (continuing) {
            choiceUpdates.clear()
            SuzakuNativeBridge.nativeClearMarkedText()
        }
        return false
    }

    private fun refreshClipboardDrawer() {
        val clipboard = readClipboard()
        clipboardSnapshot = SuzakuClipboardPolicy.inspect(
            text = clipboard.text,
            secureInput = editorPolicy.secureInput,
            sensitiveContent = clipboard.sensitive,
            contentAvailable = clipboard.hasContent,
        )
        renderClipboardSnapshot(clipboardSnapshot)
    }

    private fun pasteClipboard(owner: SuzakuDrawerViews) {
        val field = editor.generation
        val connection = currentInputConnection ?: return
        fun stillHere() = editor.owns(field, connection) && ownsDrawer(owner, DrawerMode.CLIPBOARD)
        val clipboard = readClipboard(includeSensitiveText = true)
        if (!stillHere()) return
        val snapshot = SuzakuClipboardPolicy.inspect(
            text = clipboard.text,
            secureInput = editorPolicy.secureInput,
            sensitiveContent = clipboard.sensitive,
            contentAvailable = clipboard.hasContent,
        )
        clipboardSnapshot = snapshot
        renderClipboardSnapshot(snapshot)
        val text = clipboard.text
        if (!snapshot.canPaste || text.isNullOrEmpty()) {
            return
        }
        discardNextWord()
        connection.beginBatchEdit()
        val pasted = try {
            if (!stillHere()) return
            if (hasDraft() && !commitSelected(force = true)) return
            if (!stillHere()) return
            editorCompletions = emptyList()
            selectedHandwriteSeed = null
            connection.commitText(text, 1)
        } finally {
            connection.endBatchEdit()
        }
        if (!stillHere()) return
        renderClipboardSnapshot(
            snapshot,
            statusText = getString(
                if (pasted) R.string.clipboard_pasted else R.string.clipboard_paste_failed
            ),
        )
        refreshImeUi()
        refreshAutomaticShift()
    }

    private fun readClipboard(
        includeSensitiveText: Boolean = false,
    ): ClipboardRead = runCatching {
        val clip = clipboardManager.primaryClip
            ?: return@runCatching ClipboardRead(
                text = null,
                sensitive = false,
                hasContent = false,
            )
        if (clip.itemCount == 0) {
            return@runCatching ClipboardRead(
                text = null,
                sensitive = false,
                hasContent = false,
            )
        }
        val sensitive = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            clip.description.extras?.getBoolean(
                ClipDescription.EXTRA_IS_SENSITIVE,
                false,
            ) == true
        val text = if (sensitive && !includeSensitiveText) {
            null
        } else {
            clip.getItemAt(0).coerceToText(this)?.toString()
        }
        ClipboardRead(
            text = text,
            sensitive = sensitive,
            hasContent = if (sensitive && !includeSensitiveText) {
                true
            } else {
                !text.isNullOrEmpty()
            },
        )
    }.getOrDefault(
        ClipboardRead(
            text = null,
            sensitive = false,
            hasContent = false,
        )
    )

    private fun renderClipboardSnapshot(
        snapshot: SuzakuClipboardSnapshot,
        statusText: String = getString(R.string.clipboard_privacy_note),
    ) {
        if (drawers == null) {
            return
        }
        aux.clipboardPreview.text = when (snapshot.availability) {
            SuzakuClipboardAvailability.BLOCKED -> getString(R.string.clipboard_secure)
            SuzakuClipboardAvailability.EMPTY -> getString(R.string.clipboard_empty)
            SuzakuClipboardAvailability.SENSITIVE -> getString(R.string.clipboard_sensitive)
            SuzakuClipboardAvailability.READY -> snapshot.preview
                ?: getString(R.string.clipboard_whitespace)
        }
        aux.clipboardStatus.text = statusText
        aux.clipboardPasteButton.isEnabled = snapshot.canPaste
        aux.clipboardPasteButton.alpha = if (snapshot.canPaste) 1f else 0.45f
    }

    private fun clearClipboardPreview() {
        clipboardSnapshot = SuzakuClipboardPolicy.inspect(
            text = null,
            secureInput = editorPolicy.secureInput,
        )
        renderClipboardSnapshot(clipboardSnapshot)
    }

    private fun resetKeyboardForEditor(attribute: EditorInfo?) {
        editorPolicy = SuzakuEditorPolicy.from(
            inputType = attribute?.inputType ?: InputType.TYPE_CLASS_TEXT,
            imeOptions = attribute?.imeOptions ?: EditorInfo.IME_ACTION_NONE,
        )
        if (!editorPolicy.editorCompletionsEnabled) {
            editorCompletions = emptyList()
        }
        val capitalize = useAutomaticShift() && (cursorCapitalization() ?: true)
        keyboardState.setNumberRowEnabled(imeSettings.numberRow)
        keyboardState.reset(
            profile = editorPolicy.keyboardProfile,
            capitalize = capitalize,
            signedNumbers = editorPolicy.signedNumbers,
            decimalNumbers = editorPolicy.decimalNumbers,
            enterKey = editorPolicy.enterKey,
        )
        if (::keyboardRows.isInitialized) {
            configureKeyboardRows(keyboardRows)
        }
    }

    private fun useAutomaticShift(): Boolean =
        imeSettings.autoCapitalization && !editorPolicy.secureInput &&
            (!editorPolicy.suggestionsEnabled || language == SuzakuInputLanguage.ENGLISH)

    // Avoid a round trip to the editor when it has requested no capitalization.
    private fun cursorCapitalization(): Boolean? {
        val flags = editorPolicy.capitalizationFlags
        if (flags == 0) return false
        val mode = currentInputConnection?.getCursorCapsMode(editorPolicy.inputType) ?: return null
        return mode.and(flags) != 0
    }

    private fun refreshAutomaticShift() {
        if (!useAutomaticShift()) {
            return
        }
        val capitalize = cursorCapitalization() ?: return
        if (keyboardState.applyAutomaticShift(capitalize) && ::keyboardRows.isInitialized) {
            configureKeyboardRows(keyboardRows)
        }
    }

    // Apply every edit to the editor and engine immediately. If the previous
    // strip still awaits layout, bind the latest rows once on the next loop
    // turn. Never delay the first draft, extend the wait or queue text.
    private fun refreshAfterEdit() {
        if (editRenderPending) return
        if (nativeActive && lastCandidateRenderState?.mode == CandidateRenderMode.NATIVE &&
            candidateStrip.isLayoutRequested && dock.isAttachedToWindow
        ) {
            editRenderPending = dock.post(renderLatestEdit)
            if (editRenderPending) {
                // A second edit can restore the exact same spelling before
                // the next frame. The old press still belongs to an earlier edit.
                cancelCandidatePresses()
                return
            }
        }
        refreshImeUi()
    }

    private fun cancelEditRender() {
        if (editRenderPending) {
            dock.removeCallbacks(renderLatestEdit)
            editRenderPending = false
        }
    }

    private fun refreshImeUi() {
        cancelEditRender()
        val snapshot = if (nativeActive) {
            readImeRenderSnapshot()
        } else {
            SuzakuImeRenderSnapshot.EMPTY
        }
        val preview = when {
            editorPolicy.secureInput -> getString(R.string.secure_input_placeholder)
            !editorPolicy.suggestionsEnabled -> getString(R.string.direct_input_placeholder)
            snapshot.displayText.isEmpty() -> getString(R.string.compose_placeholder)
            else -> snapshot.displayText
        }
        setTextIfChanged(composePreview, preview)
        setVisibilityIfChanged(inputLanguage, if (editorPolicy.suggestionsEnabled) View.VISIBLE else View.GONE)
        setTextIfChanged(inputLanguage, language.label)
        inputLanguage.contentDescription = getString(R.string.switch_language, language.label, language.next().label)
        val candidates = CandidateRenderState.present(
            snapshot, editor.generation, language.code,
            secure = editorPolicy.secureInput,
            suggestions = editorPolicy.suggestionsEnabled,
            editorLabels = if (editorPolicy.editorCompletionsEnabled) {
                editorCompletions.map(::editorCompletionLabel)
            } else null,
        )
        refreshCandidateStrip(candidateStrip, candidates)
        setVisibilityIfChanged(compactBubbleDot, if (candidates.hasActivity) View.VISIBLE else View.GONE)
        refreshDrawerVisibility()
    }

    private fun readImeRenderSnapshot(): SuzakuImeRenderSnapshot {
        if (nativePagingAvailable) {
            try {
                return SuzakuImeRenderSnapshot.fromPage(SuzakuNativeBridge.nativeRenderPage())
            } catch (_: UnsatisfiedLinkError) {
                nativePagingAvailable = false
            }
        }
        return SuzakuImeRenderSnapshot.fromNativePayload(SuzakuNativeBridge.nativeRenderSnapshot())
    }

    private fun changePage(source: View, delta: Int) {
        if (source !== candidateScroll && source !== previousPage && source !== nextPage) return
        val intent = lastCandidateRenderState?.turnPage(delta) ?: return
        dispatchCandidate(source, intent)
    }

    private fun canUseCandidate(source: View) = imePanelExpanded && !editRenderPending &&
        source.isEnabled && source.isAttachedToWindow && source.isShown

    private fun dispatchCandidate(source: View, intent: CandidateIntent) {
        val target = intent.target
        if (!canUseCandidate(source) || !nativeActive || !editorPolicy.suggestionsEnabled ||
            target !== lastCandidateRenderState || target.field != editor.generation ||
            target.language != language.code
        ) return
        val accepted = when (intent) {
            is CandidateIntent.Choose -> commitSelected(force = true, candidate = intent)
            is CandidateIntent.TurnPage -> target.matches(readImeRenderSnapshot()) &&
                SuzakuNativeBridge.nativePageCandidates(intent.delta)
        }
        if (accepted) tap(source)
        refreshImeUi()
    }

    private fun refreshPager(state: CandidateRenderState) {
        setVisibilityIfChanged(pager, if (state.showPager) View.VISIBLE else View.GONE)
        if (!state.showPager) return
        setEnabledState(previousPage, state.hasPrevious, disabledAlpha = 0.36f)
        setEnabledState(nextPage, state.hasNext, disabledAlpha = 0.36f)
        setTextIfChanged(pageNumber, getString(R.string.candidate_page, state.page + 1, state.pages))
        pageNumber.contentDescription = getString(R.string.candidate_page_description, state.page + 1, state.pages)
    }

    private fun refreshDrawerVisibility() {
        if (
            editorPolicy.secureInput &&
            (
                drawerMode == DrawerMode.VOICE ||
                    drawerMode == DrawerMode.HANDWRITE ||
                    drawerMode == DrawerMode.CLIPBOARD
            )
        ) {
            drawerMode = DrawerMode.KEYBOARD
        }
        val multimodalInputEnabled = !editorPolicy.secureInput
        setEnabledState(toolVoice, multimodalInputEnabled, disabledAlpha = 0.38f)
        setEnabledState(toolHandwrite, multimodalInputEnabled, disabledAlpha = 0.38f)
        setEnabledState(toolClipboard, multimodalInputEnabled, disabledAlpha = 0.38f)
        if (drawerMode == DrawerMode.KEYBOARD) {
            setVisibilityIfChanged(keyboardDrawer, View.VISIBLE)
            drawers?.root?.let { setVisibilityIfChanged(it, View.GONE) }
            if (lastDrawerRenderState != null) {
                lastDrawerRenderState = null
                refreshVoiceLevelMeter()
            }
            return
        }
        val voiceListening = voiceRecognizer?.isListening == true
        if (!voiceListening) {
            voicePhase = if (aux.voiceTranscriptInput.text?.isNotBlank() == true) {
                SuzakuVoicePhase.READY
            } else if (voicePhase == SuzakuVoicePhase.ERROR) {
                SuzakuVoicePhase.ERROR
            } else {
                SuzakuVoicePhase.IDLE
            }
        }
        val nextHandwriteStatus = when {
            selectedHandwriteSeed != null ->
                getString(R.string.handwrite_status_ready, selectedHandwriteSeed)
            aux.handwriteStatus.text == getString(R.string.handwrite_status_writing) ->
                aux.handwriteStatus.text.toString()
            aux.handwriteStatus.text == getString(R.string.handwrite_status_recognizing) ->
                aux.handwriteStatus.text.toString()
            else -> getString(R.string.handwrite_status_idle)
        }
        val state = DrawerRenderState(
            mode = drawerMode,
            panelExpanded = imePanelExpanded,
            secureInput = editorPolicy.secureInput,
            suggestionsEnabled = editorPolicy.suggestionsEnabled,
            voicePhase = voicePhase,
            voiceListening = voiceListening,
            voiceAvailable = voiceRecognizer?.isAvailable() == true,
            clipboardCanPaste = clipboardSnapshot.canPaste,
            selectedHandwriteSeed = selectedHandwriteSeed,
            handwriteStatus = nextHandwriteStatus,
        )
        if (state == lastDrawerRenderState) {
            return
        }
        if (state.mode != lastDrawerRenderState?.mode) aux.root.scrollTo(0, 0)
        lastDrawerRenderState = state
        setVisibilityIfChanged(aux.root, View.VISIBLE)
        setVisibilityIfChanged(keyboardDrawer, View.GONE)
        setVisibilityIfChanged(
            aux.voiceDrawer,
            if (drawerMode == DrawerMode.VOICE) View.VISIBLE else View.GONE,
        )
        setVisibilityIfChanged(
            aux.handwriteDrawer,
            if (drawerMode == DrawerMode.HANDWRITE) View.VISIBLE else View.GONE,
        )
        setVisibilityIfChanged(
            aux.clipboardDrawer,
            if (drawerMode == DrawerMode.CLIPBOARD) View.VISIBLE else View.GONE,
        )
        setVisibilityIfChanged(
            aux.settingsDrawer,
            if (drawerMode == DrawerMode.SETTINGS) View.VISIBLE else View.GONE,
        )
        setEnabledState(
            aux.clipboardPasteButton,
            multimodalInputEnabled && clipboardSnapshot.canPaste,
            disabledAlpha = 0.45f,
        )
        setEnabledState(aux.handwriteCanvas, multimodalInputEnabled)
        setEnabledState(aux.handwriteApplyButton, multimodalInputEnabled)
        setEnabledState(aux.handwriteClearButton, multimodalInputEnabled)
        setEnabledState(
            aux.voiceCommitButton,
            multimodalInputEnabled && editorPolicy.suggestionsEnabled,
        )
        syncVoiceStatusFromPhase()
        updateVoiceListenButton()
        refreshVoiceLevelMeter()
        setTextIfChanged(aux.handwriteStatus, nextHandwriteStatus)
    }

    private fun updateVoiceListenButton() {
        val recognizer = voiceRecognizer ?: return
        setTextIfChanged(
            aux.voiceListenButton,
            getString(
                if (recognizer.isListening) R.string.voice_stop else R.string.voice_listen
            ),
        )
        setEnabledState(
            aux.voiceListenButton,
            !editorPolicy.secureInput && recognizer.isAvailable(),
        )
    }

    private fun cancelCandidatePresses() {
        previousPage.cancelPendingInputEvents()
        previousPage.isPressed = false
        nextPage.cancelPendingInputEvents()
        nextPage.isPressed = false
        candidateScroll.cancelActiveGesture()
        for (index in 0 until candidateStrip.childCount) {
            candidateStrip.getChildAt(index).apply {
                cancelPendingInputEvents()
                isPressed = false
            }
        }
    }

    private fun refreshCandidateStrip(strip: LinearLayout, state: CandidateRenderState) {
        val previous = lastCandidateRenderState
        if (state == previous) return
        if (!state.sameTargets(previous)) {
            cancelCandidatePresses()
            val keepAnchor = state.mode == CandidateRenderMode.NATIVE && state.sharesPage(previous)
            if (!keepAnchor || state.labels != previous?.labels) {
                candidateScroll.rebind(if (keepAnchor) previous?.labels.orEmpty() else emptyList(), state.labels)
            }
        }
        lastCandidateRenderState = state
        refreshPager(state)
        strip.suppressLayout(true)
        try {
            when (state.mode) {
                CandidateRenderMode.EDITOR_COMPLETIONS -> {
                    strip.removeAllViews()
                    refreshEditorCompletions(strip)
                }
                CandidateRenderMode.NATIVE -> renderNativeCandidates(strip, state)
                CandidateRenderMode.SECURE -> renderStaticCandidate(strip, getString(R.string.candidate_secure_input))
                CandidateRenderMode.DIRECT -> renderStaticCandidate(strip, getString(R.string.candidate_direct_input))
                CandidateRenderMode.EMPTY -> renderStaticCandidate(strip, getString(R.string.candidate_empty))
                CandidateRenderMode.EDITOR_WAITING ->
                    renderStaticCandidate(strip, getString(R.string.candidate_editor_completion_waiting))
            }
        } finally {
            strip.suppressLayout(false)
            strip.requestLayout()
        }
    }

    private fun renderNativeCandidates(strip: LinearLayout, state: CandidateRenderState) {
        var childIndex = 0
        state.labels.forEachIndexed { index, label ->
            if (index > 0) {
                ensureCandidateSeparator(strip, childIndex)
                childIndex += 1
            }
            bindCandidateChip(
                ensureCandidateChip(strip, childIndex),
                CandidateChipBinding(
                    text = getString(R.string.candidate_label_format, index + 1, label),
                    primary = index == 0,
                    selected = index == state.selectedIndex,
                    index = index,
                    continuous = true,
                ),
            )
            childIndex += 1
        }
        trimCandidateChildren(strip, childIndex)
    }

    private fun renderStaticCandidate(strip: LinearLayout, text: String) {
        bindCandidateChip(
            ensureCandidateChip(strip, 0),
            CandidateChipBinding(
                text = text,
                primary = false,
                selected = false,
                index = -1,
                continuous = false,
            ),
        )
        trimCandidateChildren(strip, 1)
    }

    private fun ensureCandidateChip(strip: LinearLayout, index: Int): TextView {
        val current = strip.getChildAt(index)
        if (current is TextView) {
            return current
        }
        if (current != null) {
            strip.removeViewAt(index)
        }
        return TextView(this).also { strip.addView(it, index) }
    }

    private fun ensureCandidateSeparator(strip: LinearLayout, index: Int) {
        val current = strip.getChildAt(index)
        if (current != null && current !is TextView) {
            return
        }
        if (current != null) {
            strip.removeViewAt(index)
        }
        strip.addView(buildCandidateSeparator(), index)
    }

    private fun trimCandidateChildren(strip: LinearLayout, desiredCount: Int) {
        while (strip.childCount > desiredCount) {
            strip.removeViewAt(strip.childCount - 1)
        }
    }

    private fun buildCandidateSeparator(): View = View(this).apply {
        layoutParams = LinearLayout.LayoutParams(dp(1), dp(22)).apply {
            marginStart = dp(2)
            marginEnd = dp(2)
            gravity = Gravity.CENTER_VERTICAL
        }
        setBackgroundColor(Color.parseColor("#E2C9BE"))
        alpha = 0.55f
    }

    private fun editorCompletionLabel(completion: CompletionInfo): String =
        completion.label
            ?.toString()
            ?.takeIf { it.isNotBlank() }
            ?: completion.text.toString()

    private fun refreshEditorCompletions(strip: LinearLayout) {
        val choices = editorCompletions
        choices.forEachIndexed { index, completion ->
            val chip = buildCandidateChip(
                text = editorCompletionLabel(completion),
                primary = index == 0,
                selected = false,
                index = -1,
            )
            chip.setOnClickListener {
                if (canUseCandidate(it) && choices === editorCompletions && strip === candidateStrip &&
                    strip.getChildAt(index) === it
                ) {
                    commitEditorCompletion(completion)
                }
            }
            strip.addView(chip)
        }
    }

    private fun commitEditorCompletion(completion: CompletionInfo) {
        if (!editorPolicy.editorCompletionsEnabled || editorPolicy.secureInput) {
            return
        }
        val choices = editorCompletions
        val text = completion.text?.toString().orEmpty()
        if (text.isEmpty()) {
            return
        }
        val sameField = editor.dispatch(
            action = { it.commitCompletion(completion) },
            fallback = { if (choices === editorCompletions) it.commitText(text, 1) },
        )
        if (!sameField || choices !== editorCompletions) return
        editorCompletions = emptyList()
        refreshImeUi()
    }

    private fun refreshHandwriteCandidates(seeds: List<String>) {
        val owner = aux
        val field = editor.generation
        val strip = owner.handwriteCandidateStrip
        strip.removeAllViews()
        if (seeds.isEmpty()) {
            aux.handwriteStatus.text = getString(R.string.handwrite_status_idle)
            return
        }

        seeds.forEachIndexed { index, seed ->
            val chip = buildCandidateChip(
                seed,
                primary = index == 0,
                selected = seed == selectedHandwriteSeed,
                index = -1,
                animateAppearance = true,
            )
            chip.setOnClickListener {
                // A disappearing chip can retain its parent during a strip transition.
                if (field != editor.generation || !ownsDrawer(owner, DrawerMode.HANDWRITE) ||
                    strip.getChildAt(index) !== it
                ) return@setOnClickListener
                if (applyHandwriteSeed(seed, auto = false)) {
                    refreshHandwriteCandidates(seeds)
                }
            }
            strip.addView(chip)
        }
    }

    private fun applyHandwriteSeed(seed: String, auto: Boolean, totalSeeds: Int = 1): Boolean {
        val owner = drawers ?: return false
        if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return false
        selectedHandwriteSeed = seed
        if (editorPolicy.suggestionsEnabled) {
            if (!replaceDraft(seed) || !ownsDrawer(owner, DrawerMode.HANDWRITE)) return false
            refreshImeUi()
        }
        owner.handwriteStatus.text = if (auto) {
            getString(R.string.handwrite_status_auto, seed)
        } else if (totalSeeds > 1) {
            getString(R.string.handwrite_status_ready_count, totalSeeds, seed)
        } else {
            getString(R.string.handwrite_status_ready, seed)
        }
        return true
    }

    private fun buildCandidateChip(
        text: String,
        primary: Boolean,
        selected: Boolean,
        index: Int,
        continuous: Boolean = false,
        animateAppearance: Boolean = false,
    ): TextView {
        val chip = TextView(this)
        bindCandidateChip(
            chip,
            CandidateChipBinding(text, primary, selected, index, continuous),
        )
        if (animateAppearance) {
            chip.alpha = 0f
            chip.translationY = dp(4).toFloat()
            chip.post { chip.animate().alpha(1f).translationY(0f).setDuration(120L).start() }
        }
        return chip
    }

    private fun bindCandidateChip(view: TextView, binding: CandidateChipBinding) {
        val previous = view.tag as? CandidateChipBinding
        if (previous == binding) {
            return
        }
        view.animate().cancel()
        view.isSingleLine = true
        setTextIfChanged(view, binding.text)
        val horizontal = if (binding.primary) dp(12) else if (binding.continuous) dp(10) else dp(14)
        // A word, a long sentence and the empty hint share one touch height.
        view.gravity = Gravity.CENTER
        view.minHeight = dp(44)
        val vertical = dp(3)
        if (
            view.paddingLeft != horizontal ||
            view.paddingTop != vertical ||
            view.paddingRight != horizontal ||
            view.paddingBottom != vertical
        ) {
            view.setPadding(horizontal, vertical, horizontal, vertical)
        }
        val textSize = if (binding.primary) 17f else if (binding.continuous) 14f else 15f
        val previousTextSize = when {
            previous?.primary == true -> 17f
            previous?.continuous == true -> 14f
            else -> 15f
        }
        if (previous == null || previousTextSize != textSize) {
            view.textSize = textSize
        }
        val minWidth = when {
            binding.primary -> dp(80)
            binding.continuous -> dp(44)
            else -> 0
        }
        if (view.minWidth != minWidth) {
            view.minWidth = minWidth
        }
        if (
            previous == null ||
            previous.selected != binding.selected ||
            previous.primary != binding.primary ||
            previous.continuous != binding.continuous
        ) {
            view.setTextColor(
                when {
                    binding.selected -> 0xFF8F2F20.toInt()
                    binding.primary -> 0xFF6D2D20.toInt()
                    else -> 0xFF664039.toInt()
                }
            )
            view.setBackgroundResource(
                when {
                    binding.selected && !binding.primary -> R.drawable.candidate_chip_selected
                    binding.selected || binding.primary -> R.drawable.candidate_chip_primary
                    binding.continuous -> R.drawable.candidate_chip_flat
                    else -> R.drawable.candidate_chip_secondary
                }
            )
        }
        val params = view.layoutParams as? LinearLayout.LayoutParams
        val marginEnd = if (binding.continuous) dp(0) else dp(8)
        if (params == null) {
            view.layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ).apply { this.marginEnd = marginEnd }
        } else if (params.marginEnd != marginEnd) {
            params.marginEnd = marginEnd
            view.layoutParams = params
        }
        view.alpha = 1f
        view.translationY = 0f
        view.tag = binding
        if (binding.index >= 0) {
            view.setOnClickListener(nativeCandidateClickListener)
        } else {
            view.setOnClickListener(null)
            view.isClickable = false
        }
    }

    private fun prepareCandidate(choice: CandidateIntent.Choose): Boolean {
        val page = choice.target
        if (nativeCheckedCommitAvailable) {
            try {
                return SuzakuNativeBridge.nativeCommitCandidate(
                    page.language, page.spelling, page.page, choice.slot, choice.text,
                )
            } catch (_: UnsatisfiedLinkError) {
                nativeCheckedCommitAvailable = false
            }
        }
        // Older libraries have no checked commit. All editor edits run on
        // the main thread. Compare the entire page before using the old pair.
        if (!page.matches(readImeRenderSnapshot())) return false
        SuzakuNativeBridge.nativeSelectCandidate(choice.slot)
        return SuzakuNativeBridge.nativeCommitSelected(true)
    }

    private fun commitSelected(force: Boolean, candidate: CandidateIntent.Choose? = null): Boolean {
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.suggestionsEnabled) return false
        val field = editor.generation
        val start = composingStart
        val original = candidate?.target?.spelling ?: SuzakuNativeBridge.nativeDisplayText()
        val prepared = if (candidate == null) {
            SuzakuNativeBridge.nativeCommitSelected(force)
        } else {
            prepareCandidate(candidate)
        }
        if (!prepared) return false
        val text = SuzakuNativeBridge.nativeTakeLastCommittedText()
        choiceUpdates.clear()
        composingStart = -1
        if (candidate != null) {
            val choice = SuzakuNextWord.afterChoice(start, text.length, language)
            nextWord = choice
            if (choice != null) {
                choiceUpdates.choice(start + original.length, choice.caret)
            } else {
                SuzakuNativeBridge.nativeClearMarkedText()
            }
        }
        // commitText replaces the composing region. Finishing it first would
        // keep the phonetic spelling and append the conversion a second time.
        val written = text.isNotEmpty() && connection.commitText(text, 1)
        if (!editor.owns(field, connection)) return false
        if (!written) {
            choiceUpdates.clear()
            nextWord = null
            composingStart = start
            SuzakuNativeBridge.nativeClearMarkedText()
            SuzakuNativeBridge.nativeReplaceMarkedText(original)
            return false
        }
        selectedHandwriteSeed = null
        refreshAutomaticShift()
        return true
    }

    private fun setTextIfChanged(view: TextView, value: CharSequence) {
        if (view.text.toString() != value.toString()) {
            view.text = value
        }
    }

    private fun setVisibilityIfChanged(view: View, visibility: Int) {
        if (view.visibility != visibility) {
            view.visibility = visibility
        }
    }

    private fun setEnabledState(
        view: View,
        enabled: Boolean,
        disabledAlpha: Float? = null,
    ) {
        if (view.isEnabled != enabled) {
            view.isEnabled = enabled
        }
        disabledAlpha?.let { alpha ->
            val nextAlpha = if (enabled) 1f else alpha
            if (view.alpha != nextAlpha) {
                view.alpha = nextAlpha
            }
        }
    }

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    private fun styleToolButton(button: ImageButton) {
        button.setBackgroundResource(R.drawable.tool_button_bg)
        button.imageTintList = android.content.res.ColorStateList.valueOf(Color.parseColor("#784238"))
    }

    private fun styleActionButton(button: Button, compact: Boolean = false) {
        button.setBackgroundResource(R.drawable.gboard_action_button_bg)
        button.setTextColor(Color.parseColor("#204667"))
        button.isAllCaps = false
        button.textSize = if (compact) 13f else 14f
        val minHeight = dp(if (compact) 38 else 42)
        button.minHeight = minHeight
        button.minimumHeight = minHeight
        button.setPadding(
            dp(if (compact) 12 else 14),
            dp(if (compact) 8 else 10),
            dp(if (compact) 12 else 14),
            dp(if (compact) 8 else 10),
        )
    }

    private fun buildStripTransition(): LayoutTransition = LayoutTransition().apply {
        setDuration(LayoutTransition.APPEARING, 120L)
        setDuration(LayoutTransition.CHANGE_APPEARING, 120L)
        setDuration(LayoutTransition.DISAPPEARING, 90L)
    }

    private fun syncVoiceStatusFromPhase() {
        val status = when (voicePhase) {
            SuzakuVoicePhase.IDLE -> getString(R.string.voice_status_idle)
            SuzakuVoicePhase.STARTING -> getString(R.string.voice_status_starting)
            SuzakuVoicePhase.LISTENING -> getString(R.string.voice_status_listening)
            SuzakuVoicePhase.HEARING -> getString(R.string.voice_status_hearing)
            SuzakuVoicePhase.PROCESSING -> getString(R.string.voice_status_processing)
            SuzakuVoicePhase.READY -> getString(R.string.voice_status_ready)
            SuzakuVoicePhase.ERROR -> aux.voiceStatus.text?.takeIf { it.isNotBlank() }
                ?: getString(R.string.voice_status_idle)
        }
        setTextIfChanged(aux.voiceStatus, status)
    }

    private fun refreshVoiceLevelMeter() =
        drawers?.voiceLevelMeter?.refresh(voicePhase, imePanelExpanded && drawerMode == DrawerMode.VOICE)

    private fun refreshPanelVisibility() {
        panelAnimator.sync(imePanelExpanded)
    }

    private fun expandIme(mode: DrawerMode) {
        cancelKeyPresses()
        val next = if (
            editorPolicy.secureInput &&
            (
                mode == DrawerMode.VOICE ||
                    mode == DrawerMode.HANDWRITE ||
                    mode == DrawerMode.CLIPBOARD
            )
        ) {
            DrawerMode.KEYBOARD
        } else {
            mode
        }
        if (next != drawerMode) cancelDrawerInput()
        drawerMode = next
        ensureDrawer(drawerMode)
        dock.setToolsVisible(drawerMode != DrawerMode.KEYBOARD)
        val wasExpanded = imePanelExpanded
        imePanelExpanded = true
        if (!wasExpanded) panelAnimator.expand()
        refreshImeUi()
        if (drawerMode == DrawerMode.CLIPBOARD) {
            refreshClipboardDrawer()
        }
    }

    private fun collapseIme() {
        cancelCandidatePresses()
        cancelKeyPresses()
        cancelDrawerInput()
        clearClipboardPreview()
        lastDrawerRenderState = null
        val wasExpanded = imePanelExpanded
        imePanelExpanded = false
        if (wasExpanded) panelAnimator.collapse()
        else refreshPanelVisibility()
        refreshVoiceLevelMeter()
    }
}
