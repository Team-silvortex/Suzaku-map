package dev.suzaku.android.ime

import android.animation.LayoutTransition
import android.content.ActivityNotFoundException
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Intent
import android.content.res.Configuration
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.text.InputType
import android.view.Gravity
import android.view.KeyEvent
import android.view.LayoutInflater
import android.view.View
import android.view.ViewStub
import android.view.inputmethod.CompletionInfo
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.widget.Button
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast

private enum class DrawerMode { KEYBOARD, STICKERS, VOICE, HANDWRITE, CLIPBOARD }
private const val MAX_EDITOR_COMPLETIONS = 6

private data class ClipboardRead(
    val text: String?,
    val sensitive: Boolean,
    val hasContent: Boolean,
)

private data class DrawerRenderState(
    val mode: DrawerMode,
    val panelExpanded: Boolean,
    val secureInput: Boolean,
    val compositionEnabled: Boolean,
    val voicePhase: SuzakuVoicePhase,
    val voiceListening: Boolean,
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
    private var rebuildingEditor: EditorInfo? = null
    private var rebuildingConnection: InputConnection? = null
    private var rebuildingFolded = false
    private var orientation = Configuration.ORIENTATION_UNDEFINED
    // Android has already replaced currentInputEditorInfo by the time
    // onStartInput(restarting = true) runs. Keep only the previous identity.
    private class DraftOwner(val token: Any, info: EditorInfo) {
        val app: String = info.packageName
        val field = info.fieldId
        val type = info.inputType
        val options = info.imeOptions
        var caret = info.initialSelStart.takeIf { it == info.initialSelEnd && it >= 0 }
        fun sameEditor(next: EditorInfo?, binding: Any?) = token === binding &&
            next != null && field > 0 && field == next.fieldId && app == next.packageName &&
            type == next.inputType && options == next.imeOptions &&
            caret != null && caret == next.initialSelStart && caret == next.initialSelEnd
    }
    private class WritingHandoff(val draft: WritingDraft, val spelling: String, val open: Boolean)
    private var queuedWriting: WritingHandoff? = null
    private var draftOwner: DraftOwner? = null
    private var rotationDraft: SuzakuRotationDraft? = null
    private val rotationHandler by lazy { Handler(Looper.getMainLooper()) }
    private var holdingRotationPage = false
    private val expireRotation = Runnable { forgetRotation() }
    private var queuedRotation: SuzakuRotationDraft? = null
    private val restoreAfterClose = Runnable {
        val saved = queuedRotation ?: return@Runnable
        queuedRotation = null
        val writing = queuedWriting
        queuedWriting = null
        currentInputEditorInfo?.let {
            restoreRotation(saved, it)
            if (writing != null) restoreWriting(writing)
        }
        if (::imePanel.isInitialized) refreshImeUi()
    }
    private var foldedEditor: FoldedEditor? = null
    private lateinit var composePreview: TextView
    private lateinit var inputLanguage: Button
    private var languages = SuzakuLanguagePair()
    private val language get() = languages.current
    private var languagePicker: View? = null
    private val editor = SuzakuEditorCallbacks { currentInputConnection }
    private var composingStart = -1
    private var writingDraft = false
    private var nextWord: SuzakuNextWord? = null
    private val choiceUpdates = SuzakuChoiceUpdates()
    private lateinit var candidateScroll: SuzakuCandidateScrollView
    private lateinit var candidateChips: SuzakuCandidateChips
    private val candidateStrip get() = candidateChips.strip
    private lateinit var keyboardDrawer: View
    private lateinit var toolKeyboard: ImageButton
    private lateinit var toolStickers: ImageButton
    private var stickers: StickerPanel? = null
    private lateinit var toolVoice: ImageButton
    private lateinit var toolHandwrite: ImageButton
    private lateinit var toolClipboard: ImageButton
    private lateinit var toolSettings: ImageButton
    private lateinit var toolCollapse: ImageButton
    private lateinit var imePanel: LinearLayout
    private var fan: SuzakuContinuationFan? = null
    private var smart: SmartKeyboard? = null
    private var typingHeight = 0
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
    private var lastEmptyHint = 0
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
    private val applicationKeyboard = SuzakuKeyboardState()
    private var chat: SuzakuChat? = null
    private var chatPreview: SmartKeyboard.Bookmark? = null
    private var chatSource: SuzakuImeRenderSnapshot? = null
    private var chatField = -1L
    private var chatConnection: InputConnection? = null
    private var chatPanel: SuzakuChatPanel? = null
    private var workspace: WritingPanel? = null
    private var parked: WritingDraft? = null
    private var shortPreview: SmartKeyboard.Bookmark? = null
    private var longPreview: SmartKeyboard.Bookmark? = null
    private val typingLanguages get() = workspace?.draft?.languages ?: chat?.languages ?: languages
    private val typingLanguage get() = typingLanguages.current
    private val keyboardState get() = workspace?.draft?.keyboard ?: chat?.keyboard ?: applicationKeyboard
    private val keyboardRows = SuzakuKeyboardRows(
        onPress = { view, key ->
            tap(view)
            handleSoftKeyPress(key)
        },
        onRepeat = { view ->
            tap(view)
            deleteLastCharacter()
            refreshAfterEdit()
        },
        onRepeatEnd = ::refreshAutomaticShift,
        onRebuild = ::closeKeyPopups,
        showPicker = {
            cancelKeyPresses()
            SuzakuImeHandoff.picker(this)
        },
        visibleChoice = { smart?.firstDirect() },
    )
    private lateinit var settingsStore: SuzakuImeSettingsStore
    private var renderedSkin: SuzakuSkin? = null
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
        orientation = resources.configuration.orientation
        SuzakuImeHandoff.attach(this)
        if (BuildConfig.ASSISTANT_ONLINE) {
            smart = SmartKeyboard(this, ::ownsSmart, ::reviewSmart, ::chooseSmart, {
                cancelKeyPresses()
                cancelCandidatePresses()
            }, {
                if (fan?.target is SmartChoices) closeFan()
            }, ::tap, ::refreshImeUi, {
                isInputViewShown && imePanelExpanded && drawerMode == DrawerMode.KEYBOARD &&
                    chat == null && canOpenChat() && currentInputConnection != null
            }, { openPanel(ModelCredentialActivity.SET_UP_TYPING) }, {
                if (isInputViewShown && inLocalPractice()) {
                    currentInputConnection?.performPrivateCommand(LocalPracticeField.TRY_AI, null)
                }
            })
        }
        settingsStore = SuzakuImeSettingsStore(this)
        imeSettings = settingsStore.load()
        keyboardState.setNumberRowEnabled(imeSettings.numberRow)
    }

    override fun onEvaluateFullscreenMode() = false

    override fun onComputeInsets(outInsets: Insets) {
        super.onComputeInsets(outInsets)
        if (::dock.isInitialized && dock.foldedPosition != null && compactBubbleShell.isShown) {
            val xy = IntArray(2)
            compactBubbleShell.getLocationInWindow(xy)
            outInsets.touchableInsets = Insets.TOUCHABLE_INSETS_REGION
            outInsets.touchableRegion.set(
                xy[0], xy[1], xy[0] + compactBubbleShell.width, xy[1] + compactBubbleShell.height,
            )
            // Outside the circle's bounds, keep the app at full size and
            // leave gestures to the app. No overlay permission is involved.
            outInsets.contentTopInsets = dock.rootView.height
            outInsets.visibleTopInsets = outInsets.contentTopInsets
            return
        }
        if (::dock.isInitialized && imePanelExpanded && dock.isShown && isInputViewShown) {
            SuzakuBubbleService.keyboardHeight(this, dock.occupiedHeight)
        }
        // Temporary candidates cover part of the app, like Android's separate
        // candidate frame. Keep its editor sized for the ordinary keyboard.
        // Visible and touchable insets still include the entire wheel.
        if ((fan != null || chat != null || workspace != null) && typingHeight > 0 && dock.isShown) {
            outInsets.contentTopInsets += (dock.height - typingHeight).coerceAtLeast(0)
        }
    }

    override fun onWindowHidden() {
        clearParked()
        cancelDrawerInput()
        forgetRotation()
        foldedEditor = null
        SuzakuBubbleService.keyboardHeight(this, 0)
        SuzakuBubbleService.folded(this, false)
        closeLanguagePicker()
        closeFan()
        dismissWriting()
        dismissChat()
        smart?.clear()
        smart?.show(false)
        super.onWindowHidden()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        val writing = workspace?.takeIf(::ownsWriting)
        val dormant = parked
        chat?.stopDictation()
        cancelDrawerInput()
        smart?.clear()
        // Keep the ordinary synchronous view rebuild separate from an editor
        // restarting its own connection immediately after a rotation.
        forgetRotation()
        if (orientation != newConfig.orientation) rememberRotation()
        orientation = newConfig.orientation
        cancelKeyPresses(updateAutomaticShift = false)
        rebuildingEditor = currentInputEditorInfo
        rebuildingConnection = currentInputConnection
        rebuildingFolded = foldedAndVisible()
        try {
            super.onConfigurationChanged(newConfig)
            if (sameEditorDuringRebuild(currentInputEditorInfo)) {
                if (writing != null) rebindWriting(writing)
                else if (dormant != null && isInputViewShown && canWrite()) {
                    dormant.rebind(editor.generation)
                    parked = dormant
                    refreshImeUi()
                }
            }
        } finally {
            rebuildingEditor = null
            rebuildingConnection = null
            rebuildingFolded = false
        }
    }

    private fun forgetRotation(redraw: Boolean = true) {
        queuedWriting = null
        if (rotationDraft != null) {
            rotationHandler.removeCallbacks(expireRotation)
            rotationDraft = null
        }
        if (queuedRotation != null) {
            rotationHandler.removeCallbacks(restoreAfterClose)
            queuedRotation = null
        }
        if (holdingRotationPage) {
            holdingRotationPage = false
            if (redraw) refreshImeUi()
        }
    }

    // A new dock can draw while Android is between closing the old composing
    // span and restarting its editor. Leave just the already painted local
    // page in place. No native composition, clickable target or AI result
    // survives the close. An ordinary loss of composition has no such page.
    private fun canHoldPage(saved: SuzakuRotationDraft): Boolean {
        val page = lastCandidateRenderState ?: return false
        return saved === rotationDraft && saved.freshAt(SystemClock.elapsedRealtime()) &&
            isInputViewShown && imePanelExpanded && drawerMode == DrawerMode.KEYBOARD &&
            chat == null && workspace == null && smart?.usesModel != true && !editRenderPending &&
            page.mode == CandidateRenderMode.NATIVE && page.field == editor.generation &&
            page.language == language.code && page.spelling == saved.spelling && page.page == saved.page
    }

    private fun holdRotationPage() {
        closeFan()
        cancelCandidatePresses()
        lastCandidateRenderState = null
        holdingRotationPage = true
    }

    private fun captureDraft(): SuzakuRotationDraft? {
        if (Build.VERSION.SDK_INT < 30 || !isInputViewShown || !editorPolicy.compositionEnabled ||
            composingStart < 0 || writingDraft || !hasDraft()
        ) return null
        val owner = draftOwner ?: return null
        val snapshot = readImeRenderSnapshot()
        return SuzakuRotationDraft(
            owner.token, owner.app, owner.field, owner.type, owner.options,
            language, composingStart, snapshot.displayText, snapshot.page, SystemClock.elapsedRealtime(),
        )
    }

    private fun rememberRotation() {
        rotationDraft = captureDraft() ?: return
        rotationHandler.postDelayed(expireRotation, SuzakuRotationDraft.LIFETIME_MS)
    }

    private fun matchesRotation(saved: SuzakuRotationDraft, info: EditorInfo): Boolean {
        if (Build.VERSION.SDK_INT < 30 || !nativeActive || !editorPolicy.compositionEnabled ||
            !isInputViewShown || !saved.freshAt(SystemClock.elapsedRealtime())
        ) return false
        return saved.matches(
            currentInputBinding?.connectionToken, info.packageName, info.fieldId, info.inputType,
            info.imeOptions, language, info.initialSelStart, info.initialSelEnd,
        ) { length -> info.getInitialTextBeforeCursor(length, 0) }
    }

    private fun restoreRotation(saved: SuzakuRotationDraft, info: EditorInfo) {
        val connection = currentInputConnection ?: return
        val generation = editor.generation
        // Only mark the existing letters. Never send a replacement or a
        // commit to a restarting editor, even when it refuses the span.
        if (!matchesRotation(saved, info) || !connection.setComposingRegion(saved.start, saved.end) ||
            !editor.owns(generation, connection)
        ) return
        if (!SuzakuNativeBridge.nativeReplaceMarkedText(saved.spelling)) {
            connection.finishComposingText()
            return
        }
        composingStart = saved.start
        if (saved.page > 0) SuzakuNativeBridge.nativePageCandidates(saved.page)
    }

    private fun foldedAndVisible() = ::dock.isInitialized && !imePanelExpanded &&
        dock.isShown && dock.foldedPosition != null

    private fun sameEditorDuringRebuild(editor: EditorInfo?) =
        editor != null && editor === rebuildingEditor && rebuildingConnection != null &&
            currentInputConnection === rebuildingConnection

    // Match the locale of the keyboard views, including dynamic status text.
    private val captions get() = if (::dock.isInitialized) dock.resources else resources

    private fun activeSkin() = settingsStore.appearance.resolve(resources.configuration.uiMode)

    override fun onCreateInputView(): View {
        closeLanguagePicker()
        dismissWriting(render = false)
        dismissChat(render = false)
        closeFan()
        cancelDrawerInput()
        drawers?.voiceLevelMeter?.refresh(SuzakuVoicePhase.IDLE, false)
        cancelEditRender()
        voiceRecognizer?.cancel()
        voiceRecognizer = null
        drawers = null
        val skin = activeSkin()
        val themed = keyboardTheme(skin)
        val root = LayoutInflater.from(themed).inflate(R.layout.input_view, null, false)
        renderedSkin = skin
        setCandidatesViewShown(false)
        bindViews(root)
        keyboardRows.render(keyboardState.rows())
        configureToolButtons()
        drawerMode = DrawerMode.KEYBOARD
        refreshPanelVisibility()
        return root
    }

    // Rebind the visual tree only. Restarting the input method would clear the
    // native spelling, current candidate page and the editor's composing span.
    private fun updateSkin() {
        if (!::dock.isInitialized || renderedSkin == activeSkin()) return
        val writing = workspace?.takeIf(::ownsWriting)
        cancelKeyPresses(updateAutomaticShift = false)
        dock.cancelPendingInputEvents()
        setInputView(onCreateInputView())
        if (writing != null && editor.owns(writing.draft.field, writing.connection)) rebindWriting(writing)
        refreshImeUi()
    }

    override fun onStartInput(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInput(attribute, restarting)
        val rebuilding = restarting && sameEditorDuringRebuild(attribute)
        // Text editors can restart the connection without a configuration
        // change. Verify the old owner, caret and exact suffix before marking
        // anything. Never restore an in-flight request or retype the letters.
        val saved = if (restarting && !rebuilding) rotationDraft ?: queuedRotation ?: captureDraft() else null
        // Many editors open a second connection just after the synchronous
        // configuration rebuild. Carry only the local draft, never the old
        // view, connection, model tickets or pending gestures.
        val writing = if (restarting && !rebuilding && isInputViewShown && nativeActive &&
            draftOwner?.sameEditor(attribute, currentInputBinding?.connectionToken) == true
        ) {
            queuedWriting ?: workspace?.let { WritingHandoff(it.draft, it.original.displayText, true) }
                ?: parked?.let { WritingHandoff(it, SuzakuNativeBridge.nativeDisplayText(), false) }
        } else null
        val awaitingClose = saved != null && composingStart == saved.start && hasDraft()
        val keepPage = awaitingClose && canHoldPage(saved)
        if (restarting && !rebuilding && saved == null && hasDraft()) currentInputConnection?.finishComposingText()
        resetField(keepDraft = rebuilding)
        // Android will immediately build and start a fresh view. Keep the active
        // session, spelling, page and shift state; never repaint the outgoing dock.
        if (rebuilding) return
        imeSettings = settingsStore.load()
        hand = settingsStore.hand
        if (::dock.isInitialized) dock.dock(hand)
        setCandidatesViewShown(false)
        languages = settingsStore.languages
        resetKeyboardForEditor(attribute)
        if (keyboardRows.bound) syncKeyHaptics()
        draftOwner = if (editorPolicy.compositionEnabled &&
            attribute != null && attribute.fieldId > 0 && !attribute.packageName.isNullOrEmpty()
        ) currentInputBinding?.connectionToken?.let { DraftOwner(it, attribute) } else null
        // Passwords and direct fields can be the first editor after process
        // start. They do not need to load the native library or its dictionaries.
        if (editorPolicy.compositionEnabled) {
            nativeActive = if (editorPolicy.conversionOnly) {
                SuzakuNativeBridge.nativeActivateConversionSession()
            } else {
                SuzakuNativeBridge.nativeActivateSession()
            }
            SuzakuNativeBridge.nativeSetInputLanguage(language.code)
            if (saved != null && attribute != null) {
                if (awaitingClose) {
                    // The old connection can report its lost span *after* the
                    // restart. Drain queued selection events before marking
                    // the new range, without extending the original expiry.
                    queuedRotation = saved
                    if (keepPage && matchesRotation(saved, attribute)) holdRotationPage()
                    rotationHandler.post(restoreAfterClose)
                } else {
                    restoreRotation(saved, attribute)
                }
            }
            SuzakuLanguageWarmup.request(language)
        } else {
            deactivateSession()
        }
        if (writing != null) {
            if (queuedRotation != null) queuedWriting = writing
            else restoreWriting(writing)
        }
        if (::imePanel.isInitialized) refreshImeUi()
    }

    override fun onStartInputView(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(attribute, restarting)
        // A rotation may rebuild the view, restart the connection, then
        // finish and start input again with restarting=false, all while the
        // same field stays visible. Text ownership is reset in onStartInput.
        val keepFolded = (rebuildingFolded && sameEditorDuringRebuild(attribute)) ||
            (foldedAndVisible() && foldedEditor?.matches(
                currentInputBinding?.connectionToken, attribute?.fieldId, restarting,
            ) == true)
        if (!keepFolded) foldedEditor = null
        updateSkin()
        if (drawerMode != DrawerMode.KEYBOARD) cancelDrawerInput()
        drawerMode = DrawerMode.KEYBOARD
        dock.setToolsVisible(false)
        imePanelExpanded = !keepFolded
        dock.foldedPosition = if (keepFolded) initialPosition() else null
        SuzakuBubbleService.folded(this, keepFolded)
        refreshPanelVisibility()
        refreshImeUi()
        showRequestedPracticeTool()
    }

    override fun onAppPrivateCommand(action: String?, data: Bundle?) {
        if (action != PracticeTool.SHOW) return super.onAppPrivateCommand(action, data)
        if (isInputViewShown) showRequestedPracticeTool()
    }

    private fun showRequestedPracticeTool() {
        val tool = PracticeTool.take(currentInputEditorInfo, packageName) ?: return
        if (!canOpenChat() || currentInputConnection == null || workspace != null) return
        if (!imePanelExpanded) expandIme(DrawerMode.KEYBOARD)
        when (tool) {
            PracticeTool.ASSISTANT -> openChat()
            // App navigation is never a microphone tap. Wait for Listen.
            PracticeTool.VOICE -> expandIme(DrawerMode.VOICE)
        }
    }

    override fun onFinishInputView(finishingInput: Boolean) {
        if (!finishingInput && sameEditorDuringRebuild(currentInputEditorInfo)) return
        resetField()
        super.onFinishInputView(finishingInput)
    }

    override fun onFinishInput() {
        draftOwner = null
        deactivateSession()
        resetField()
        super.onFinishInput()
    }

    private fun resetField(keepDraft: Boolean = false) {
        clearParked()
        dismissWriting(render = false)
        smart?.clear()
        smart?.show(false)
        dismissChat(render = false)
        editor.invalidate()
        clearStickers()
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        editorCompletions = emptyList()
        if (!keepDraft) {
            forgetRotation(redraw = false)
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
        aux.handwriteStatus.text = captions.getString(R.string.handwrite_status_idle)
        clearClipboardPreview()
    }

    private fun deactivateSession() {
        if (!nativeActive) return
        SuzakuNativeBridge.nativeDeactivateSession()
        nativeActive = false
    }

    private fun canSwitchLanguage(source: View) = source === inputLanguage && imePanelExpanded &&
        editorPolicy.compositionEnabled && source.isShown && source.isAttachedToWindow &&
        currentInputConnection != null && (chat?.let(::ownsChat) ?: true) && (workspace?.let(::ownsWriting) ?: true)

    private fun chooseLanguage(source: View, next: SuzakuInputLanguage) {
        forgetRotation()
        tap(source)
        cancelKeyPresses()
        if (next == typingLanguage) return
        if (drawerMode == DrawerMode.VOICE) cancelDrawerInput()
        cancelCandidatePresses()
        workspace?.let {
            if (ownsWriting(it)) {
                it.draft.switchLanguage(next)
                refreshImeUi()
            }
            return
        }
        val owner = chat
        if (owner == null) {
            setLanguage(languages.select(next))
        } else if (ownsChat(owner)) {
            owner.switchLanguage(next)
            refreshImeUi()
        }
    }

    // Replace one row in place. An Android popup would take focus from the
    // composing editor on some devices. Never reuse an old menu's buttons.
    private fun showLanguagePicker() {
        val connection = currentInputConnection ?: return
        val field = editor.generation
        val owner = chat
        cancelKeyPresses()
        cancelCandidatePresses()
        val bar = workspace?.actions ?: imePanel.findViewById<View>(R.id.composeBar)
        val parent = bar.parent as LinearLayout
        val row = LayoutInflater.from(dock.context).inflate(R.layout.keyboard_languages, imePanel, false)
        fun bind(id: Int, option: SuzakuInputLanguage?) {
            val button = row.findViewById<Button>(id)
            if (option == typingLanguage) {
                button.isSelected = true
                button.setBackgroundResource(R.drawable.assistant_button)
                button.setTextColor(dock.context.skinColor(R.attr.skinOnAccent))
            }
            button.setOnClickListener { source ->
                if (row !== languagePicker || !source.isShown || !source.isAttachedToWindow) return@setOnClickListener
                if (option == null || !editor.owns(field, connection) || chat !== owner ||
                    !editorPolicy.compositionEnabled || (owner != null && !ownsChat(owner))) {
                    closeLanguagePicker()
                } else {
                    chooseLanguage(source, option)
                }
            }
        }
        bind(R.id.languageEnglish, SuzakuInputLanguage.ENGLISH)
        bind(R.id.languageChinese, SuzakuInputLanguage.CHINESE)
        bind(R.id.languageJapanese, SuzakuInputLanguage.JAPANESE)
        bind(R.id.languageCancel, null)
        languagePicker = row
        bar.visibility = View.GONE
        parent.addView(row, parent.indexOfChild(bar))
    }

    private fun closeLanguagePicker() {
        val row = languagePicker ?: return
        languagePicker = null
        row.cancelPendingInputEvents()
        (row.parent as? LinearLayout)?.removeView(row)
        (workspace?.actions ?: imePanel.findViewById<View>(R.id.composeBar)).visibility = View.VISIBLE
    }

    private fun setLanguage(pair: SuzakuLanguagePair) {
        val next = pair.current
        if (nativeActive && !SuzakuNativeBridge.nativeSetInputLanguage(next.code)) return
        smart?.changeLanguage(next.code)
        choiceUpdates.clear()
        discardNextWord()
        languages = pair
        if (nativeActive) SuzakuLanguageWarmup.request(next)
        settingsStore.languages = languages
        if (!useAutomaticShift() && keyboardState.applyAutomaticShift(false)) {
            keyboardRows.render(keyboardState.rows())
        }
        refreshAutomaticShift()
        refreshImeUi()
    }

    override fun onDestroy() {
        clearParked()
        dismissWriting(render = false)
        clearStickers()
        smart?.destroy()
        smart = null
        forgetRotation(redraw = false)
        foldedEditor = null
        SuzakuBubbleService.keyboardHeight(this, 0)
        SuzakuBubbleService.folded(this, false)
        SuzakuImeHandoff.detach(this)
        dismissChat(render = false)
        editor.invalidate()
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        editorCompletions = emptyList()
        if (::clipboardManager.isInitialized) {
            clipboardManager.removePrimaryClipChangedListener(clipboardChangedListener)
        }
        voiceRecognizer?.cancel()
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
            draftOwner?.caret = newSelStart.takeIf { it == newSelEnd && it >= 0 }
            val closing = rotationDraft?.isClosingRange(
                oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd,
            ) == true
            if (rotationDraft?.sameCaret(newSelStart, newSelEnd) == false ||
                (holdingRotationPage && rotationDraft != null && !closing)
            ) forgetRotation()
            if (queuedRotation?.isClosingRange(
                    oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd,
                ) == false
            ) forgetRotation()
            if (choiceUpdates.consume(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)) {
                return
            }
            if ((stickers != null || drawerMode == DrawerMode.VOICE) &&
                (oldSelStart != newSelStart || oldSelEnd != newSelEnd)
            ) {
                expandIme(DrawerMode.KEYBOARD)
            }
            if (chat != null && (oldSelStart != newSelStart || oldSelEnd != newSelEnd)) dismissChat()
            if (workspace != null && (oldSelStart != newSelStart || oldSelEnd != newSelEnd)) dismissWriting()
            val hasComposition = SuzakuNativeBridge.nativeDisplayText().isNotEmpty()
            // Some editors remove the span immediately before asking Android
            // for a replacement connection. A lost span is still cancelled,
            // but an exact, same-caret restart can verify the spelling again.
            if (hasComposition && rotationDraft == null && queuedRotation == null &&
                candidatesStart == -1 && candidatesEnd == -1 &&
                oldSelStart == newSelStart && oldSelEnd == newSelEnd &&
                newSelStart == newSelEnd && newSelStart == composingStart + SuzakuNativeBridge.nativeDisplayText().length
            ) rememberRotation()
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
                dismissWriting(render = false)
                smart?.clear()
                SuzakuNativeBridge.nativeClearMarkedText()
                selectedHandwriteSeed = null
                currentInputConnection?.finishComposingText()
                if (closing && rotationDraft?.let(::canHoldPage) == true) {
                    holdRotationPage()
                } else if (::imePanel.isInitialized) {
                    refreshImeUi()
                }
            }
        }
        if (keyboardRows.bound && !keyboardRows.repeating) {
            refreshAutomaticShift()
        }
    }

    private fun bindViews(root: View) {
        holdingRotationPage = false
        dock = root as SuzakuKeyboardDock
        smart?.bind(dock)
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
        composePreview.setOnClickListener {
            if (it !== composePreview || !canUseCandidate(it)) return@setOnClickListener
            val surface = chatPanel
            if (surface != null) surface.setExpanded(!surface.expanded) else openWriting(it)
        }
        inputLanguage = root.findViewById(R.id.inputLanguage)
        inputLanguage.isHapticFeedbackEnabled = imeSettings.hapticFeedback
        inputLanguage.setOnClickListener { source ->
            if (canSwitchLanguage(source)) chooseLanguage(source, typingLanguages.previous)
        }
        inputLanguage.setOnLongClickListener { source ->
            if (canSwitchLanguage(source)) showLanguagePicker()
            true
        }
        candidateChips = SuzakuCandidateChips(dock, ::onCandidateClicked)
        val scroll = candidateStrip.parent as SuzakuCandidateScrollView
        candidateScroll = scroll
        scroll.onPage = { changePage(scroll, it) }
        keyboardDrawer = root.findViewById(R.id.keyboardDrawer)
        keyboardRows.bind(dock, imeSettings.hapticFeedback)
        toolKeyboard = root.findViewById(R.id.toolKeyboard)
        toolStickers = root.findViewById(R.id.toolStickers)
        toolVoice = root.findViewById(R.id.toolVoice)
        toolHandwrite = root.findViewById(R.id.toolHandwrite)
        toolClipboard = root.findViewById(R.id.toolClipboard)
        toolSettings = root.findViewById(R.id.toolSettings)
        toolCollapse = root.findViewById(R.id.toolCollapse)
        panelAnimator = SuzakuImePanelAnimator(imePanel, compactBubbleShell)
        lastCandidateRenderState = null
        lastDrawerRenderState = null
    }

    private fun ensureDrawer(mode: DrawerMode) {
        if (mode == DrawerMode.KEYBOARD) return
        if (drawers == null) {
            val root = dock.findViewById<ViewStub>(R.id.auxiliaryStub).inflate()
            drawers = SuzakuDrawerViews(root)
            aux.handwriteCandidateStrip.layoutTransition = buildStripTransition()
            configureHandwriteDrawer()
            configureClipboardDrawer()
        }
        if (mode == DrawerMode.STICKERS && stickers == null) configureStickers()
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
            DrawerMode.STICKERS -> clearStickers()
            // stopListening can leave a final result pending after isListening turns false.
            DrawerMode.VOICE -> {
                voiceRecognizer?.cancel()
                drawers?.voiceTranscriptInput?.apply {
                    text.clear()
                    setHint(R.string.voice_sample_hint)
                }
                voicePhase = SuzakuVoicePhase.IDLE
            }
            DrawerMode.HANDWRITE -> drawers?.handwriteCanvas?.cancelPendingStroke()
            else -> Unit
        }
    }

    private fun tap(view: View) = SuzakuTouchFeedback.tap(view, imeSettings.hapticFeedback)

    private fun inLocalPractice() = imePanelExpanded && drawerMode == DrawerMode.KEYBOARD &&
        !editorPolicy.secureInput && currentInputEditorInfo?.let {
            it.packageName == packageName && it.fieldId == R.id.practiceField &&
                it.imeOptions.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0
        } == true

    private fun canOpenChat() = nativeActive && editorPolicy.suggestionsEnabled &&
        !editorPolicy.secureInput && currentInputEditorInfo?.let {
            it.imeOptions.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) == 0
        } == true

    private fun ownsChat(owner: SuzakuChat) = chat === owner && canOpenChat() && imePanelExpanded &&
        editor.owns(chatField, chatConnection)

    private fun clearDrawerDrafts() {
        cancelDrawerInput()
        selectedHandwriteSeed = null
        drawers?.let {
            it.voiceTranscriptInput.setText("")
            it.handwriteCanvas.clearCanvas()
            it.handwriteCandidateStrip.removeAllViews()
            it.handwriteStatus.setText(R.string.handwrite_status_idle)
            clearClipboardPreview()
        }
        lastDrawerRenderState = null
        drawerMode = DrawerMode.KEYBOARD
        dock.setToolsVisible(false)
    }

    private fun retireTypingSurface() {
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        cancelCandidatePresses()
        clearDrawerDrafts()
        // A queued click from an old target cannot become a press in the
        // newly bound editor, even if the keys and candidate labels match.
        candidateStrip.removeAllViews()
        lastCandidateRenderState = null
        keyboardRows.clear()
    }

    private fun canWrite() = canOpenChat() && !editorPolicy.editorCompletionsEnabled &&
        chat == null && drawerMode == DrawerMode.KEYBOARD && imePanelExpanded

    private fun ownsWriting(panel: WritingPanel) = workspace === panel && canWrite() && isInputViewShown &&
        editor.owns(panel.draft.field, panel.connection) && currentInputEditorInfo?.inputType == editorPolicy.inputType

    private fun openWriting(source: View) {
        val connection = currentInputConnection ?: return
        if (!canWrite() || workspace != null || !isInputViewShown) return
        closeFan()
        closeLanguagePicker()
        val original = readImeRenderSnapshot()
        // A predicted next word is already in the app. Never import it or
        // ask the connection for the contents of the surrounding paragraph.
        val seed = if (nextWord == null) original.displayText else ""
        val field = editor.generation
        val draft = parked?.takeIf { it.field == field } ?: WritingDraft(field, languages, imeSettings.numberRow, seed,
            smart?.canCarry(field, connection, seed) == true)
        parked = null
        shortPreview = smart?.bookmark()
        tap(source)
        mountWriting(draft, connection, original)
        smart?.resume(longPreview, connection, draft.seed)
        longPreview = null
    }

    private fun rebindWriting(old: WritingPanel) {
        if (workspace != null || !isInputViewShown || !canWrite() ||
            currentInputConnection !== old.connection || readImeRenderSnapshot() != old.original) return
        old.draft.rebind(editor.generation)
        mountWriting(old.draft, old.connection, old.original)
    }

    private fun restoreWriting(saved: WritingHandoff) {
        val connection = currentInputConnection ?: return
        if (workspace != null || !isInputViewShown || !canWrite()) return
        val current = readImeRenderSnapshot()
        // A nonempty app spelling returns only after restoreRotation has
        // verified its actual suffix and marked the original range again.
        if (current.displayText != saved.spelling) return
        saved.draft.rebind(editor.generation)
        if (saved.open) mountWriting(saved.draft, connection, current) else parked = saved.draft
    }

    private fun mountWriting(draft: WritingDraft, connection: InputConnection, original: SuzakuImeRenderSnapshot) {
        typingHeight = dock.height
        retireTypingSurface()
        lateinit var panel: WritingPanel
        panel = WritingPanel(dock, draft, connection, original,
            nextWord == null && draft.replacesOtherSpelling(original.displayText), { ownsWriting(panel) },
            { smart?.writingGrant }, ::tap, ::refreshImeUi, { parkWriting(panel) }, { insertWriting(panel) })
        workspace = panel
        keyboardRows.render(keyboardState.rows())
        refreshImeUi()
    }

    private fun clearParked() {
        parked = null
        longPreview = null
        shortPreview = null
    }

    private fun parkWriting(panel: WritingPanel) {
        if (!ownsWriting(panel)) return
        val quick = shortPreview
        val mark = smart?.bookmark()
        // A requested answer is worth keeping even before the user adopts
        // anything. Never carry timers or a pending call to another surface.
        if (panel.draft.canInsert && (panel.draft.dirty || mark?.preview?.labels != null)) {
            parked = panel.draft
            longPreview = mark
        }
        dismissWriting()
        smart?.resume(quick, panel.connection)
    }

    private fun dismissWriting(render: Boolean = true) {
        val panel = workspace ?: return
        closeLanguagePicker()
        closeFan()
        workspace = null
        shortPreview = null
        smart?.clear()
        panel.close()
        retireTypingSurface()
        keyboardRows.render(keyboardState.rows())
        if (render) refreshImeUi()
    }

    private fun insertWriting(panel: WritingPanel) {
        if (!ownsWriting(panel) || !panel.draft.canInsert || readImeRenderSnapshot() != panel.original) return
        forgetRotation()
        val written = panel.connection.commitText(panel.draft.text, 1)
        if (!ownsWriting(panel)) return
        if (!written) {
            Toast.makeText(this, R.string.writing_refused, Toast.LENGTH_SHORT).show()
            return
        }
        dismissWriting(render = false)
        nextWord = null
        choiceUpdates.clear()
        composingStart = -1
        SuzakuNativeBridge.nativeClearMarkedText()
        refreshAutomaticShift()
        refreshImeUi()
    }

    private fun writingKey(panel: WritingPanel, key: SuzakuSoftKey) {
        if (!ownsWriting(panel)) return
        val draft = panel.draft
        when (val effect = draft.keyboard.press(key)) {
            is SuzakuKeyboardEffect.Insert -> draft.type(effect.text)
            is SuzakuKeyboardEffect.CommitLiteral -> draft.type(effect.text)
            SuzakuKeyboardEffect.Space -> draft.type(" ")
            SuzakuKeyboardEffect.Backspace -> draft.backspace()
            SuzakuKeyboardEffect.Enter ->
                draft.finishSegment(editorPolicy.inputType and InputType.TYPE_TEXT_FLAG_MULTI_LINE != 0)
            SuzakuKeyboardEffect.SwitchInputMethod -> return switchInputMethod()
            SuzakuKeyboardEffect.KeysChanged -> Unit
        }
        keyboardRows.render(keyboardState.rows())
        refreshAfterEdit()
    }

    private fun openChat() {
        val connection = currentInputConnection ?: return
        if (!canOpenChat() || !imePanelExpanded || chat != null || workspace != null) return
        val owner = SuzakuChat(languages, imeSettings.numberRow, readPreferences = settingsStore::snapshot)
        retireTypingSurface()
        chatField = editor.generation
        chatConnection = connection
        chatSource = readImeRenderSnapshot()
        chatPreview = smart?.bookmark()
        chat = owner
        typingHeight = dock.height
        val surface = SuzakuChatPanel(
            dock, owner, hasDraft() && nextWord == null, { ownsChat(owner) }, ::tap, ::refreshImeUi,
            submit = { sendChat(owner) },
            listen = { speakToAssistant(owner) },
            applyPlan = { applyChat(owner, it) },
            expand = { expanded ->
                if (chat === owner) {
                    imePanel.findViewById<View>(R.id.drawerContainer).visibility =
                        if (expanded) View.GONE else View.VISIBLE
                }
            },
        )
        chatPanel = surface
        dock.mountAssistant(surface.root)
        keyboardRows.render(keyboardState.rows())
        if (BuildConfig.ASSISTANT_ONLINE) {
            owner.checking = true
            AssistantRequests.configured(applicationContext) { grant, typing ->
                if (ownsChat(owner)) {
                    owner.grant = grant
                    owner.typing = typing
                    owner.checking = false
                    surface.render()
                }
            }
        }
        refreshImeUi()
    }

    private fun speakToAssistant(owner: SuzakuChat) {
        if (!ownsChat(owner) || !isInputViewShown || owner.dictation != null) return
        closeLanguagePicker()
        closeFan()
        if (drawerMode != DrawerMode.KEYBOARD) expandIme(DrawerMode.KEYBOARD)
        dock.setToolsVisible(false)
        cancelCandidatePresses()
        cancelKeyPresses()
        owner.speakOnce(this,
            active = { ownsChat(owner) && isInputViewShown && drawerMode == DrawerMode.KEYBOARD },
            submit = { sendChat(owner) },
            update = { if (owner.dictation == null) refreshImeUi() else chatPanel?.render() },
        )
    }

    private fun sendChat(owner: SuzakuChat) {
        if (!ownsChat(owner)) return
        owner.send { grant, messages ->
            AssistantRequests.send(applicationContext, grant, messages) { id, result ->
                if (ownsChat(owner) && owner.receive(id, result)) refreshImeUi()
            }
        }
        refreshImeUi()
    }

    // Only an explicit return to the same draft can restore a completed
    // answer. Lifecycle dismissal, other editors and edits drop this mark.
    private fun returnFromChat() {
        val mark = chatPreview
        val connection = chatConnection
        dismissChat()
        if (connection != null) smart?.resume(mark, connection)
    }

    private fun dismissChat(render: Boolean = true) {
        val owner = chat ?: return
        owner.clear()
        retireTypingSurface()
        chat = null
        chatSource = null
        chatPreview = null
        chatConnection = null
        chatPanel?.root?.let { dock.unmountAssistant(it) }
        chatPanel = null
        imePanel.findViewById<View>(R.id.drawerContainer).visibility = View.VISIBLE
        keyboardRows.render(keyboardState.rows())
        if (render) refreshImeUi()
    }

    private fun applyChat(owner: SuzakuChat, plan: ChatPlan) {
        if (!ownsChat(owner) || !isInputViewShown || owner.plan !== plan || owner.pending != 0L ||
            owner.dictation != null) return
        val original = chatSource ?: return
        if (original != readImeRenderSnapshot()) {
            dismissChat()
            return
        }
        // An accepted English word may leave a continuation in the engine.
        // It is already committed and is never a new editable draft.
        val seed = if (nextWord == null) original.displayText else ""
        val valid = when (plan) {
            is KeyboardChange -> owner.preferences == settingsStore.snapshot() &&
                plan.preview(owner.preferences) != owner.preferences
            is ChatPlan.Tune -> owner.tuning(plan)?.let { it != owner.typing?.let(ByokProfile::from) } == true
            is ChatPlan.Page -> original.page + plan.delta in 0 until original.pages
            is ChatPlan.Append -> seed.length + plan.text.length <= 4096
            ChatPlan.Clear -> seed.isNotEmpty()
            else -> true
        }
        if (!valid) {
            owner.rejectPlan()
            refreshImeUi()
            return
        }
        val field = chatField
        val connection = chatConnection
        val typing = owner.typing
        val sender = owner.grant
        val mark = chatPreview.takeIf { plan is KeyboardChange }
        dismissChat(render = false)
        if (!editor.owns(field, connection) || !canOpenChat()) return
        val applied = when (plan) {
            is KeyboardChange -> applyKeyboardChange(owner.preferences, plan)
            is ChatPlan.Tune -> typing != null && smart?.applyLevel(typing, plan.level, sender) == true
            is ChatPlan.Language -> {
                if (language != plan.language) setLanguage(languages.select(plan.language))
                language == plan.language
            }
            is ChatPlan.Page -> SuzakuNativeBridge.nativePageCandidates(plan.delta)
            is ChatPlan.Replace -> replaceDraft(plan.text)
            is ChatPlan.Append -> replaceDraft(seed + plan.text)
            ChatPlan.Clear -> replaceDraft("")
        }
        if (editor.owns(field, connection)) {
            refreshImeUi()
            if (connection != null) smart?.resume(mark, connection)
            when {
                !applied -> Toast.makeText(this, R.string.assistant_failed, Toast.LENGTH_SHORT).show()
                plan is KeyboardChange -> Toast.makeText(this, R.string.keyboard_change_saved, Toast.LENGTH_SHORT).show()
            }
        }
    }

    private fun applyKeyboardChange(original: KeyboardPreferences, plan: KeyboardChange): Boolean {
        if (!settingsStore.applyReviewed(original, plan)) return false
        // Repaint only what changed. The launcher reads the same settings
        // on the next visit. No input is committed or forwarded to it.
        val next = plan.preview(original)
        if (next.hand != hand) {
            hand = next.hand
            dock.dock(hand)
        }
        if (next.settings != imeSettings) renderImeSettings(next.settings)
        if (next.appearance != original.appearance) updateSkin()
        return true
    }

    private fun chatKey(owner: SuzakuChat, key: SuzakuSoftKey) {
        if (!ownsChat(owner)) return
        when (val effect = owner.keyboard.press(key)) {
            is SuzakuKeyboardEffect.Insert -> owner.type(effect.text)
            is SuzakuKeyboardEffect.CommitLiteral -> owner.type(effect.text)
            SuzakuKeyboardEffect.Backspace -> owner.backspace()
            SuzakuKeyboardEffect.Space -> owner.type(" ")
            SuzakuKeyboardEffect.Enter -> owner.finishSegment()
            SuzakuKeyboardEffect.SwitchInputMethod -> return switchInputMethod()
            SuzakuKeyboardEffect.KeysChanged -> Unit
        }
        keyboardRows.render(keyboardState.rows())
        refreshAfterEdit()
    }

    // Navigation only. A launch never carries a draft, model, proposal
    // or grant. The receiving activity reads its own preferences.
    private fun openPanel(action: String? = null) {
        val intent = if (action == ModelCredentialActivity.SET_UP_TYPING) {
            Intent(this, ModelCredentialActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        } else {
            Intent(this, SuzakuPanelActivity::class.java).addFlags(
                Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT or Intent.FLAG_ACTIVITY_SINGLE_TOP,
            )
        }
        intent.action = action
        try {
            startActivity(intent)
        } catch (_: ActivityNotFoundException) {
            Toast.makeText(this, R.string.keyboard_panel_failed, Toast.LENGTH_SHORT).show()
        } catch (_: SecurityException) {
            Toast.makeText(this, R.string.keyboard_panel_failed, Toast.LENGTH_SHORT).show()
        }
    }

    private fun configureToolButtons() {
        fun tool(button: ImageButton, action: () -> Unit) {
            styleToolButton(button)
            button.setOnClickListener {
                closeLanguagePicker()
                closeFan()
                tap(it)
                action()
            }
        }
        dock.findViewById<Button>(R.id.toolPanel).setOnClickListener { source ->
            if (source !== dock.findViewById<View>(R.id.toolPanel) || !source.isShown ||
                !isInputViewShown || !imePanelExpanded) return@setOnClickListener
            tap(source)
            closeLanguagePicker()
            closeFan()
            openPanel()
        }
        dock.findViewById<Button>(R.id.toolAssistant).setOnClickListener { source ->
            if (source !== dock.findViewById<View>(R.id.toolAssistant) || !source.isShown) return@setOnClickListener
            tap(source)
            closeFan()
            if (chat == null) openChat() else returnFromChat()
        }
        val more = dock.findViewById<ImageButton>(R.id.toolMore)
        tool(more) {
            if (drawerMode != DrawerMode.KEYBOARD) expandIme(DrawerMode.KEYBOARD)
            else dock.setToolsVisible(!more.isSelected)
        }
        tool(toolKeyboard) { expandIme(DrawerMode.KEYBOARD) }
        tool(toolStickers) {
            if (toolStickers.isShown && editorPolicy.compositionEnabled && !editorPolicy.secureInput) {
                expandIme(DrawerMode.STICKERS)
            }
        }
        val mic = toolVoice
        mic.filterTouchesWhenObscured = true
        tool(mic) {
            if (mic === toolVoice && mic.isShown && !editorPolicy.secureInput &&
                isInputViewShown && imePanelExpanded) {
                expandIme(DrawerMode.VOICE)
                // Only the actual mic gesture starts listening. Rebuilding a
                // drawer, returning from permission setup or changing fields
                // never retries an utterance.
                if (canOpenChat() && voiceReady()) listenOrStop()
            }
        }
        tool(toolHandwrite) { expandIme(DrawerMode.HANDWRITE) }
        tool(toolClipboard) { expandIme(DrawerMode.CLIPBOARD) }
        val settings = toolSettings
        tool(settings) {
            if (settings === toolSettings && settings.isShown && isInputViewShown && imePanelExpanded && chat == null) {
                openPanel(Intent.ACTION_APPLICATION_PREFERENCES)
            }
        }
        tool(toolCollapse) { collapseIme() }
        val owner = dock
        compactBubbleButton.setOnTouchListener(SuzakuBubbleDrag(
            compactBubbleButton,
            { owner.foldedPosition ?: initialPosition() },
            { owner.foldedBounds },
            { if (owner === dock && !imePanelExpanded) owner.foldedPosition = it },
            { if (owner === dock && !imePanelExpanded) settingsStore.bubblePosition = it },
        ))
        compactBubbleButton.setOnClickListener {
            if (owner !== dock || !it.isShown || imePanelExpanded) return@setOnClickListener
            tap(it)
            expandIme(drawerMode)
        }
    }

    private fun clearStickers() {
        stickers?.clear()
        stickers = null
    }

    private fun configureStickers() {
        val owner = aux
        val field = editor.generation
        val connection = currentInputConnection ?: return
        val assistant = chat
        lateinit var panel: StickerPanel
        fun active() = stickers === panel && ownsDrawer(owner, DrawerMode.STICKERS) &&
            isInputViewShown && editor.owns(field, connection) &&
            assistant === chat && (assistant == null || ownsChat(assistant))
        fun canSendImage() = active() && assistant == null && canOpenChat() &&
            (!hasDraft() || nextWord != null) && SuzakuSticker.supported(currentInputEditorInfo)
        fun exit() {
            if (active()) expandIme(DrawerMode.KEYBOARD)
        }
        panel = StickerPanel(
            owner.stickerDrawer, dock.geometry.drawerHeight, ::active, ::canSendImage, ::tap,
            text = { value ->
                if (active()) {
                    val applied = when {
                        assistant != null -> assistant.type(value) && assistant.finishSegment()
                        nextWord == null && hasDraft() -> {
                            val original = SuzakuNativeBridge.nativeDisplayText()
                            replaceDraft(original + value)
                        }
                        else -> {
                            discardNextWord()
                            connection.commitText(value, 1)
                        }
                    }
                    if (applied) exit() else refreshImeUi()
                }
            },
            picture = { item ->
                val sent = canSendImage() && item.insert(connection, captions.getString(item.label))
                if (sent && active()) {
                    discardNextWord()
                    exit()
                }
                sent
            },
            exit = ::exit,
        )
        stickers = panel
        panel.open()
    }

    private fun voiceReady() = canUseMicrophone() || previewSpeech() != null

    private fun listenOrStop() {
        val recognizer = voiceRecognizer ?: return
        if (!ownsDrawer(aux, DrawerMode.VOICE) || !canOpenChat() || !isInputViewShown) return
        if (recognizer.isListening) recognizer.stop() else recognizer.start(typingLanguage)
    }

    private fun configureVoiceDrawer() {
        val owner = aux
        // Other tools can scroll the entire drawer. Keep the voice actions at
        // the same height from Listen through review, even on a short phone.
        owner.voiceDrawer.layoutParams.height = owner.root.layoutParams.height
        listOf(owner.voiceListenButton, owner.voiceUseTranscriptButton, owner.voiceClearButton)
            .forEach(::styleDrawerAction)
        owner.voiceUseTranscriptButton.apply {
            setBackgroundResource(R.drawable.assistant_button)
            setTextColor(context.skinColor(R.attr.skinOnAccent))
            filterTouchesWhenObscured = true
        }
        val recognizer = SuzakuVoiceRecognizer(this) { event ->
            if (ownsDrawer(owner, DrawerMode.VOICE)) {
                voicePhase = event.phase
                val input = owner.voiceTranscriptInput
                if (event.phase == SuzakuVoicePhase.STARTING) input.text.clear()
                if (event.phase == SuzakuVoicePhase.READY) {
                    input.setText(event.transcript)
                    input.setSelection(event.transcript.length)
                }
                if (event.phase == SuzakuVoicePhase.HEARING && event.transcript.isNotEmpty()) {
                    input.hint = event.transcript
                } else if (voiceRecognizer?.active != true) {
                    input.setHint(R.string.voice_sample_hint)
                }
                if (event.error != null) owner.voiceStatus.setText(event.error)
                syncVoiceStatusFromPhase()
                updateVoiceListenButton()
                refreshVoiceLevelMeter()
            }
        }

        voiceRecognizer = recognizer
        owner.voiceTranscriptInput.onInput {
            if (ownsDrawer(owner, DrawerMode.VOICE)) updateVoiceActions()
        }
        aux.voiceListenButton.filterTouchesWhenObscured = true
        aux.voiceListenButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.VOICE) || !isInputViewShown || !it.isShown) return@setOnClickListener
            if (canOpenChat() && !recognizer.active && !voiceReady()) {
                openPanel(VoiceSetup.ACTION)
            } else listenOrStop()
        }
        owner.voiceUseTranscriptButton.setOnClickListener {
            if (it.isShown && it.isEnabled && !recognizer.active) insertDictation(owner)
        }
        owner.voiceClearButton.setOnClickListener {
            if (ownsDrawer(owner, DrawerMode.VOICE) && it.isShown) expandIme(DrawerMode.KEYBOARD)
        }
        syncVoiceStatusFromPhase()
        updateVoiceListenButton()
        refreshVoiceLevelMeter()
    }

    private fun voicePrefix(): String =
        if (chat == null && nextWord == null && nativeActive && editorPolicy.compositionEnabled)
            SuzakuNativeBridge.nativeDisplayText() else ""

    private fun insertDictation(owner: SuzakuDrawerViews) {
        if (!ownsDrawer(owner, DrawerMode.VOICE) || !isInputViewShown || !canOpenChat()) return
        val transcript = owner.voiceTranscriptInput.text.toString().trim()
        if (transcript.isEmpty()) return
        val field = editor.generation
        val connection = currentInputConnection ?: return
        val assistant = chat
        if (assistant != null) {
            if (!ownsChat(assistant)) return
            if (!assistant.type(transcript) || !assistant.finishSegment()) {
                refreshImeUi()
                return
            }
        } else {
            // A commit replaces the composing span. Preserve its literal spelling
            // in the same write, without accepting a candidate or pressing Enter.
            // A next-word suggestion belongs to text already committed.
            val text = voicePrefix() + transcript
            forgetRotation()
            val written = connection.commitText(text, 1)
            if (!editor.owns(field, connection) || !ownsDrawer(owner, DrawerMode.VOICE) || chat != null) return
            if (!written) {
                owner.voiceStatus.setText(R.string.voice_insert_failed)
                return
            }
            nextWord = null
            finishSmartDraft()
        }
        expandIme(DrawerMode.KEYBOARD)
    }

    private fun configureHandwriteDrawer() {
        val owner = aux
        styleDrawerAction(owner.handwriteApplyButton)
        styleDrawerAction(owner.handwriteClearButton)
        owner.handwriteCanvas.layoutParams.height = dp((dock.geometry.drawerHeight - 69).coerceIn(68, 242))
        aux.handwriteCanvas.onStrokeStarted = {
            if (ownsDrawer(owner, DrawerMode.HANDWRITE)) {
                owner.handwriteStatus.text = captions.getString(R.string.handwrite_status_writing)
            }
        }
        aux.handwriteCanvas.onStrokeCancelled = {
            owner.handwriteStatus.text = selectedHandwriteSeed?.let {
                captions.getString(R.string.handwrite_status_ready, it)
            } ?: captions.getString(R.string.handwrite_status_idle)
        }
        aux.handwriteCanvas.onStrokeFinished = secureStroke@ { strokes ->
            if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return@secureStroke
            owner.handwriteStatus.text = captions.getString(R.string.handwrite_status_recognizing)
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
                val ownerChat = chat
                if (ownerChat != null) {
                    if (ownsChat(ownerChat) && ownerChat.type(seed)) {
                        ownerChat.finishSegment()
                        expandIme(DrawerMode.KEYBOARD)
                    } else refreshImeUi()
                    return@setOnClickListener
                }
                if (!applyHandwriteSeed(seed, auto = false, totalSeeds = owner.handwriteCandidateStrip.childCount)) {
                    return@setOnClickListener
                }
                if (editorPolicy.compositionEnabled) {
                    if (!commitSelected(force = true)) return@setOnClickListener
                } else {
                    val connection = currentInputConnection ?: return@setOnClickListener
                    if (!connection.commitText(seed, 1) || !editor.owns(field, connection)) return@setOnClickListener
                    selectedHandwriteSeed = null
                }
                owner.handwriteStatus.text = captions.getString(R.string.handwrite_status_committed)
                refreshImeUi()
            }
        }
        aux.handwriteClearButton.setOnClickListener {
            if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return@setOnClickListener
            aux.handwriteCanvas.clearCanvas()
            selectedHandwriteSeed = null
            aux.handwriteCandidateStrip.removeAllViews()
            aux.handwriteStatus.text = captions.getString(R.string.handwrite_status_idle)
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

    private fun renderImeSettings(updated: SuzakuImeSettings) {
        val previous = imeSettings
        imeSettings = updated
        if (previous.hapticFeedback != updated.hapticFeedback) syncKeyHaptics()
        val numberRowChanged = keyboardState.setNumberRowEnabled(updated.numberRow)

        if (numberRowChanged) {
            keyboardRows.render(keyboardState.rows())
        }
        if (previous.autoCapitalization != updated.autoCapitalization) {
            if (updated.autoCapitalization) {
                refreshAutomaticShift()
            } else if (keyboardState.applyAutomaticShift(false)) {
                keyboardRows.render(keyboardState.rows())
            }
        }
    }

    private fun syncKeyHaptics() {
        inputLanguage.isHapticFeedbackEnabled = imeSettings.hapticFeedback
        keyboardRows.updateHaptics(imeSettings.hapticFeedback)
    }

    private fun closeKeyPopups() {
        closeLanguagePicker()
        closeFan()
    }

    private fun cancelKeyPresses(updateAutomaticShift: Boolean = true) {
        closeKeyPopups()
        keyboardRows.cancelPresses(updateAutomaticShift)
    }

    private fun handleSoftKeyPress(key: SuzakuSoftKey) {
        forgetRotation()
        closeLanguagePicker()
        closeFan()
        workspace?.let { return writingKey(it, key) }
        chat?.let { return chatKey(it, key) }
        var textChanged = false
        when (val effect = keyboardState.press(key)) {
            is SuzakuKeyboardEffect.Insert -> {
                appendCharacter(effect.text)
                textChanged = true
                if (effect.keysChanged) {
                    keyboardRows.render(keyboardState.rows())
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
            SuzakuKeyboardEffect.KeysChanged -> keyboardRows.render(keyboardState.rows())
        }
        if (textChanged) {
            refreshAfterEdit()
            refreshAutomaticShift()
        }
    }

    private fun switchInputMethod() {
        cancelKeyPresses()
        cancelCandidatePresses()
        // onWindowHidden/onFinishInput own teardown. A declined handoff must
        // not erase the assistant message or commit the current suggestion.
        SuzakuImeHandoff.previous(this)
    }

    private fun handleEnter() {
        // Finishing a draft must never double as pressing Send or Next.
        if (hasDraft()) {
            val first = keyboardRows.enterChoice()
            if (first != null) useSmartChoice(dock, first, first.labels.first())
            else commitSelected(force = true)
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
        // English stays literal. If a language switch preserved some spelling,
        // keep editing that same composing span until it is accepted or cleared.
        if (!editorPolicy.compositionEnabled ||
            (editorPolicy.conversionOnly && language == SuzakuInputLanguage.ENGLISH && !hasDraft())
        ) {
            currentInputConnection?.commitText(key, 1)
            return
        }
        val current = SuzakuNativeBridge.nativeDisplayText()
        replaceDraft(current + key, typing = true, typedBefore = current)
    }

    private fun deleteLastCharacter() {
        workspace?.let {
            if (ownsWriting(it)) it.draft.backspace()
            return
        }
        chat?.let {
            if (ownsChat(it)) it.backspace()
            return
        }
        if (!editorPolicy.compositionEnabled) {
            currentInputConnection?.deleteSurroundingTextInCodePoints(1, 0)
            return
        }
        val current = SuzakuNativeBridge.nativeDisplayText()
        if (current.isEmpty()) {
            discardNextWord()
            currentInputConnection?.deleteSurroundingTextInCodePoints(1, 0)
            return
        }

        replaceDraft(dropLastTextElement(current), typedBefore = current)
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
    private fun replaceDraft(text: String, typing: Boolean = false, typedBefore: String? = null): Boolean {
        if (chat != null || workspace != null) return false
        forgetRotation()
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.compositionEnabled) return false
        if (text.isEmpty() || typedBefore == null) smart?.clear()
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
        if (written) {
            val accepted = SuzakuNativeBridge.nativeReplaceMarkedText(text)
            if (accepted && typedBefore != null) {
                smart?.edit(field, connection, language.code, typedBefore, text, typing)
            } else smart?.clear()
            return accepted
        }
        smart?.clear()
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
        if (chat != null) return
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
            statusText = captions.getString(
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
        statusText: String = captions.getString(R.string.clipboard_privacy_note),
    ) {
        if (drawers == null) {
            return
        }
        aux.clipboardPreview.text = when (snapshot.availability) {
            SuzakuClipboardAvailability.BLOCKED -> captions.getString(R.string.clipboard_secure)
            SuzakuClipboardAvailability.EMPTY -> captions.getString(R.string.clipboard_empty)
            SuzakuClipboardAvailability.SENSITIVE -> captions.getString(R.string.clipboard_sensitive)
            SuzakuClipboardAvailability.READY -> snapshot.preview
                ?: captions.getString(R.string.clipboard_whitespace)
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
        if (keyboardRows.bound) {
            keyboardRows.render(keyboardState.rows())
        }
    }

    private fun useAutomaticShift(): Boolean =
        imeSettings.autoCapitalization && !editorPolicy.secureInput &&
            (!editorPolicy.compositionEnabled || language == SuzakuInputLanguage.ENGLISH)

    // Avoid a round trip to the editor when it has requested no capitalization.
    private fun cursorCapitalization(): Boolean? {
        val flags = editorPolicy.capitalizationFlags
        if (flags == 0) return false
        val mode = currentInputConnection?.getCursorCapsMode(editorPolicy.inputType) ?: return null
        return mode.and(flags) != 0
    }

    private fun refreshAutomaticShift() {
        if (chat != null || workspace != null || !useAutomaticShift()) {
            return
        }
        val capitalize = cursorCapitalization() ?: return
        if (keyboardState.applyAutomaticShift(capitalize) && keyboardRows.bound) {
            keyboardRows.render(keyboardState.rows())
        }
    }

    // Apply every edit to the editor and engine immediately. If the previous
    // strip still awaits layout, bind the latest rows once on the next loop
    // turn. Never delay the first draft, extend the wait or queue text.
    private fun refreshAfterEdit() {
        closeFan()
        if (editRenderPending) return
        if (nativeActive && lastCandidateRenderState?.mode == CandidateRenderMode.NATIVE &&
            candidateStrip.isShown && candidateStrip.isLayoutRequested && dock.isAttachedToWindow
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
        val owner = chat
        val panel = workspace
        if (holdingRotationPage && queuedRotation != null && panel == null && owner == null) return
        holdingRotationPage = false
        // The AI lane needs the live spelling, not a JNI array of hidden
        // local labels. Read the full page only when it can be presented.
        val snapshot = when {
            !nativeActive -> SuzakuImeRenderSnapshot.EMPTY
            panel != null -> panel.draft.snapshot
            owner != null -> owner.snapshot
            smart?.usesModel == true -> null
            else -> readImeRenderSnapshot()
        }
        val spelling = snapshot?.displayText ?: SuzakuNativeBridge.nativeDisplayText()
        dock.showAssistant(canOpenChat() && panel == null, owner != null)
        panel?.draft?.let { draft ->
            if (draft.fullFor != null && draft.fullFor != SmartRequests.version) draft.selectScope(null)
        }
        smart?.show(
            imePanelExpanded && owner == null && drawerMode == DrawerMode.KEYBOARD && canOpenChat(),
            owner,
            (panel?.draft?.text ?: spelling).isNotEmpty(), panel?.draft, panel?.connection,
            practice = inLocalPractice(),
        )
        panel?.render()
        chatPanel?.render()
        val preview = when {
            owner != null -> owner.text.ifEmpty { captions.getString(R.string.assistant_compose) }
            editorPolicy.secureInput -> captions.getString(R.string.secure_input_placeholder)
            !editorPolicy.compositionEnabled -> captions.getString(R.string.direct_input_placeholder)
            spelling.isEmpty() && editorPolicy.conversionOnly && language == SuzakuInputLanguage.ENGLISH ->
                captions.getString(R.string.english_literal_placeholder)
            spelling.isEmpty() && canOpenChat() -> ""
            spelling.isEmpty() -> captions.getString(R.string.compose_placeholder)
            else -> spelling
        }
        val offer = panel == null && canWrite()
        val entry = offer && preview.isEmpty()
        val shortcut = if (parked == null) R.string.writing_title else R.string.writing_saved
        setTextIfChanged(composePreview, if (entry) captions.getString(shortcut) else preview)
        composePreview.isClickable = owner != null || offer
        composePreview.isActivated = offer && parked != null
        val alignment = if (entry) Gravity.CENTER else Gravity.CENTER_VERTICAL or Gravity.START
        if (composePreview.gravity != alignment) composePreview.gravity = alignment
        val title = when {
            offer && parked != null -> captions.getString(R.string.writing_resume)
            entry -> captions.getString(R.string.writing_open)
            else -> null
        }
        if (title != composePreview.contentDescription) composePreview.contentDescription = title
        setVisibilityIfChanged(inputLanguage, if (editorPolicy.compositionEnabled) View.VISIBLE else View.GONE)
        setTextIfChanged(inputLanguage, typingLanguage.label)
        inputLanguage.contentDescription = captions.getString(R.string.switch_language, typingLanguage.label, typingLanguages.previous.label)
        // Keep Back under the same thumb when the first assistant suggestion
        // appears, and when the last one is erased.
        dock.showCandidateBar(owner == null || drawerMode == DrawerMode.KEYBOARD)
        val hasActivity = if (smart?.usesModel == true) {
            if (lastCandidateRenderState != null) {
                if (fan?.target is CandidateRenderState) closeFan()
                cancelCandidatePresses()
                candidateStrip.removeAllViews()
                pager.visibility = View.GONE
                lastCandidateRenderState = null
            }
            spelling.isNotEmpty()
        } else {
            // show() may have just changed sources, e.g. on entering a
            // local-only field. Bind the real current page in the same turn.
            val candidates = CandidateRenderState.present(
                snapshot ?: readImeRenderSnapshot(), editor.generation, typingLanguage.code,
                secure = editorPolicy.secureInput,
                compositionEnabled = editorPolicy.compositionEnabled,
                editorLabels = if (editorPolicy.editorCompletionsEnabled) {
                    editorCompletions.map(::editorCompletionLabel)
                } else null,
            )
            refreshCandidateStrip(candidates)
            candidates.hasActivity
        }
        setVisibilityIfChanged(compactBubbleDot, if (hasActivity) View.VISIBLE else View.GONE)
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

    private fun closeFan() {
        val old = fan ?: return
        fan = null
        old.close()
        if (old.target is SmartChoices) smart?.reviewing(null)
        imePanel.removeView(old.root)
        workspace?.review(false)
        chatPanel?.root?.visibility = View.VISIBLE
        imePanel.findViewById<View>(R.id.drawerContainer).visibility =
            if (chatPanel?.expanded == true) View.GONE else View.VISIBLE
    }

    private fun handlesBack() = smart?.starting == true || languagePicker != null ||
        fan != null || chat != null || stickers != null || workspace != null

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode != KeyEvent.KEYCODE_BACK || !handlesBack()) return super.onKeyDown(keyCode, event)
        if (event.repeatCount == 0) event.startTracking()
        return true
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode != KeyEvent.KEYCODE_BACK || !handlesBack()) return super.onKeyUp(keyCode, event)
        if (!event.isCanceled) when {
            smart?.starting == true -> smart?.dismissApproval()
            languagePicker != null -> closeLanguagePicker()
            fan != null -> fan?.back()
            workspace != null -> workspace?.back()
            stickers != null -> stickers?.back()
            chat?.dictation != null -> {
                chat?.stopDictation()
                refreshImeUi()
            }
            chatPanel?.expanded == true -> chatPanel?.setExpanded(false)
            else -> returnFromChat()
        }
        return true
    }

    private fun showFan(source: View, page: CandidateRenderState, item: CandidateItem) {
        val connection = currentInputConnection ?: return
        if (!canUseCandidate(source) || !nativeActive || !editorPolicy.compositionEnabled ||
            page !== lastCandidateRenderState || page.field != editor.generation ||
            page.language != typingLanguage.code || !page.matches(workspace?.draft?.snapshot ?: chat?.snapshot ?: readImeRenderSnapshot())
        ) return
        openFan(source, page, item, { page === lastCandidateRenderState && editor.owns(page.field, connection) }) { root, slot ->
            page.choose(slot)?.let { dispatchCandidate(root, it) }
        }
    }

    private fun ownsSmart(draft: SmartDraft, connection: InputConnection): Boolean {
        workspace?.let { return it.connection === connection && ownsWriting(it) && it.draft.seed === draft }
        return editor.owns(draft.field, connection) && isInputViewShown && imePanelExpanded &&
            chat == null && nextWord == null && canOpenChat() && drawerMode == DrawerMode.KEYBOARD &&
            currentInputEditorInfo?.inputType == editorPolicy.inputType && language.code == draft.language &&
            SuzakuNativeBridge.nativeDisplayText() == draft.spelling
    }

    private fun chooseSmart(source: View, choices: SmartChoices, slot: Int) {
        val text = choices.labels.getOrNull(slot) ?: return
        if (useSmartChoice(source, choices, text)) tap(source)
    }

    private fun reviewSmart(source: View, choices: SmartChoices, slot: Int) {
        if (!canUseCandidate(source)) return
        val rounds = smart?.rounds(choices, slot) ?: return
        openFan(source, choices, choices.item, { smart?.accepts(choices) == true }, rounds) { root, slot ->
            val text = rounds.page.labels.getOrNull(slot) ?: return@openFan
            useSmartChoice(root, choices, text)
        }
    }

    // A direct tap, Enter and an explicit wheel confirmation share the
    // same ownership checks. A workspace choice never writes to the host.
    private fun useSmartChoice(source: View, choices: SmartChoices, text: String): Boolean {
        if (!canUseCandidate(source) || smart?.accepts(choices) != true) return false
        workspace?.let {
            if (!ownsWriting(it) || !it.draft.adopt(choices.draft, text)) return false
            refreshImeUi()
            return true
        }
        val connection = currentInputConnection ?: return false
        forgetRotation()
        if (!connection.commitText(text, 1) || !editor.owns(choices.draft.field, connection)) return false
        finishSmartDraft()
        refreshImeUi()
        return true
    }

    private fun finishSmartDraft() {
        smart?.clear()
        choiceUpdates.clear()
        composingStart = -1
        SuzakuNativeBridge.nativeClearMarkedText()
        selectedHandwriteSeed = null
        refreshAutomaticShift()
    }

    private fun openFan(
        source: View, page: FanSource, item: CandidateItem, current: () -> Boolean,
        rounds: SmartRounds? = null, use: (View, Int) -> Unit,
    ) {
        val old = fan
        closeFan()
        if (old?.target === page && old.item == item) return
        cancelKeyPresses()
        cancelCandidatePresses()
        if (drawerMode != DrawerMode.KEYBOARD) expandIme(DrawerMode.KEYBOARD)
        if (!current()) return
        val drawer = imePanel.findViewById<View>(R.id.drawerContainer)
        val available = dp(resources.configuration.screenHeightDp) - dp(80)
        if (old == null && chat == null && workspace == null) typingHeight = dock.height
        workspace?.review(true)
        chatPanel?.setExpanded(false)
        chat?.stopDictation()
        chatPanel?.root?.visibility = View.GONE
        val normalHeight = typingHeight - dock.paddingTop - dock.paddingBottom
        val useDrawer = dock.geometry.compact || available - normalHeight < dp(190)
        if (useDrawer) drawer.visibility = View.GONE
        val sideActions = useDrawer && imePanel.width >= dp(350)
        val desired = minOf(imePanel.width / 2, dp(202)) + dp(if (sideActions) 12 else 60)
        val height = minOf(desired, available - normalHeight + if (useDrawer) drawer.height else 0)
            .coerceAtLeast(dp(if (sideActions) 144 else 170))
        lateinit var opened: SuzakuContinuationFan
        opened = SuzakuContinuationFan(dock.context, page, item, hand.takeIf { sideActions }, ::tap, rounds, {
            if (fan === opened) smart?.roundProgress(it)
        }, {
            if (fan === opened) closeFan()
        }) { slot ->
            if (fan === opened && current()) use(opened.root, slot)
            if (fan === opened) closeFan()
        }
        fan = opened
        if (page is SmartChoices) smart?.reviewing(page)
        imePanel.addView(opened.root, 0, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, height))
        tap(source)
    }

    private fun changePage(source: View, delta: Int) {
        if (source !== candidateScroll && source !== previousPage && source !== nextPage) return
        val intent = lastCandidateRenderState?.turnPage(delta) ?: return
        dispatchCandidate(source, intent)
    }

    private fun canUseCandidate(source: View) = imePanelExpanded && !editRenderPending && !holdingRotationPage &&
        source.isEnabled && source.isAttachedToWindow && source.isShown

    private fun dispatchCandidate(source: View, intent: CandidateIntent) {
        val target = intent.target
        if (!canUseCandidate(source) || !nativeActive || !editorPolicy.compositionEnabled ||
            target !== lastCandidateRenderState || target.field != editor.generation ||
            target.language != typingLanguage.code
        ) return
        forgetRotation()
        closeLanguagePicker()
        val accepted = workspace?.let { ownsWriting(it) && it.draft.candidate(intent) }
            ?: chat?.let { ownsChat(it) && it.candidate(intent) } ?: when (intent) {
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
        dock.showPageCount(state.pages)
        setTextIfChanged(pageNumber, captions.getString(R.string.candidate_page, state.page + 1, state.pages))
        pageNumber.contentDescription = captions.getString(R.string.candidate_page_description, state.page + 1, state.pages)
    }

    private fun refreshDrawerVisibility() {
        if (
            editorPolicy.secureInput &&
            (
                drawerMode == DrawerMode.STICKERS ||
                    drawerMode == DrawerMode.VOICE ||
                    drawerMode == DrawerMode.HANDWRITE ||
                    drawerMode == DrawerMode.CLIPBOARD
            )
        ) {
            drawerMode = DrawerMode.KEYBOARD
        }
        val multimodalInputEnabled = !editorPolicy.secureInput
        // Reuse the keyboard-return slot instead of shrinking the touch targets.
        val offerStickers = drawerMode == DrawerMode.KEYBOARD && multimodalInputEnabled && editorPolicy.compositionEnabled
        setVisibilityIfChanged(toolStickers, if (offerStickers) View.VISIBLE else View.GONE)
        setVisibilityIfChanged(toolKeyboard, if (offerStickers) View.GONE else View.VISIBLE)
        setEnabledState(toolVoice, multimodalInputEnabled, disabledAlpha = 0.38f)
        setEnabledState(toolHandwrite, multimodalInputEnabled, disabledAlpha = 0.38f)
        setEnabledState(toolClipboard, multimodalInputEnabled && chat == null, disabledAlpha = 0.38f)
        setEnabledState(toolSettings, chat == null, disabledAlpha = 0.38f)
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
        if (voiceRecognizer?.active != true) {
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
                captions.getString(R.string.handwrite_status_ready, selectedHandwriteSeed)
            aux.handwriteStatus.text == captions.getString(R.string.handwrite_status_writing) ->
                aux.handwriteStatus.text.toString()
            aux.handwriteStatus.text == captions.getString(R.string.handwrite_status_recognizing) ->
                aux.handwriteStatus.text.toString()
            else -> captions.getString(R.string.handwrite_status_idle)
        }
        val state = DrawerRenderState(
            mode = drawerMode,
            panelExpanded = imePanelExpanded,
            secureInput = editorPolicy.secureInput,
            compositionEnabled = editorPolicy.compositionEnabled,
            voicePhase = voicePhase,
            voiceListening = voiceListening,
            clipboardCanPaste = clipboardSnapshot.canPaste,
            selectedHandwriteSeed = selectedHandwriteSeed,
            handwriteStatus = nextHandwriteStatus,
        )
        if (state == lastDrawerRenderState) {
            if (drawerMode == DrawerMode.VOICE) updateVoiceActions()
            return
        }
        if (state.mode != lastDrawerRenderState?.mode) aux.root.scrollTo(0, 0)
        lastDrawerRenderState = state
        setVisibilityIfChanged(aux.root, View.VISIBLE)
        setVisibilityIfChanged(aux.stickerDrawer, if (drawerMode == DrawerMode.STICKERS) View.VISIBLE else View.GONE)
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
        setEnabledState(
            aux.clipboardPasteButton,
            multimodalInputEnabled && clipboardSnapshot.canPaste,
            disabledAlpha = 0.45f,
        )
        setTextIfChanged(aux.handwriteApplyButton,
            captions.getString(if (chat == null) R.string.handwrite_use_seed else R.string.assistant_insert_voice))
        setEnabledState(aux.handwriteCanvas, multimodalInputEnabled)
        setEnabledState(aux.handwriteApplyButton, multimodalInputEnabled)
        setEnabledState(aux.handwriteClearButton, multimodalInputEnabled)
        syncVoiceStatusFromPhase()
        updateVoiceListenButton()
        refreshVoiceLevelMeter()
        setTextIfChanged(aux.handwriteStatus, nextHandwriteStatus)
    }

    private fun updateVoiceActions() {
        // The notice and the transcript share the space between the status
        // and actions. Long results scroll inside the preview alone.
        val preview = aux.voiceTranscriptInput
        val hasWords = preview.text.isNotBlank()
        val showPreview = hasWords || voicePhase == SuzakuVoicePhase.HEARING ||
            voicePhase == SuzakuVoicePhase.PROCESSING || voicePhase == SuzakuVoicePhase.READY
        aux.voicePrivacyHint.visible(!showPreview)
        preview.visible(showPreview)
        val action = when {
            chat != null -> R.string.assistant_insert_voice
            voicePrefix().isNotEmpty() -> R.string.voice_append
            else -> R.string.voice_use_transcript
        }
        setTextIfChanged(aux.voiceUseTranscriptButton, captions.getString(action))
        setEnabledState(
            aux.voiceUseTranscriptButton,
            canOpenChat() && voiceRecognizer?.active != true && hasWords,
            disabledAlpha = 0.45f,
        )
    }

    private fun updateVoiceListenButton() {
        val recognizer = voiceRecognizer ?: return
        val eligible = canOpenChat()
        val setup = eligible && !recognizer.active && !voiceReady()
        aux.voiceLevelRow.visible(recognizer.active)
        val label = when {
            recognizer.isListening -> R.string.voice_stop
            setup -> R.string.voice_setup_action
            aux.voiceTranscriptInput.text.isNotBlank() -> R.string.voice_retry
            else -> R.string.voice_listen
        }
        setTextIfChanged(aux.voiceListenButton, captions.getString(label))
        setEnabledState(
            aux.voiceListenButton,
            eligible && voicePhase != SuzakuVoicePhase.PROCESSING,
            disabledAlpha = 0.45f,
        )
        updateVoiceActions()
        aux.voicePrivacyHint.setText(when {
            !eligible && currentInputEditorInfo?.let {
                it.packageName == packageName && it.fieldId == R.id.practiceField
            } == true -> R.string.voice_local_practice
            !eligible -> R.string.voice_private
            setup -> R.string.voice_permission_needed
            else -> R.string.assistant_voice_hint
        })
        if (!eligible) aux.voiceStatus.setText(R.string.voice_status_blocked)
        else if (setup) aux.voiceStatus.setText(R.string.voice_status_permission)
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

    private fun onCandidateClicked(view: View, index: Int) {
        if (!candidateChips.owns(view, index)) return
        val page = lastCandidateRenderState ?: return
        val item = page.items.getOrNull(index) ?: return
        if (item.preview) showFan(view, page, item)
        else page.choose(item.slots.single())?.let { dispatchCandidate(view, it) }
    }

    private fun refreshCandidateStrip(state: CandidateRenderState) {
        val strip = candidateStrip
        val previous = lastCandidateRenderState
        val emptyHint = if (state.mode == CandidateRenderMode.EMPTY) when {
            chat?.plan is KeyboardChange -> R.string.keyboard_change_scope
            workspace != null -> R.string.writing_notice
            !editorPolicy.conversionOnly -> R.string.candidate_empty
            language == SuzakuInputLanguage.ENGLISH -> R.string.candidate_switch_to_convert
            language == SuzakuInputLanguage.CHINESE -> R.string.candidate_pinyin_only
            else -> R.string.candidate_romaji_only
        } else 0
        if (state == previous && lastEmptyHint == emptyHint) return
        lastEmptyHint = emptyHint
        closeFan()
        if (!state.sameTargets(previous)) {
            cancelCandidatePresses()
            val keepAnchor = state.mode == CandidateRenderMode.NATIVE && state.sharesPage(previous)
            if (!keepAnchor || state.items != previous?.items) {
                val prior = if (keepAnchor) previous?.items.orEmpty() else emptyList()
                candidateScroll.rebind(prior.map { it.anchor }, state.items.map { it.anchor })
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
                CandidateRenderMode.NATIVE -> candidateChips.render(state)
                CandidateRenderMode.SECURE -> candidateChips.hint(R.string.candidate_secure_input)
                CandidateRenderMode.DIRECT -> candidateChips.hint(R.string.candidate_direct_input)
                CandidateRenderMode.EMPTY -> candidateChips.hint(emptyHint)
                CandidateRenderMode.EDITOR_WAITING ->
                    candidateChips.hint(R.string.candidate_editor_completion_waiting)
            }
        } finally {
            strip.suppressLayout(false)
            strip.requestLayout()
        }
    }

    private fun editorCompletionLabel(completion: CompletionInfo): String =
        completion.label
            ?.toString()
            ?.takeIf { it.isNotBlank() }
            ?: completion.text.toString()

    private fun refreshEditorCompletions(strip: LinearLayout) {
        val choices = editorCompletions
        choices.forEachIndexed { index, completion ->
            val chip = candidateChips.auxiliary(
                text = editorCompletionLabel(completion),
                primary = index == 0,
                selected = false,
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
            aux.handwriteStatus.text = captions.getString(R.string.handwrite_status_idle)
            return
        }

        seeds.forEachIndexed { index, seed ->
            val chip = candidateChips.auxiliary(
                seed,
                primary = index == 0,
                selected = seed == selectedHandwriteSeed,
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
        if (editorPolicy.compositionEnabled && chat == null) {
            if (!replaceDraft(seed) || !ownsDrawer(owner, DrawerMode.HANDWRITE)) return false
            refreshImeUi()
        }
        owner.handwriteStatus.text = if (auto) {
            captions.getString(R.string.handwrite_status_auto, seed)
        } else if (totalSeeds > 1) {
            captions.getQuantityString(R.plurals.handwrite_status_ready_count, totalSeeds, totalSeeds, seed)
        } else {
            captions.getString(R.string.handwrite_status_ready, seed)
        }
        return true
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
        if (workspace != null) return false
        chat?.let {
            return ownsChat(it) && (if (candidate != null) it.candidate(candidate) else it.finishSegment())
        }
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.compositionEnabled) return false
        val field = editor.generation
        val start = composingStart
        // With the AI lane visible, a hidden local first choice is never
        // implicit. Keep the existing composing span exactly as typed.
        if (candidate == null && smart?.usesModel == true) {
            if (!connection.finishComposingText() || !editor.owns(field, connection)) return false
            finishSmartDraft()
            return true
        }
        val original = candidate?.target?.spelling ?: SuzakuNativeBridge.nativeDisplayText()
        val prepared = if (candidate == null) {
            SuzakuNativeBridge.nativeCommitSelected(force)
        } else {
            prepareCandidate(candidate)
        }
        if (!prepared) return false
        smart?.clear()
        val text = SuzakuNativeBridge.nativeTakeLastCommittedText()
        choiceUpdates.clear()
        composingStart = -1
        if (candidate != null) {
            val choice = if (editorPolicy.suggestionsEnabled) {
                SuzakuNextWord.afterChoice(start, text.length, language)
            } else null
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
        button.setBackgroundResource(R.drawable.ime_tool)
        button.imageTintList = android.content.res.ColorStateList.valueOf(button.context.skinColor(R.attr.skinStrong))
    }

    private fun styleDrawerAction(button: Button) {
        styleActionButton(button, compact = true)
        button.setPadding(dp(4), 0, dp(4), 0)
    }

    private fun styleActionButton(button: Button, compact: Boolean = false) {
        button.setBackgroundResource(R.drawable.gboard_action_button_bg)
        button.setTextColor(button.context.skinColor(R.attr.skinStrong))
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
            SuzakuVoicePhase.IDLE -> captions.getString(R.string.voice_status_idle)
            SuzakuVoicePhase.STARTING -> captions.getString(R.string.voice_status_starting)
            SuzakuVoicePhase.LISTENING -> captions.getString(R.string.voice_status_listening)
            SuzakuVoicePhase.HEARING -> captions.getString(R.string.voice_status_hearing)
            SuzakuVoicePhase.PROCESSING -> captions.getString(R.string.voice_status_processing)
            SuzakuVoicePhase.READY -> captions.getString(R.string.voice_status_ready)
            SuzakuVoicePhase.ERROR -> aux.voiceStatus.text?.takeIf { it.isNotBlank() }
                ?: captions.getString(R.string.voice_status_idle)
        }
        setTextIfChanged(aux.voiceStatus, status)
    }

    private fun refreshVoiceLevelMeter() =
        drawers?.voiceLevelMeter?.refresh(voicePhase, imePanelExpanded && drawerMode == DrawerMode.VOICE)

    private fun refreshPanelVisibility() {
        panelAnimator.sync(imePanelExpanded)
    }

    private fun expandIme(mode: DrawerMode) {
        if (workspace != null) return
        if (chat != null && mode == DrawerMode.CLIPBOARD) return
        chatPanel?.setExpanded(false)
        cancelKeyPresses()
        val next = if (
            editorPolicy.secureInput &&
            (
                mode == DrawerMode.STICKERS ||
                    mode == DrawerMode.VOICE ||
                    mode == DrawerMode.HANDWRITE ||
                    mode == DrawerMode.CLIPBOARD
            )
        ) {
            DrawerMode.KEYBOARD
        } else {
            mode
        }
        if (next != drawerMode) {
            chat?.stopDictation()
            cancelDrawerInput()
        }
        drawerMode = next
        ensureDrawer(drawerMode)
        dock.setToolsVisible(drawerMode != DrawerMode.KEYBOARD)
        val wasExpanded = imePanelExpanded
        imePanelExpanded = true
        foldedEditor = null
        dock.foldedPosition = null
        if (!wasExpanded) panelAnimator.expand()
        SuzakuBubbleService.folded(this, false)
        refreshImeUi()
        if (drawerMode == DrawerMode.CLIPBOARD) {
            refreshClipboardDrawer()
        }
    }

    private fun initialPosition() = settingsStore.bubblePosition
        ?: if (SuzakuBubbleService.running) BubblePosition.switcher
        else BubblePosition(if (hand == SuzakuHand.LEFT) 0f else 1f, 1f)

    private fun collapseIme() {
        if (workspace != null) return
        dismissChat()
        smart?.show(false)
        cancelCandidatePresses()
        cancelKeyPresses()
        cancelDrawerInput()
        clearClipboardPreview()
        lastDrawerRenderState = null
        val wasExpanded = imePanelExpanded
        imePanelExpanded = false
        foldedEditor = FoldedEditor(currentInputBinding?.connectionToken, currentInputEditorInfo?.fieldId)
        dock.foldedPosition = initialPosition()
        SuzakuBubbleService.folded(this, true)
        if (wasExpanded) panelAnimator.collapse()
        else refreshPanelVisibility()
        refreshVoiceLevelMeter()
    }
}
