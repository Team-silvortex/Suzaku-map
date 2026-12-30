package dev.suzaku.android.ime

import android.content.ActivityNotFoundException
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
import android.view.KeyEvent
import android.view.LayoutInflater
import android.view.View
import android.view.inputmethod.CompletionInfo
import android.view.inputmethod.CursorAnchorInfo
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.Toast

private const val MAX_EDITOR_COMPLETIONS = 6

// The dialog exists before Android gives its window an IME token. The
// decor view's windowToken, by contrast, needs an already displayed view.
internal fun hasImeWindowToken(window: android.view.Window?) = window?.attributes?.token != null

class SuzakuInputMethodService : InputMethodService() {
    private lateinit var dock: SuzakuKeyboardDock
    private var drawers: SuzakuDrawerViews? = null
    private var hand = SuzakuHand.FULL
    private var rebuildingEditor: EditorInfo? = null
    private var rebuildingConnection: InputConnection? = null
    private var rebuildingFolded = false
    private var orientation = Configuration.ORIENTATION_UNDEFINED
    // Android has already replaced currentInputEditorInfo by the time
    // onStartInput(restarting = true) runs. Keep only the previous identity.
    private class DraftOwner(val identity: SuzakuDraftField) {
        var lastUnmarkedCaret: Int? = null
        var pendingEditCaret: Int? = null
    }
    private class WritingHandoff(val draft: WritingDraft, val spelling: String, val open: Boolean)
    private class QuickHandoff(val draft: SuzakuRotationDraft, val choices: SmartKeyboard.Bookmark?)
    private var queuedWriting: WritingHandoff? = null
    private var draftOwner: DraftOwner? = null
    private var rotationHandoff: QuickHandoff? = null
    private val rotationHandler by lazy { Handler(Looper.getMainLooper()) }
    private var holdingRotationPage = false
    private val expireRotation = Runnable { forgetRotation() }
    private var queuedRotation: QuickHandoff? = null
    private val restoreAfterClose = Runnable {
        val saved = queuedRotation ?: return@Runnable
        queuedRotation = null
        val writing = queuedWriting
        queuedWriting = null
        val quick = currentInputEditorInfo?.let { restoreRotation(saved, it) }
        if (writing != null && currentInputEditorInfo != null) restoreWriting(writing)
        if (::imePanel.isInitialized) refreshImeUi()
        resumeQuick(quick)
    }
    private var foldedEditor: FoldedEditor? = null
    private var requestedHide: SuzakuHiddenDraft? = null
    private var hiddenDraft: SuzakuHiddenDraft? = null
    private val expireHideRequest = Runnable { requestedHide = null }
    private var pickerRequested = false
    private var pickerReturn: QuickHandoff? = null
    private val expirePickerReturn = Runnable { pickerReturn = null }
    private lateinit var composeBar: SuzakuComposeBar
    private var languages = SuzakuLanguagePair()
    private val language get() = languages.current
    private val choosingLanguage get() = ::composeBar.isInitialized && composeBar.picking
    private val editor = SuzakuEditorCallbacks { currentInputConnection }
    private val cursorCaps by lazy { SuzakuCursorCaps() }
    private var composingStart = -1
    // Only selection boundaries reported by Android. Never fetch the selected text.
    private var selectionStart = -1
    private var selectionEnd = -1
    private val editorHasSelection get() = selectionStart >= 0 && selectionEnd >= 0 && selectionStart != selectionEnd
    private val editorCaret get() = selectionStart.takeIf { it >= 0 && it == selectionEnd }
    private var writingDraft = false
    private var nextWord: SuzakuNextWord? = null
    private val choiceUpdates = SuzakuChoiceUpdates()
    private lateinit var candidateRow: SuzakuCandidateRow
    private var grid: SuzakuCandidateGrid? = null
    private lateinit var keyboardDrawer: View
    private lateinit var toolbar: SuzakuKeyboardToolbar
    private var stickers: StickerPanel? = null
    private lateinit var imePanel: LinearLayout
    private var fan: SuzakuContinuationFan? = null
    private var smart: SmartKeyboard? = null
    private var typingHeight = 0
    private lateinit var compactBubbleShell: View
    private lateinit var compactBubbleButton: ImageButton
    private lateinit var compactBubbleDot: View
    private var drawerMode = DrawerMode.KEYBOARD
    private var imePanelExpanded = false
    private var editorPolicy = SuzakuEditorPolicy.from(InputType.TYPE_CLASS_TEXT)
    private var editorCompletions: List<CompletionInfo> = emptyList()
    private var editRenderPending = false
    private val renderLatestEdit = Runnable {
        if (editRenderPending) {
            editRenderPending = false
            refreshImeUi()
        }
    }
    private val nativeCandidates = SuzakuNativeCandidates()
    private var pinyin = PinyinDraft.EMPTY
    private var nativeActive = false
    private var imeSettings = SuzakuImeSettings()
    private val applicationKeyboard = SuzakuKeyboardState()
    // The panel, original composition and return destination retire together.
    // Asynchronous callbacks capture only the chat, never this binding.
    private class ChatBinding(
        val panel: SuzakuChatPanel,
        val field: Long,
        val connection: InputConnection,
        val original: SuzakuImeRenderSnapshot,
        val preview: SmartKeyboard.Bookmark?,
    )

    private var chatBinding: ChatBinding? = null
    private val chatPanel get() = chatBinding?.panel
    private val chat get() = chatPanel?.chat
    private var workspace: WritingPanel? = null
    private var parked: WritingReturn? = null
    // A remote InputConnection can acknowledge dispatch before the editor
    // accepts the write. Offer a manual check only in this live field.
    private class WritingCheck(
        val draft: WritingDraft,
        val connection: InputConnection,
        var attempt: WritingAttempt,
    ) {
        // A local editor can report the new caret inside commitText.
        // The sending panel is still open then. It isn't another review.
        var reopened = false
    }

    private var unreportedWrite: WritingCheck? = null
    private var shortPreview: SmartKeyboard.Bookmark? = null
    private val inlineDraft: InlineDraft? get() = workspace?.draft ?: chat
    private val typingLanguages get() = inlineDraft?.languages ?: languages
    private val typingLanguage get() = typingLanguages.current
    private val keyboardState get() = inlineDraft?.keyboard ?: applicationKeyboard
    private val keyboardRows = SuzakuKeyboardRows(
        onPress = ::handleSoftKeyPress,
        onRepeat = { view ->
            tap(view)
            editorCompletions = emptyList()
            deleteLastCharacter()
            refreshAfterEdit()
        },
        onRepeatEnd = ::refreshAutomaticShift,
        onRebuild = ::closeKeyPopups,
        showPicker = { switchInputMethod(choose = true) },
        visibleChoice = {
            smart?.firstDirect() ?: if (smart?.hybrid == true && !editRenderPending && !holdingRotationPage) {
                candidateRow.firstDirect()
            } else null
        },
        enterDraft = {
            inlineDraft?.text ?: if (nativeActive) SuzakuNativeBridge.nativeDisplayText() else null
        },
    )
    private lateinit var settingsStore: SuzakuImeSettingsStore
    private var renderedSkin: SuzakuSkin? = null
    private lateinit var panelAnimator: SuzakuImePanelAnimator
    private val dictation get() = drawers?.dictation

    override fun onCreate() {
        super.onCreate()
        orientation = resources.configuration.orientation
        SuzakuImeHandoff.attach(this)
        if (BuildConfig.ASSISTANT_ONLINE) {
            smart = SmartKeyboard(this, ::ownsSmart, ::reviewSmart, ::chooseSmart, ::selectPart, ::syncGrid, { changingSource ->
                closeFan()
                cancelKeyPresses()
                if (changingSource) {
                    pinyin = pinyin.withoutUndo()
                    grid?.offer(null)
                    candidateRow.clear()
                } else {
                    // Opening the permission sheet only ends gestures. If the
                    // user cancels, the page, pull target and undo stay live.
                    grid?.close()
                    candidateRow.cancelPresses()
                }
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

    override fun onShowInputRequested(flags: Int, configChange: Boolean): Boolean {
        // Q can dispatch a show while rebinding the service. SoftInputWindow
        // throws in that state. Do not queue a show for a later editor.
        if (Build.VERSION.SDK_INT == Build.VERSION_CODES.Q && !hasImeWindowToken(window?.window)) return false
        return super.onShowInputRequested(flags, configChange)
    }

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
        if (::dock.isInitialized) dock.clearSettingsNotice()
        grid?.offer(null)
        pinyin = PinyinDraft.EMPTY
        forgetPickerReturn()
        cursorCaps.cancel()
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
        grid?.offer(null)
        val writing = workspace?.takeIf(::ownsWriting)
        val dormant = parked
        // Keep the visible reply only for the same live editor. A pending
        // operation retires here and can resume only through a fresh tap.
        val quick = currentInputConnection?.let { connection ->
            smart?.bookmark()?.takeIf { it.draft.workspace == null && ownsSmart(it.draft, connection) }
        }
        chat?.stopDictation()
        cancelDrawerInput()
        // An editor can close its span before the configuration callback.
        // A rebuild cannot recapture those letters. Leave the existing check
        // and its original deadline in place until the editor restarts.
        if (!waitingForSameSpelling()) {
            forgetRotation()
            if (orientation != newConfig.orientation) rememberRotation()
        }
        smart?.clear()
        orientation = newConfig.orientation
        cancelKeyPresses(updateAutomaticShift = false)
        rebuildingEditor = currentInputEditorInfo
        rebuildingConnection = currentInputConnection
        rebuildingFolded = foldedAndVisible()
        try {
            super.onConfigurationChanged(newConfig)
            if (sameEditorDuringRebuild(currentInputEditorInfo)) {
                if (nativeActive) restorePinyin(pinyin, SuzakuNativeBridge.nativeDisplayText())
                resumeQuick(quick)
                if (writing != null) rebindWriting(writing)
                else if (dormant != null && isInputViewShown && canWrite()) {
                    parked = dormant.rebound(editor.generation)
                    refreshImeUi()
                }
            }
        } finally {
            rebuildingEditor = null
            rebuildingConnection = null
            rebuildingFolded = false
        }
    }

    private fun waitingForSameSpelling(): Boolean {
        val saved = (rotationHandoff ?: queuedRotation)?.draft ?: return false
        return nativeActive && isInputViewShown && editorPolicy.compositionEnabled &&
            currentInputConnection != null && !writingDraft && !hasDraft() &&
            saved.freshAt(SystemClock.elapsedRealtime()) && saved.sameCaret(selectionStart, selectionEnd) &&
            saved.sameOwner(draftField(currentInputEditorInfo), language)
    }

    private fun forgetRotation(redraw: Boolean = true) {
        queuedWriting = null
        if (rotationHandoff != null) {
            rotationHandler.removeCallbacks(expireRotation)
            rotationHandoff = null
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
    // page in place. There is no active composition, click target or visible
    // AI answer until verification. An ordinary close has no such page.
    private fun canHoldPage(saved: SuzakuRotationDraft): Boolean {
        if (!::candidateRow.isInitialized) return false
        val page = candidateRow.page ?: return false
        return saved === rotationHandoff?.draft && saved.freshAt(SystemClock.elapsedRealtime()) &&
            isInputViewShown && imePanelExpanded && drawerMode == DrawerMode.KEYBOARD &&
            chat == null && workspace == null && smart?.usesModel != true && !editRenderPending &&
            page.mode == CandidateRenderMode.NATIVE && page.field == editor.generation &&
            page.language == language.code && page.spelling == saved.spelling && page.page == saved.page
    }

    private fun holdRotationPage() {
        grid?.offer(null)
        closeFan()
        candidateRow.cancelPresses()
        candidateRow.invalidateTargets()
        holdingRotationPage = true
    }

    private fun draftField(info: EditorInfo?) = info?.let {
        SuzakuDraftField.identify(
            currentInputBinding?.connectionToken, it.packageName, it.fieldId, it.inputType, it.imeOptions,
        )
    }

    private fun captureDraft(forHide: Boolean = false): QuickHandoff? {
        if ((!forHide && Build.VERSION.SDK_INT < 30) || !isInputViewShown || !editorPolicy.compositionEnabled ||
            writingDraft || !hasDraft()
        ) return null
        val owner = draftOwner ?: return null
        // Voluntary hide can outrun the last edit, even the first letter.
        // A provisional start is never used for a restart or rotation.
        val prior = owner.pendingEditCaret?.takeIf { forHide && it == editorCaret }
        val start = composingStart.takeIf { it >= 0 } ?: prior ?: return null
        val snapshot = nativeCandidates.snapshot()
        val draft = SuzakuRotationDraft(
            owner.identity, language, start, snapshot.displayText, snapshot.page, SystemClock.elapsedRealtime(),
            pinyin,
        )
        val choices = smart?.bookmark()?.takeIf {
            (editorCaret == draft.end || prior != null) &&
                it.draft.workspace == null && it.draft.field == editor.generation &&
                it.draft.language == language.code && it.draft.spelling == draft.spelling
        }
        return QuickHandoff(draft, choices)
    }

    private fun rememberRotation() {
        rotationHandoff = captureDraft() ?: return
        rotationHandler.postDelayed(expireRotation, SuzakuRotationDraft.LIFETIME_MS)
    }

    private fun matchesRotation(saved: SuzakuRotationDraft, info: EditorInfo): Boolean {
        if (Build.VERSION.SDK_INT < 30 || !nativeActive || !editorPolicy.compositionEnabled ||
            !isInputViewShown || !saved.freshAt(SystemClock.elapsedRealtime())
        ) return false
        return saved.matches(draftField(info), language, info.initialSelStart, info.initialSelEnd) { length ->
            info.getInitialTextBeforeCursor(length, 0)
        }
    }

    private fun restoreRotation(handoff: QuickHandoff, info: EditorInfo): SmartKeyboard.Bookmark? {
        val saved = handoff.draft
        val connection = currentInputConnection ?: return null
        val generation = editor.generation
        // Only mark the existing letters. Never send a replacement or a
        // commit to a restarting editor, even when it refuses the span.
        if (!matchesRotation(saved, info) || !connection.setComposingRegion(saved.start, saved.end) ||
            !editor.owns(generation, connection)
        ) return null
        if (!SuzakuNativeBridge.nativeReplaceMarkedText(saved.spelling)) {
            connection.finishComposingText()
            return null
        }
        composingStart = saved.start
        restorePinyin(saved.pinyin, saved.spelling)
        if (saved.page > 0) nativeCandidates.move(saved.page)
        return handoff.choices
    }

    private fun restorePinyin(saved: PinyinDraft, spelling: String) {
        pinyin = saved.forVerifiedReturn(editor.generation, spelling) { smart?.canReuse(it) == true }
    }

    // Rebind only after the new view has evaluated this field's policy.
    // SmartKeyboard checks the current source, grant and exact draft again.
    private fun resumeQuick(mark: SmartKeyboard.Bookmark?) {
        if (mark != null) currentInputConnection?.let { smart?.resumeQuickDraft(mark, it, editor.generation) }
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
        cancelEditRender()
        dictation?.cancel()
        drawers = null
        val skin = activeSkin()
        val themed = keyboardTheme(skin)
        val root = LayoutInflater.from(themed).inflate(R.layout.input_view, null, false)
        renderedSkin = skin
        setCandidatesViewShown(false)
        bindViews(root)
        keyboardRows.render(keyboardState.rows())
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
        val afterPicker = pickerReturn
        forgetPickerReturn()
        forgetHiddenDraft(finish = false)
        super.onStartInput(attribute, restarting)
        val rebuilding = restarting && sameEditorDuringRebuild(attribute)
        val priorCaret = draftOwner?.takeIf {
            restarting && it.identity.matches(draftField(attribute))
        }?.lastUnmarkedCaret
        // Text editors can restart the connection without a configuration
        // change. Verify the old owner, caret and exact suffix before marking
        // anything. Never restore an in-flight request or retype the letters.
        val saved = when {
            rebuilding -> null
            restarting -> rotationHandoff ?: queuedRotation ?: captureDraft()
            else -> afterPicker
        }
        // Many editors open a second connection just after the synchronous
        // configuration rebuild. Keep the draft and any displayed labels
        // separate from the old view, connection, tickets and gestures.
        val writing = if (restarting && !rebuilding && isInputViewShown && nativeActive &&
            attribute != null && draftOwner?.identity?.matchesAt(
                draftField(attribute), editorCaret, attribute.initialSelStart, attribute.initialSelEnd,
            ) == true
        ) {
            queuedWriting ?: workspace?.let { WritingHandoff(it.draft, it.original.displayText, true) }
                ?: parked?.draft?.let { WritingHandoff(it, SuzakuNativeBridge.nativeDisplayText(), false) }
        } else null
        val awaitingClose = saved != null && composingStart == saved.draft.start && hasDraft()
        val keepPage = awaitingClose && canHoldPage(saved.draft)
        if (restarting && !rebuilding && saved == null && hasDraft()) currentInputConnection?.finishComposingText()
        resetField(keepDraft = rebuilding)
        // Android will immediately build and start a fresh view. Keep the active
        // session, spelling, page and shift state; never repaint the outgoing dock.
        if (rebuilding) return
        selectionStart = attribute?.initialSelStart ?: -1
        selectionEnd = attribute?.initialSelEnd ?: -1
        if (priorCaret != null) choiceUpdates.restarted(priorCaret, editorCaret)
        imeSettings = settingsStore.load()
        hand = settingsStore.hand
        if (::dock.isInitialized) dock.dock(hand)
        setCandidatesViewShown(false)
        languages = settingsStore.languages
        resetKeyboardForEditor(attribute)
        if (keyboardRows.bound) syncKeyHaptics()
        draftOwner = if (editorPolicy.compositionEnabled) draftField(attribute)?.let(::DraftOwner) else null
        var quick: SmartKeyboard.Bookmark? = null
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
                    if (keepPage && matchesRotation(saved.draft, attribute)) holdRotationPage()
                    rotationHandler.post(restoreAfterClose)
                } else {
                    quick = restoreRotation(saved, attribute)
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
        resumeQuick(quick)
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
        hiddenDraft?.let { saved ->
            val connection = currentInputConnection
            if (connection != null && matchesHiddenOwner(saved)) saved.check(connection)
            else forgetHiddenDraft()
        }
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
        // Cancelling Android's IME picker can close the span and synchronously
        // finish/start the same editor with restarting=false. Only carry the
        // observed close to that next start. restoreRotation still verifies
        // binding, field, flags, language, caret and exact existing suffix.
        if (pickerRequested && finishingInput && isInputViewShown && !hasDraft()) {
            pickerReturn = rotationHandoff
            if (pickerReturn != null) rotationHandler.post(expirePickerReturn)
        }
        pickerRequested = false
        val saved = requestedHide?.takeIf {
            !finishingInput && it.draft.freshAt(SystemClock.elapsedRealtime()) &&
                matchesHiddenOwner(it) && it.canHideRange(composingStart) &&
                it.draft.spelling == SuzakuNativeBridge.nativeDisplayText()
        }
        forgetHiddenDraft(finish = false)
        resetField()
        if (saved == null) {
            super.onFinishInputView(finishingInput)
        } else {
            // Android's default finish would strip the app's composing span.
            // Keep only this span. All former input and model callbacks retired.
            hiddenDraft = saved
            saved.hide { if (hiddenDraft === saved) forgetHiddenDraft() }
        }
    }

    override fun onFinishInput() {
        forgetHiddenDraft(finish = false)
        selectionStart = -1
        selectionEnd = -1
        draftOwner = null
        deactivateSession()
        resetField()
        super.onFinishInput()
    }

    private fun resetField(keepDraft: Boolean = false) {
        if (::dock.isInitialized) dock.clearSettingsNotice()
        grid?.offer(null)
        draftOwner?.pendingEditCaret = null
        if (!keepDraft) pinyin = PinyinDraft.EMPTY
        cursorCaps.cancel()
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
        candidateRow.invalidateTargets()
        if (drawers == null) return
        dictation?.cancel()
        drawers?.handwriting?.clear()
        clearClipboardPreview()
    }

    private fun deactivateSession() {
        if (!nativeActive) return
        SuzakuNativeBridge.nativeDeactivateSession()
        nativeActive = false
    }

    private fun canSwitchLanguage(source: View) = imePanelExpanded && isInputViewShown &&
        editorPolicy.compositionEnabled && source.isShown && source.isAttachedToWindow &&
        currentInputConnection != null && (inlineDraft?.let(::ownsInlineDraft) ?: true)

    private fun chooseLanguage(source: View, next: SuzakuInputLanguage) {
        forgetRotation()
        tap(source)
        cancelKeyPresses()
        if (next == typingLanguage) return
        if (drawerMode == DrawerMode.VOICE) cancelDrawerInput()
        candidateRow.cancelPresses()
        val draft = inlineDraft
        if (draft == null) {
            setLanguage(languages.select(next))
        } else if (ownsInlineDraft(draft)) {
            draft.switchLanguage(next)
            refreshImeUi()
        }
    }

    private fun showLanguagePicker() {
        val connection = currentInputConnection ?: return
        val field = editor.generation
        val owner = chat
        cancelKeyPresses()
        candidateRow.cancelPresses()
        // A language decision interrupts the current utterance, including a
        // pending final result after Stop. Keep typed questions and completed
        // transcripts. Cancelling the menu never restarts the microphone.
        if (owner?.dictation != null) {
            owner.stopDictation()
            refreshImeUi()
        } else if (drawerMode == DrawerMode.VOICE && dictation?.active == true) {
            cancelDrawerInput()
            refreshImeUi()
        }
        val writing = workspace
        composeBar.openPicker(typingLanguage) { source, option ->
            if (editor.owns(field, connection) && editorPolicy.compositionEnabled &&
                chat === owner && (owner == null || ownsChat(owner)) &&
                workspace === writing && (writing == null || ownsWriting(writing))) {
                chooseLanguage(source, option)
            }
        }
    }

    private fun closeLanguagePicker() {
        if (choosingLanguage) composeBar.closePicker()
    }

    private fun setLanguage(pair: SuzakuLanguagePair) {
        val next = pair.current
        if (nativeActive && !SuzakuNativeBridge.nativeSetInputLanguage(next.code)) return
        // The accepted words are still literal in the same composing span.
        // Only the old language's segmentation and undo actions expire.
        pinyin = pinyin.withoutUndo()
        smart?.changeLanguage(next.code)
        choiceUpdates.clear()
        discardNextWord()
        languages = pair
        if (nativeActive) SuzakuLanguageWarmup.request(next)
        settingsStore.languages = languages
        keyboardState.clearShiftTap()
        if (!useAutomaticShift() && keyboardState.applyAutomaticShift(false)) {
            keyboardRows.render(keyboardState.rows())
        }
        refreshAutomaticShift()
        refreshImeUi()
    }

    override fun onDestroy() {
        pinyin = PinyinDraft.EMPTY
        forgetPickerReturn()
        cursorCaps.cancel()
        forgetHiddenDraft()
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
        clearClipboardPreview()
        dictation?.cancel()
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
        rebindEditorCompletions()
    }

    private fun rebindEditorCompletions() {
        if (::imePanel.isInitialized) {
            candidateRow.invalidateTargets()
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
        if (oldSelStart != newSelStart || oldSelEnd != newSelEnd) {
            forgetPickerReturn()
            // The app can publish the next batch from afterTextChanged, before
            // Android reports the new caret. Disarm old touches but retain that batch.
            if (editorCompletions.isNotEmpty()) rebindEditorCompletions()
        }
        // Opening Write can outrun even the first composing range. This
        // report names the original spelling, not an insertion or a move.
        val owner = draftOwner
        val review = unreportedWrite?.takeIf { nativeActive && editor.owns(it.draft.field, it.connection) }
        if (nativeActive && owner?.pendingEditCaret != null) {
            val target = review?.attempt?.target ?: workspace?.takeIf { ownsWriting(it) }?.target
            if (target?.reportsSpelling(
                    owner.pendingEditCaret, oldSelStart, oldSelEnd, newSelStart, newSelEnd,
                    candidatesStart, candidatesEnd,
                ) == true
            ) {
                choiceUpdates.spellingReported()
                owner.pendingEditCaret = null
                owner.lastUnmarkedCaret = null
                selectionStart = newSelStart
                selectionEnd = newSelEnd
                if (review == null) composingStart = candidatesStart
                return
            }
        }
        val wasErase = choiceUpdates.erasing
        val acknowledged = nativeActive && choiceUpdates.consume(
            oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd,
        )
        val selected = newSelStart >= 0 && newSelEnd >= 0 && newSelStart != newSelEnd
        if (selected != editorHasSelection || selected && (oldSelStart != newSelStart || oldSelEnd != newSelEnd)) {
            keyboardRows.finishDraftPresses()
        } else if (oldSelStart != newSelStart) {
            keyboardRows.cancelEditorAction()
            if (keyboardRows.repeating && !hasDraft()) {
                val priorDeletion = wasErase && acknowledged && editorCaret == oldSelStart && oldSelStart == oldSelEnd
                keyboardRows.hostCaretMoved(oldSelStart, newSelStart, priorDeletion)
            }
        }
        hiddenDraft?.draft?.let {
            if (!it.sameCaret(newSelStart, newSelEnd) || candidatesStart != it.start || candidatesEnd != it.end) {
                forgetHiddenDraft(finish = candidatesStart == it.start && candidatesEnd == it.end)
            }
        }
        val report = review?.let {
            it.attempt.report(
                acknowledged, owner?.pendingEditCaret, oldSelStart, oldSelEnd, newSelStart, newSelEnd,
                candidatesStart, candidatesEnd, reviewing = it.reopened && workspace?.draft === it.draft,
            )
        } ?: WritingAttempt.Report.UNRELATED
        followWritingReport(review, report, newSelStart)
        draftOwner?.pendingEditCaret = null
        requestedHide?.selectionReported()
        hiddenDraft?.selectionReported()
        selectionStart = newSelStart
        selectionEnd = newSelEnd
        if (nativeActive) {
            draftOwner?.lastUnmarkedCaret = editorCaret.takeIf { candidatesStart == -1 && candidatesEnd == -1 }
            val pending = rotationHandoff?.draft
            val closing = pending?.isClosingRange(
                oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd,
            ) == true
            // Only an echo of the still-live range can precede its close.
            // A new range can end at the same caret as the retired spelling.
            if (pending != null && !closing) {
                val sameRange = candidatesStart == pending.start && candidatesEnd == pending.end &&
                    pending.sameCaret(newSelStart, newSelEnd)
                if (!sameRange || holdingRotationPage || !hasDraft()) forgetRotation()
            }
            if (queuedRotation?.draft?.isClosingRange(
                    oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd,
                ) == false
            ) forgetRotation()
            if (acknowledged || report != WritingAttempt.Report.UNRELATED) {
                // A host deletion normally follows the regular caret path.
                // Only a new spelling started before its echo needs protection.
                if (!wasErase || writingDraft || composingStart < 0 && hasDraft()) return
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
            if (hasComposition && rotationHandoff == null && queuedRotation == null &&
                candidatesStart == -1 && candidatesEnd == -1 &&
                oldSelStart == newSelStart && oldSelEnd == newSelEnd &&
                newSelStart == newSelEnd && newSelStart == composingStart + SuzakuNativeBridge.nativeDisplayText().length
            ) rememberRotation()
            val retire = SuzakuCompositionSelectionPolicy.shouldCancel(
                hasComposition = hasComposition,
                previousStart = composingStart,
                newSelectionStart = newSelStart,
                newSelectionEnd = newSelEnd,
                composingStart = candidatesStart,
                composingEnd = candidatesEnd,
            )
            composingStart = if (!retire && (hasComposition || writingDraft)) candidatesStart else -1
            if (nextWord?.at(newSelStart, newSelEnd) == false) discardNextWord()
            if (retire) {
                keyboardRows.finishDraftPresses()
                dismissWriting(render = false)
                pinyin = PinyinDraft.EMPTY
                smart?.clear()
                SuzakuNativeBridge.nativeClearMarkedText()
                drawers?.handwriting?.forgetSelection()
                currentInputConnection?.finishComposingText()
                if (closing && rotationHandoff?.draft?.let(::canHoldPage) == true) {
                    holdRotationPage()
                } else if (::imePanel.isInitialized) {
                    refreshImeUi()
                }
            }
        }
        if (keyboardRows.bound && !keyboardRows.repeating &&
            (oldSelStart != newSelStart || oldSelEnd != newSelEnd)
        ) {
            refreshAutomaticShift()
        }
    }

    private fun bindViews(root: View) {
        grid?.offer(null)
        grid = null
        holdingRotationPage = false
        dock = root as SuzakuKeyboardDock
        smart?.bind(dock)
        dock.dock(hand)
        toolbar = SuzakuKeyboardToolbar(
            dock,
            current = { root === dock && imePanelExpanded && isInputViewShown },
            onTool = ::useTool,
        ) { source, next ->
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
        composeBar = SuzakuComposeBar(
            dock, imeSettings.hapticFeedback,
            onPreview = { source ->
                if (root === dock && canUseCandidate(source)) {
                    val surface = chatPanel
                    if (surface != null) surface.setExpanded(!surface.expanded) else openWriting(source)
                }
            },
            onSwitch = { source ->
                if (root === dock && canSwitchLanguage(source)) chooseLanguage(source, typingLanguages.previous)
            },
            onHold = { source ->
                if (root === dock && canSwitchLanguage(source)) showLanguagePicker()
            },
        )
        candidateRow = SuzakuCandidateRow(
            dock, ::dispatchCandidate, ::selectPart, ::showFan, ::commitEditorCompletion, ::closeFan,
        )
        keyboardDrawer = root.findViewById(R.id.keyboardDrawer)
        grid = SuzakuCandidateGrid(dock, ::readGrid, ::chooseGrid, ::tap)
        keyboardRows.bind(dock, imeSettings.hapticFeedback)
        panelAnimator = SuzakuImePanelAnimator(imePanel, compactBubbleShell)
        bindDismissGestures(dock)
    }

    private fun ensureDrawer(mode: DrawerMode) {
        if (mode == DrawerMode.KEYBOARD) return
        val owner = drawers ?: SuzakuDrawerViews(
            dock.inflateDrawers(),
            ::bindHandwriting, ::bindClipboard, ::createDictation,
        ).also { drawers = it }
        if (mode == DrawerMode.STICKERS && stickers == null) configureStickers(owner)
    }

    private fun ownsDrawer(owner: SuzakuDrawerViews, mode: DrawerMode) =
        drawers === owner && drawerMode == mode && imePanelExpanded && !editorPolicy.secureInput

    private fun cancelDrawerInput() {
        drawers?.root?.cancelPendingInputEvents()
        when (drawerMode) {
            DrawerMode.STICKERS -> clearStickers()
            // stopListening can leave a final result pending after isListening turns false.
            DrawerMode.VOICE -> dictation?.cancel()
            DrawerMode.HANDWRITE -> drawers?.handwriting?.cancelPendingStroke()
            DrawerMode.CLIPBOARD -> clearClipboardPreview()
            else -> Unit
        }
    }

    private fun tap(view: View) {
        if (workspace == null && view.id != R.id.composePreview) forgetWriteCheck(finishSpelling = true)
        forgetPickerReturn()
        if (hiddenDraft != null || requestedHide != null) forgetHiddenDraft()
        SuzakuTouchFeedback.tap(view, imeSettings.hapticFeedback)
    }

    private fun inLocalPractice() = imePanelExpanded && drawerMode == DrawerMode.KEYBOARD &&
        !editorPolicy.secureInput && currentInputEditorInfo?.let {
            it.packageName == packageName && it.fieldId == R.id.practiceField &&
                it.imeOptions.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0
        } == true

    private fun canOpenChat() = nativeActive && editorPolicy.suggestionsEnabled &&
        !editorPolicy.secureInput && currentInputEditorInfo?.let {
            it.imeOptions.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) == 0
        } == true

    private fun ownsChat(owner: SuzakuChat) = chatBinding?.let {
        it.panel.chat === owner && canOpenChat() && imePanelExpanded && editor.owns(it.field, it.connection)
    } == true

    private fun ownsInlineDraft(draft: InlineDraft) = when (draft) {
        is SuzakuChat -> ownsChat(draft)
        is WritingDraft -> workspace?.let { it.draft === draft && ownsWriting(it) } == true
    }

    private fun clearDrawerDrafts() {
        cancelDrawerInput()
        dictation?.cancel()
        drawers?.handwriting?.clear()
        clearClipboardPreview()
        drawerMode = DrawerMode.KEYBOARD
        dock.setToolsVisible(false)
    }

    private fun retireTypingSurface() {
        grid?.offer(null)
        cancelEditRender()
        cancelKeyPresses(updateAutomaticShift = false)
        candidateRow.clear()
        clearDrawerDrafts()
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
        val original = nativeCandidates.snapshot()
        // A predicted next word is already in the app. Never import it or
        // ask the connection for the contents of the surrounding paragraph.
        val seed = if (nextWord == null) original.displayText else ""
        val field = editor.generation
        val saved = parked?.takeIf { it.field == field }
        val review = unreportedWrite?.takeIf {
            it.draft.field == field && it.connection === connection && seed.isEmpty()
        }?.draft
        val draft = review ?: saved?.draft ?: WritingDraft(
            field, saved?.languages ?: languages, imeSettings.numberRow, seed,
            canShareOriginal = smart?.canCarry(field, connection, seed) == true,
            confirmed = pinyin.confirmed,
        )
        parked = null
        shortPreview = smart?.bookmark()
        tap(source)
        mountWriting(draft, connection, original)
        // The warning belongs to this draft. A toast can outlive the
        // field and cover the next editor's keys or candidate list.
        if (review == null) smart?.resume(saved?.preview, connection, draft.seed)
    }

    private fun rebindWriting(old: WritingPanel) {
        if (workspace != null || !isInputViewShown || !canWrite() ||
            currentInputConnection !== old.connection || nativeCandidates.snapshot() != old.original) return
        old.draft.rebind(editor.generation)
        mountWriting(old.draft, old.connection, old.original)
    }

    private fun restoreWriting(saved: WritingHandoff) {
        val connection = currentInputConnection ?: return
        if (workspace != null || !isInputViewShown || !canWrite()) return
        val current = nativeCandidates.snapshot()
        // A nonempty app spelling returns only after restoreRotation has
        // verified its actual suffix and marked the original range again.
        if (current.displayText != saved.spelling) return
        saved.draft.rebind(editor.generation)
        if (saved.open) mountWriting(saved.draft, connection, current) else parked = WritingReturn.restored(saved.draft)
    }

    private fun mountWriting(draft: WritingDraft, connection: InputConnection, original: SuzakuImeRenderSnapshot) {
        typingHeight = dock.height
        retireTypingSurface()
        lateinit var panel: WritingPanel
        val review = unreportedWrite?.takeIf { it.draft === draft && it.connection === connection }
        val target = review?.attempt?.target
            ?: WritingTarget(selectionStart, selectionEnd, composingStart,
                if (nextWord == null) original.displayText.length else 0, draftOwner?.pendingEditCaret)
        panel = WritingPanel(dock, draft, connection, original, target,
            nextWord == null && draft.replacesOtherSpelling(original.displayText), { ownsWriting(panel) },
            { smart?.writingGrant }, ::tap, ::refreshImeUi, { parkWriting(panel) }, { insertWriting(panel) })
        workspace = panel
        review?.reopened = true
        keyboardRows.render(keyboardState.rows())
        refreshImeUi()
    }

    private fun followWritingReport(review: WritingCheck?, report: WritingAttempt.Report, position: Int) {
        if (review != null && report != WritingAttempt.Report.UNRELATED) {
            val caret = WritingTarget(position, position, -1, 0, null)
            workspace?.takeIf { it.draft === review.draft && ownsWriting(it) }?.followReport(caret)
            if (report == WritingAttempt.Report.EARLIER) {
                // The later revision is still unaccounted for. Keep Check
                // available, but never send anything in response to a report.
                review.attempt = review.attempt.afterEarlier(caret)
                review.attempt.expect(choiceUpdates, null)
            }
        }
        if (report != WritingAttempt.Report.EARLIER) forgetWriteCheck()
    }

    private fun forgetWriteCheck(finishSpelling: Boolean = false) {
        val pending = unreportedWrite ?: return
        unreportedWrite = null
        if (finishSpelling && pending.attempt.target.replacesSpelling && editor.owns(pending.draft.field, pending.connection)) {
            // A remote rejection can leave the old marked spelling in place.
            // End the mark before a fresh key can replace those letters.
            choiceUpdates.closePreviousSpelling()
            pending.connection.finishComposingText()
        }
        if (workspace == null && isInputViewShown) refreshImeUi()
    }

    private fun clearParked() {
        unreportedWrite = null
        parked = null
        shortPreview = null
    }

    private fun parkWriting(panel: WritingPanel) {
        if (!ownsWriting(panel)) return
        forgetWriteCheck(finishSpelling = true)
        if (!ownsWriting(panel)) return
        val quick = shortPreview
        parked = WritingReturn.capture(panel.draft, languages, smart?.bookmark())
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
        if (!ownsWriting(panel) || !panel.draft.canInsert || nativeCandidates.snapshot() != panel.original) return
        forgetRotation()
        // Record before dispatch so a synchronous callback can retire it.
        val prior = unreportedWrite?.takeIf { it.draft === panel.draft && it.connection === panel.connection }
        val attempt = WritingAttempt(panel.target, panel.draft.text.length, panel.draft.revision, prior?.attempt)
        val check = WritingCheck(panel.draft, panel.connection, attempt)
        unreportedWrite = check
        attempt.expect(choiceUpdates, draftOwner?.pendingEditCaret)
        val written = commitPreparedDraft(panel.connection, panel.draft.text)
        if (!ownsWriting(panel)) return
        if (!written) {
            if (unreportedWrite === check && check.attempt === attempt) {
                unreportedWrite = prior
                prior?.attempt?.expect(choiceUpdates, draftOwner?.pendingEditCaret)
            }
            Toast.makeText(this, R.string.writing_refused, Toast.LENGTH_SHORT).show()
            return
        }
        unreportedWrite?.draft?.awaitWriteReport()
        dismissWriting(render = false)
        nextWord = null
        pinyin = PinyinDraft.EMPTY
        composingStart = -1
        SuzakuNativeBridge.nativeClearMarkedText()
        refreshAutomaticShift()
        refreshImeUi()
    }

    private fun openChat() {
        val connection = currentInputConnection ?: return
        if (!canOpenChat() || !imePanelExpanded || chat != null || workspace != null) return
        val owner = SuzakuChat(languages, imeSettings.numberRow, readPreferences = settingsStore::snapshot,
            checkLevel = dock.checkLevelOnOpen)
        retireTypingSurface()
        val field = editor.generation
        val original = nativeCandidates.snapshot()
        val preview = smart?.bookmark()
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
        chatBinding = ChatBinding(surface, field, connection, original, preview)
        dock.mountAssistant(surface.root)
        keyboardRows.render(keyboardState.rows())
        if (BuildConfig.ASSISTANT_ONLINE) {
            owner.checking = true
            AssistantRequests.configured(applicationContext) { grant, typing ->
                if (ownsChat(owner)) {
                    owner.grant = grant
                    owner.typing = typing
                    owner.checking = false
                    chatPanel?.render()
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
        candidateRow.cancelPresses()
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
        val saved = chatBinding ?: return
        dismissChat()
        if (editor.owns(saved.field, saved.connection)) smart?.resume(saved.preview, saved.connection)
    }

    private fun dismissChat(render: Boolean = true) {
        val current = chatBinding ?: return
        chatBinding = null
        current.panel.chat.clear()
        retireTypingSurface()
        dock.unmountAssistant(current.panel.root)
        imePanel.findViewById<View>(R.id.drawerContainer).visibility = View.VISIBLE
        keyboardRows.render(keyboardState.rows())
        if (render) refreshImeUi()
    }

    private fun applyChat(owner: SuzakuChat, plan: ChatPlan) {
        if (!ownsChat(owner) || !isInputViewShown || owner.plan !== plan || owner.pending != 0L ||
            owner.dictation != null) return
        val binding = chatBinding ?: return
        val original = binding.original
        if (original != nativeCandidates.snapshot()) {
            dismissChat()
            return
        }
        // An accepted English word may leave a continuation in the engine.
        // It is already committed and is never a new editable draft.
        val seed = if (nextWord == null) original.displayText else ""
        val valid = when (plan) {
            is ChatPlan.Tune -> binding.panel.levelCurrent && owner.changesSettings(plan)
            is ChatPlan.Settings -> owner.changesSettings(plan) &&
                (plan !is KeyboardChange || owner.preferences == settingsStore.snapshot())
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
        val field = binding.field
        val connection = binding.connection
        val typing = owner.typing
        val sender = owner.grant
        val mark = binding.preview.takeIf { plan is KeyboardChange }
        dismissChat(render = false)
        if (!editor.owns(field, connection) || !canOpenChat()) return
        val applied = when (plan) {
            is KeyboardChange -> applyKeyboardChange(owner.preferences, plan)
            is ChatPlan.Tune -> typing != null && smart?.applyLevel(typing, plan.level, sender) == true
            is ChatPlan.Language -> {
                if (language != plan.language) setLanguage(languages.select(plan.language))
                language == plan.language
            }
            is ChatPlan.Page -> nativeCandidates.move(plan.delta)
            is ChatPlan.Replace -> replaceDraft(plan.text)
            is ChatPlan.Append -> replaceDraft(seed + plan.text)
            ChatPlan.Clear -> replaceDraft("")
        }
        if (editor.owns(field, connection)) {
            refreshImeUi()
            smart?.resume(mark, connection)
            when {
                !applied -> Toast.makeText(this, R.string.assistant_failed, Toast.LENGTH_SHORT).show()
                plan is KeyboardChange -> dock.showSettingsSaved()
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

    private fun useTool(source: View, tool: KeyboardTool) {
        grid?.close()
        if (tool != KeyboardTool.FOLD) {
            closeLanguagePicker()
            closeFan()
            tap(source)
        }
        when (tool) {
            KeyboardTool.PANEL -> openPanel()
            KeyboardTool.ASSISTANT -> if (chat == null) openChat() else returnFromChat()
            KeyboardTool.MORE -> if (drawerMode != DrawerMode.KEYBOARD) expandIme(DrawerMode.KEYBOARD)
                else dock.setToolsVisible(!source.isSelected, fromMore = true)
            KeyboardTool.KEYBOARD -> expandIme(DrawerMode.KEYBOARD)
            KeyboardTool.STICKERS -> if (editorPolicy.compositionEnabled && !editorPolicy.secureInput) {
                expandIme(DrawerMode.STICKERS)
            }
            KeyboardTool.VOICE -> if (!editorPolicy.secureInput) {
                expandIme(DrawerMode.VOICE)
                // Only a mic gesture starts listening. Rebuilding a drawer or
                // returning from permission setup never retries an utterance.
                if (canOpenChat() && dictation?.ready == true) listenOrStop()
            }
            KeyboardTool.HANDWRITE -> expandIme(DrawerMode.HANDWRITE)
            KeyboardTool.CLIPBOARD -> expandIme(DrawerMode.CLIPBOARD)
            KeyboardTool.SETTINGS -> if (chat == null) openPanel(Intent.ACTION_APPLICATION_PREFERENCES)
            KeyboardTool.HIDE -> hideTyping()
            KeyboardTool.FOLD -> if (workspace == null) {
                closeKeyPopups()
                collapseIme()
            }
        }
    }

    private fun bindDismissGestures(owner: SuzakuKeyboardDock) {
        owner.maySwipeToHide = {
            owner === dock && drawerMode == DrawerMode.KEYBOARD && chat == null && workspace == null &&
                fan == null && !choosingLanguage && smart?.starting != true
        }
        owner.hideKeyboard = {
            if (owner.maySwipeToHide?.invoke() == true) {
                tap(owner)
                hideTyping()
            }
        }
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

    private fun configureStickers(owner: SuzakuDrawerViews) {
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

    private fun listenOrStop() {
        val owner = drawers ?: return
        if (!ownsDrawer(owner, DrawerMode.VOICE) || !canOpenChat() || !isInputViewShown) return
        owner.dictation?.listenOrStop(typingLanguage)
    }

    private fun dictationTarget(): DictationTarget = when {
        !canOpenChat() -> if (currentInputEditorInfo?.let {
            it.packageName == packageName && it.fieldId == R.id.practiceField
        } == true) DictationTarget.PRACTICE else DictationTarget.BLOCKED
        chat != null -> DictationTarget.ASSISTANT
        literalPrefix().isNotEmpty() -> DictationTarget.APPEND
        else -> DictationTarget.INSERT
    }

    private fun createDictation(owner: SuzakuDrawerViews, drawer: View): SuzakuDictationPanel {
        return SuzakuDictationPanel(
            this, drawer, { ownsDrawer(owner, DrawerMode.VOICE) }, ::dictationTarget,
        ) { action ->
            if (!ownsDrawer(owner, DrawerMode.VOICE) || !isInputViewShown) return@SuzakuDictationPanel
            when (action) {
                DictationAction.LISTEN_OR_STOP -> listenOrStop()
                DictationAction.SETUP -> if (canOpenChat()) openPanel(VoiceSetup.ACTION)
                DictationAction.USE -> insertDictation(owner)
                DictationAction.CLOSE -> expandIme(DrawerMode.KEYBOARD)
            }
        }
    }

    private fun literalPrefix(): String =
        if (chat == null && nextWord == null && nativeActive && editorPolicy.compositionEnabled)
            SuzakuNativeBridge.nativeDisplayText() else ""

    private fun insertDictation(owner: SuzakuDrawerViews) {
        if (!ownsDrawer(owner, DrawerMode.VOICE) || !isInputViewShown || !canOpenChat()) return
        val panel = owner.dictation ?: return
        val transcript = panel.transcript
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
            val prefix = literalPrefix()
            forgetRotation()
            val written = commitDraft(connection, prefix.length, prefix + transcript)
            if (!editor.owns(field, connection) || !ownsDrawer(owner, DrawerMode.VOICE) || chat != null) return
            if (!written) {
                panel.showInsertFailure()
                return
            }
            nextWord = null
            finishSmartDraft()
        }
        expandIme(DrawerMode.KEYBOARD)
    }

    private fun bindHandwriting(owner: SuzakuDrawerViews, panel: SuzakuHandwritingPanel) {
        panel.bind(
            candidateRow.chips,
            field = { editor.generation.takeIf { ownsDrawer(owner, DrawerMode.HANDWRITE) } },
            onSelect = { seed -> selectHandwriting(owner, seed) },
            onApply = { seed -> commitHandwriting(owner, seed) },
        )
    }

    private fun selectHandwriting(owner: SuzakuDrawerViews, seed: String): Boolean {
        if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return false
        if (editorPolicy.compositionEnabled && chat == null) {
            if (!replaceDraft(seed) || !ownsDrawer(owner, DrawerMode.HANDWRITE)) return false
            refreshImeUi()
        }
        return true
    }

    private fun commitHandwriting(owner: SuzakuDrawerViews, seed: String) {
        if (!ownsDrawer(owner, DrawerMode.HANDWRITE)) return
        val field = editor.generation
        val assistant = chat
        if (assistant != null) {
            if (ownsChat(assistant) && assistant.type(seed)) {
                assistant.finishSegment()
                expandIme(DrawerMode.KEYBOARD)
            } else refreshImeUi()
            return
        }
        if (!selectHandwriting(owner, seed) || field != editor.generation) return
        if (editorPolicy.compositionEnabled) {
            if (!commitSelected(force = true)) return
        } else {
            val connection = currentInputConnection ?: return
            if (!connection.commitText(seed, 1) || !editor.owns(field, connection)) return
        }
        owner.handwriting?.committed()
        refreshImeUi()
    }

    private fun bindClipboard(owner: SuzakuDrawerViews, panel: SuzakuClipboardPanel) {
        panel.bind(
            dock.geometry.drawerHeight,
            onRefresh = { if (ownsDrawer(owner, DrawerMode.CLIPBOARD)) refreshClipboardDrawer() },
            onPaste = { if (ownsDrawer(owner, DrawerMode.CLIPBOARD)) pasteClipboard(owner) },
        )
        panel.clear(editorPolicy.secureInput)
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
        composeBar.updateHaptics(imeSettings.hapticFeedback)
        keyboardRows.updateHaptics(imeSettings.hapticFeedback)
    }

    private fun closeKeyPopups() {
        grid?.close()
        closeLanguagePicker()
        closeFan()
    }

    private fun cancelKeyPresses(updateAutomaticShift: Boolean = true) {
        closeKeyPopups()
        keyboardRows.cancelPresses(updateAutomaticShift)
    }

    private fun handleSoftKeyPress(view: View, key: SuzakuSoftKey) {
        // Both tap and forgetRotation can retire a span and repaint ✓ as
        // Send in this same call. Preserve what the user actually pressed.
        val finishOnly = key.action == SuzakuSoftKeyAction.ENTER &&
            (keyboardRows.confirming || hiddenDraft != null || queuedRotation != null)
        tap(view)
        forgetRotation()
        closeLanguagePicker()
        closeFan()
        inlineDraft?.let { draft ->
            if (!ownsInlineDraft(draft)) return
            val multiline = editorPolicy.inputType and InputType.TYPE_TEXT_FLAG_MULTI_LINE != 0
            when (draft.press(key, multiline)) {
                InlineDraft.AfterKey.SWITCH_INPUT_METHOD -> switchInputMethod()
                InlineDraft.AfterKey.REDRAW -> {
                    keyboardRows.render(keyboardState.rows())
                    refreshAfterEdit()
                }
            }
            return
        }
        var textChanged = false
        val effect = keyboardState.press(key)
        // Retire the batch before calling the editor. The other thumb can
        // lift before a remote editor acknowledges the edit, and a local
        // editor can supply its replacement synchronously.
        if (editorCompletions.isNotEmpty() && effect != SuzakuKeyboardEffect.KeysChanged &&
            effect != SuzakuKeyboardEffect.SwitchInputMethod
        ) editorCompletions = emptyList()
        when (effect) {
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
                    val connection = currentInputConnection ?: return
                    if (!commitSeparator(connection, effect.text)) return
                }
                textChanged = true
            }
            SuzakuKeyboardEffect.Backspace -> {
                deleteLastCharacter()
                textChanged = true
            }
            SuzakuKeyboardEffect.Enter -> {
                handleEnter(finishOnly)
                textChanged = true
            }
            SuzakuKeyboardEffect.Space -> {
                if (hasDraft()) {
                    appendCharacter(" ")
                } else {
                    val connection = currentInputConnection ?: return discardNextWord()
                    // A local editor can report the caret synchronously from
                    // commitText. Register the expected move before delivery.
                    val continuation = nextWord?.afterSpace()
                    if (continuation == null) {
                        discardNextWord()
                    } else {
                        nextWord = continuation
                    }
                    if (!commitSeparator(connection, " ")) return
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

    private fun switchInputMethod(choose: Boolean = false) {
        cancelKeyPresses()
        candidateRow.cancelPresses()
        // onWindowHidden/onFinishInput own teardown. A declined handoff must
        // not erase the assistant message or commit the current suggestion.
        if (choose) openKeyboardPicker() else SuzakuImeHandoff.previous(this, ::openKeyboardPicker)
    }

    private fun openKeyboardPicker() {
        pickerRequested = Build.VERSION.SDK_INT >= 30 && chat == null && workspace == null &&
            nextWord == null && editorPolicy.compositionEnabled && hasDraft() &&
            currentInputEditorInfo?.imeOptions?.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) == 0
        SuzakuImeHandoff.picker(this)
    }

    private fun forgetPickerReturn() {
        pickerRequested = false
        if (pickerReturn != null) {
            pickerReturn = null
            rotationHandler.removeCallbacks(expirePickerReturn)
        }
    }

    override fun onUnbindInput() {
        forgetPickerReturn()
        super.onUnbindInput()
    }

    private fun handleEnter(finishOnly: Boolean) {
        // Finishing a draft must never double as pressing Send or Next.
        if (hasDraft()) {
            when (val first = keyboardRows.enterChoice()) {
                is SmartChoices -> useSmartChoice(dock, first, first.labels.first())
                is CandidateRenderState -> if (smart?.hybrid == true && first === candidateRow.page) {
                    commitSelected(force = true, candidate = first.choose(0))
                }
                else -> commitSelected(force = true)
            }
            return
        }
        // A coalesced edit may still be showing the check mark.
        if (finishOnly || keyboardRows.confirming) return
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
        inlineDraft?.let {
            if (ownsInlineDraft(it)) it.backspace()
            return
        }
        val current = if (editorPolicy.compositionEnabled) SuzakuNativeBridge.nativeDisplayText() else ""
        if (current.isEmpty()) {
            discardNextWord()
            val connection = currentInputConnection ?: return
            val field = editor.generation
            if (nativeActive && editorPolicy.compositionEnabled) {
                choiceUpdates.erase(selectionStart, selectionEnd)
            }
            if (editorHasSelection) {
                // deleteSurroundingText skips the selection and can erase
                // its neighbour. Never fall back to that on a refused edit.
                val written = connection.commitText("", 1)
                if (!editor.owns(field, connection)) return
                if (!written) choiceUpdates.clear()
                keyboardRows.finishDraftPresses()
            } else {
                keyboardRows.expectHostDeletion()
                if (!connection.deleteSurroundingTextInCodePoints(1, 0) && editor.owns(field, connection)) {
                    choiceUpdates.clear()
                    keyboardRows.finishDraftPresses()
                }
            }
            return
        }

        val undo = pinyin.reversal(editor.generation, current, smart?.usesModel == true)
        if (undo != null) {
            keyboardRows.finishDraftPresses()
            replaceDraft(undo.before, typedBefore = current, selection = undo.prior, reuse = undo.answer)
            // A refusal is not permission to erase a character instead.
            return
        }
        replaceDraft(dropLastTextElement(current), typedBefore = current)
    }

    private fun hasDraft() =
        nativeActive && SuzakuNativeBridge.nativeDisplayText().isNotEmpty()

    // Only set between a successful chip commit and the next composition.
    private fun discardNextWord() {
        if (nextWord == null) return
        // Prediction can end before the editor reports our last replacement.
        nextWord = null
        SuzakuNativeBridge.nativeClearMarkedText()
    }

    private fun commitSeparator(connection: InputConnection, value: String): Boolean {
        val field = editor.generation
        if (editorPolicy.compositionEnabled && !editorHasSelection && value.length == 1) {
            choiceUpdates.separator(editorCaret)
        } else {
            choiceUpdates.clear()
        }
        val written = connection.commitText(value, 1)
        if (!editor.owns(field, connection)) return false
        if (!written) {
            choiceUpdates.clear()
            discardNextWord()
        }
        return true
    }

    // Only edits write to the editor. A redraw or a language switch must not
    // reinsert text at a new cursor position or clear an unrelated selection.
    private fun replaceDraft(
        text: String, typing: Boolean = false, typedBefore: String? = null,
        selection: PinyinDraft? = null, reuse: SmartKeyboard.Bookmark? = null,
    ): Boolean {
        if (chat != null || workspace != null) return false
        forgetRotation()
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.compositionEnabled) return false
        if (text.isEmpty() || typedBefore == null) smart?.clear()
        if (!typing || nextWord?.needsSpace == true) discardNextWord()
        val field = editor.generation
        if (text.isEmpty()) {
            val before = typedBefore ?: SuzakuNativeBridge.nativeDisplayText()
            if (before.isNotEmpty() && commitDraft(connection, before.length, "") && editor.owns(field, connection)) {
                composingStart = -1
                pinyin = PinyinDraft.EMPTY
                SuzakuNativeBridge.nativeClearMarkedText()
                keyboardRows.finishDraftPresses()
                return true
            }
            return false
        }
        // Consume the one-shot choice before the editor can acknowledge
        // the first letter. That cursor move belongs to the new draft.
        val continuing = nextWord != null
        nextWord = null
        // Register before dispatch. A synchronous selection callback is
        // already a report and must clear the pending caret.
        draftOwner?.pendingEditCaret = editorCaret
        writingDraft = true
        val written = try {
            connection.setComposingText(text, 1)
        } finally {
            writingDraft = false
        }
        if (!editor.owns(field, connection)) return false
        if (written) {
            val accepted = SuzakuNativeBridge.nativeReplaceMarkedText(text)
            pinyin = if (accepted) selection ?: pinyin.edited(typedBefore, text) else PinyinDraft.EMPTY
            if (accepted && typedBefore != null) {
                smart?.edit(field, connection, language.code, typedBefore, text, typing, pinyin.confirmed, reuse)
            } else smart?.clear()
            return accepted
        }
        draftOwner?.pendingEditCaret = null
        if (selection == null) smart?.clear()
        if (continuing) {
            choiceUpdates.clear()
            SuzakuNativeBridge.nativeClearMarkedText()
        }
        return false
    }

    // Read only in response to opening, refreshing or explicitly pasting.
    // A preview limits what is on screen, never what has to match on Paste.
    private fun currentClip(): SuzakuClipboardEntry = runCatching {
        val sample = if (BuildConfig.DEBUG) (applicationContext as? ClipboardPreview)?.sampleClipboard else null
        val clip = if (sample != null) sample() else getSystemService(ClipboardManager::class.java).primaryClip
        SuzakuClipboardEntry.read(clip)
    }.getOrElse { SuzakuClipboardEntry.read(null) }

    private fun refreshClipboardDrawer() {
        val owner = drawers ?: return
        val panel = owner.clipboard ?: return
        if (!ownsDrawer(owner, DrawerMode.CLIPBOARD) || chat != null) return
        val field = editor.generation
        val entry = currentClip()
        if (field != editor.generation || !ownsDrawer(owner, DrawerMode.CLIPBOARD)) return
        panel.show(entry.snapshot, entry.stamp)
    }

    private fun pasteClipboard(owner: SuzakuDrawerViews) {
        val panel = owner.clipboard ?: return
        if (chat != null || !isInputViewShown || !panel.canPaste) return
        val field = editor.generation
        val connection = currentInputConnection ?: return
        fun stillHere() = editor.owns(field, connection) && ownsDrawer(owner, DrawerMode.CLIPBOARD)
        val shown = panel.stamp ?: return
        val entry = currentClip()
        if (!stillHere() || panel.stamp !== shown) return
        if (!shown.matches(entry.stamp)) {
            panel.show(entry.snapshot, entry.stamp, changed = true)
            return
        }
        val text = entry.text ?: return
        // Inserting text is one edit. Do not choose a conversion behind the
        // drawer, nor finish the spelling before the editor accepts the paste.
        val prefix = literalPrefix()
        forgetRotation()
        val pasted = commitDraft(connection, prefix.length, prefix + text)
        if (!stillHere()) return
        if (pasted) {
            nextWord = null
            editorCompletions = emptyList()
            finishSmartDraft()
        }
        panel.showResult(pasted)
        refreshImeUi()
    }

    private fun clearClipboardPreview() {
        drawers?.clipboard?.clear(editorPolicy.secureInput)
    }

    private fun resetKeyboardForEditor(attribute: EditorInfo?) {
        editorPolicy = SuzakuEditorPolicy.from(
            inputType = attribute?.inputType ?: InputType.TYPE_CLASS_TEXT,
            imeOptions = attribute?.imeOptions ?: EditorInfo.IME_ACTION_NONE,
        )
        if (!editorPolicy.editorCompletionsEnabled) {
            editorCompletions = emptyList()
        }
        // At the start of a paragraph Android can report CAP_MODE_WORDS
        // even for a sentence-only editor. Use its initial decision directly.
        val capitalize = useAutomaticShift() && editorPolicy.capitalizationFlags != 0 &&
            attribute != null && attribute.initialCapsMode != 0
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

    private fun refreshAutomaticShift() {
        cursorCaps.cancel()
        if (chat != null || workspace != null || !useAutomaticShift() ||
            !applicationKeyboard.acceptsAutomaticShift
        ) return
        val flags = editorPolicy.capitalizationFlags
        val connection = currentInputConnection ?: return
        val field = editor.generation
        fun update(capitalize: Boolean) {
            if (editor.owns(field, connection) && chat == null && workspace == null &&
                useAutomaticShift() && applicationKeyboard.applyAutomaticShift(capitalize) && keyboardRows.bound
            ) keyboardRows.render(applicationKeyboard.rows())
        }
        when {
            flags == 0 -> update(false)
            flags and InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS != 0 -> update(true)
            else -> cursorCaps.request({ connection.getCursorCapsMode(flags) }, ::update)
        }
    }

    // Apply every edit to the editor and engine immediately. If the previous
    // strip still awaits layout, bind the latest rows once on the next loop
    // turn. Never delay the first draft, extend the wait or queue text.
    private fun refreshAfterEdit() {
        grid?.close()
        closeFan()
        if (editRenderPending) return
        if (nativeActive && candidateRow.awaitingLayout) {
            editRenderPending = dock.post(renderLatestEdit)
            if (editRenderPending) {
                // A second edit can restore the exact same spelling before
                // the next frame. The old press still belongs to an earlier edit.
                candidateRow.cancelPresses()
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
        val activeDraft = inlineDraft
        if (holdingRotationPage && queuedRotation != null && activeDraft == null) return
        holdingRotationPage = false
        // The AI lane needs the live spelling, not a JNI array of hidden
        // local labels. Read the full page only when it can be presented.
        val snapshot = when {
            !nativeActive -> SuzakuImeRenderSnapshot.EMPTY
            activeDraft != null -> activeDraft.snapshot
            smart?.modelOnly == true -> null
            else -> nativeCandidates.snapshot()
        }
        val spelling = snapshot?.displayText ?: SuzakuNativeBridge.nativeDisplayText()
        keyboardRows.showDraftConfirmation(activeDraft == null &&
            (spelling.isNotEmpty() || hiddenDraft != null))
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
        val action = when {
            owner != null -> SuzakuComposeBar.Action.CHAT
            panel != null || !canWrite() -> SuzakuComposeBar.Action.NONE
            unreportedWrite != null -> SuzakuComposeBar.Action.CHECK
            parked?.draft != null -> SuzakuComposeBar.Action.RESUME
            else -> SuzakuComposeBar.Action.WRITE
        }
        composeBar.render(preview, action, typingLanguages, editorPolicy.compositionEnabled,
            hint = (owner?.text ?: spelling).isEmpty())
        // Keep Back under the same thumb when the first assistant suggestion
        // appears, and when the last one is erased.
        dock.showCandidateBar(owner == null || drawerMode == DrawerMode.KEYBOARD)
        val hasActivity = if (smart?.modelOnly == true) {
            if (candidateRow.page != null) {
                if (fan?.target is CandidateRenderState) closeFan()
                candidateRow.clear()
            }
            spelling.isNotEmpty()
        } else {
            // show() may have just changed sources, e.g. on entering a
            // local-only field. Bind the real current page in the same turn.
            val candidates = CandidateRenderState.present(
                snapshot ?: nativeCandidates.snapshot(), editor.generation, typingLanguage.code,
                secure = editorPolicy.secureInput,
                compositionEnabled = editorPolicy.compositionEnabled,
                editorLabels = if (editorPolicy.editorCompletionsEnabled) {
                    editorCompletions.map(::editorCompletionLabel)
                } else null,
                confirmed = pinyin.confirmed.takeIf {
                    activeDraft == null && drawerMode == DrawerMode.KEYBOARD && nextWord == null
                },
            )
            candidateRow.render(candidates, if (candidates.mode == CandidateRenderMode.EMPTY) emptyHint() else 0,
                alongside = smart?.hybrid == true, lead = smart?.foldedLead)
            candidates.hasActivity
        }
        setVisibilityIfChanged(compactBubbleDot, if (hasActivity) View.VISIBLE else View.GONE)
        syncGrid()
        refreshDrawerVisibility()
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

    private fun handlesBack() = smart?.starting == true || choosingLanguage || grid?.open == true ||
        fan != null || chat != null || stickers != null || workspace != null

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode != KeyEvent.KEYCODE_BACK || !handlesBack()) return super.onKeyDown(keyCode, event)
        if (event.repeatCount == 0) event.startTracking()
        return true
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode != KeyEvent.KEYCODE_BACK) return super.onKeyUp(keyCode, event)
        if (!handlesBack()) {
            // Let Android own the Back transition. Match its tracked release,
            // never a cancelled edge gesture or a Back that closes a subpanel.
            if (event.isTracking && !event.isCanceled && isInputViewShown && imePanelExpanded &&
                drawerMode == DrawerMode.KEYBOARD
            ) prepareTypingHide()
            return super.onKeyUp(keyCode, event)
        }
        if (!event.isCanceled) when {
            smart?.starting == true -> smart?.dismissApproval()
            choosingLanguage -> closeLanguagePicker()
            grid?.open == true -> grid?.close()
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

    private fun gridSource(): FanSource? {
        if (!imePanelExpanded || !nativeActive || drawerMode != DrawerMode.KEYBOARD ||
            inlineDraft != null || !editorPolicy.compositionEnabled || editorPolicy.secureInput ||
            editRenderPending || holdingRotationPage
        ) return null
        if (smart?.modelOnly == true) return smart?.expandable?.takeIf { it.buttons.size > 1 }
        return candidateRow.page?.takeIf {
            it.mode == CandidateRenderMode.NATIVE &&
                (smart?.hybrid == true || it.showPager || it.items.size > 1 || it.labels.size > 1) ||
                hybridAnswer(it) != null
        }
    }

    private fun hybridAnswer(local: CandidateRenderState): SmartChoices? =
        smart?.expandable?.takeIf { smart?.hybrid == true && HybridCandidates.matches(local, it) }

    private fun syncGrid() {
        if (grid == null) return
        if (smart?.hybrid == true) candidateRow.showLead(smart?.foldedLead)
        grid?.offer(gridSource())
    }

    private fun ownsGrid(source: FanSource): Boolean {
        val connection = currentInputConnection ?: return false
        if (!canUseCandidate(dock) || !isInputViewShown || fan != null || choosingLanguage ||
            source !== gridSource() || !editor.owns(editor.generation, connection)
        ) return false
        return when (source) {
            is CandidateRenderState -> source.field == editor.generation && source.language == language.code
            is SmartChoices -> smart?.accepts(source) == true
            else -> false
        }
    }

    private fun readGrid(source: FanSource): List<ExpandedChoice> {
        if (!ownsGrid(source)) return emptyList()
        cancelKeyPresses()
        candidateRow.cancelPresses()
        if (!ownsGrid(source)) return emptyList()
        return when (source) {
            is CandidateRenderState -> {
                val local = nativeCandidates.expanded(source).flatMap(ExpandedChoice::local)
                HybridCandidates.expanded(local, hybridAnswer(source))
            }
            is SmartChoices -> ExpandedChoice.smart(source)
            else -> emptyList()
        }
    }

    private fun chooseGrid(source: FanSource, choice: ExpandedChoice, review: Boolean) {
        if (!ownsGrid(source)) return
        val model = choice.source as? SmartChoices
        if (model != null) {
            if (source !== model && (source !is CandidateRenderState || hybridAnswer(source) !== model)) return
            when {
                choice.step != null -> selectPart(dock, model, choice.step)
                review -> reviewSmart(dock, model, choice.slot)
                else -> chooseSmart(dock, model, choice.slot)
            }
            return
        }
        val expected = choice.source as? CandidateRenderState ?: return
        if (source !is CandidateRenderState) return
        // Browse without mutation. Only a deliberate cross-page pick may
        // navigate, then the full destination is checked again before use.
        if (expected !== source) {
            val turn = source.turnPage(expected.page - source.page) ?: return
            if (!nativeCandidates.turn(turn)) return
            refreshImeUi()
        }
        val live = candidateRow.page ?: return
        if (!expected.sameTargets(live) || !ownsGrid(live) || !live.matches(nativeCandidates.snapshot())) return
        if (choice.step != null) {
            val step = live.parts.steps.firstOrNull { it == choice.step } ?: return
            selectPart(dock, live, step)
        } else {
            val intent = live.choose(choice.slot) ?: return
            if (review) showFan(dock, live, CandidateItem(intent.text, listOf(choice.slot), preview = true))
            else dispatchCandidate(dock, intent)
        }
    }

    private fun showFan(source: View, page: CandidateRenderState, item: CandidateItem) {
        val connection = currentInputConnection ?: return
        if (!canUseCandidate(source) || !nativeActive || !editorPolicy.compositionEnabled ||
            page !== candidateRow.page || page.field != editor.generation ||
            page.language != typingLanguage.code || !page.matches(workspace?.draft?.snapshot ?: chat?.snapshot ?: nativeCandidates.snapshot())
        ) return
        openFan(source, page, item, { page === candidateRow.page && editor.owns(page.field, connection) }) { root, slot ->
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

    /** A step edits the single composing span. It must never commit a prefix
     * and then make a second, potentially cross-editor write for the tail. */
    private fun selectPart(source: View, page: FanSource, step: PinyinStep) {
        if (!canUseCandidate(source) || !isInputViewShown || !nativeActive ||
            !editorPolicy.compositionEnabled || editorHasSelection || language != SuzakuInputLanguage.CHINESE ||
            inlineDraft != null || nextWord != null || drawerMode != DrawerMode.KEYBOARD || fan != null
        ) return
        val field = editor.generation
        val before = SuzakuNativeBridge.nativeDisplayText()
        val answer = when (page) {
            is CandidateRenderState -> {
                if (smart?.modelOnly == true || page !== candidateRow.page || page.field != field ||
                    page.language != language.code || page.confirmed != pinyin.confirmed ||
                    page.parts.steps.none { it === step } || !page.matches(nativeCandidates.snapshot())
                ) return
                if (smart?.hybrid == true) smart?.bookmark()?.takeIf {
                    it.draft.field == field && it.draft.spelling == before && it.draft.language == language.code
                } ?: return else null
            }
            is SmartChoices -> {
                val model = smart ?: return
                if (!model.usesModel || !model.accepts(page) || page.buttons.none { it.step === step }) return
                model.bookmark()?.takeIf { it.draft === page.draft } ?: return
            }
            else -> return
        }
        val next = pinyin.accept(field, before, step, answer)
        closeLanguagePicker()
        keyboardRows.finishDraftPresses()
        if (replaceDraft(step.spelling, typedBefore = before, selection = next, reuse = answer)) tap(source)
        refreshImeUi()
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
        if (!commitDraft(connection, choices.draft.spelling.length, text) ||
            !editor.owns(choices.draft.field, connection)
        ) return false
        finishSmartDraft()
        refreshImeUi()
        return true
    }

    // A fast following letter may be composing by the time Android reports
    // this exact replacement. Register it before entering the host, which
    // may also report the change synchronously. Keep no text in this guard.
    private fun commitDraft(connection: InputConnection, previousLength: Int, replacement: String): Boolean {
        choiceUpdates.replace(composingStart, previousLength, replacement.length)
        return commitPreparedDraft(connection, replacement, endInlineSpelling = previousLength > 0)
    }

    private fun commitPreparedDraft(
        connection: InputConnection, replacement: String, endInlineSpelling: Boolean = false,
    ): Boolean {
        val field = editor.generation
        val written = connection.commitText(replacement, 1)
        if (!editor.owns(field, connection)) return false
        if (!written) {
            choiceUpdates.clear()
        } else if (endInlineSpelling) {
            // Dispatch can succeed even if the app later rejects the replacement.
            // Close the old mark *after* the request so the next key cannot
            // replace the rejected spelling. Write keeps its own Check window.
            choiceUpdates.closePreviousSpelling()
            connection.finishComposingText()
        }
        return written
    }

    private fun finishSmartDraft() {
        pinyin = PinyinDraft.EMPTY
        smart?.clear()
        composingStart = -1
        SuzakuNativeBridge.nativeClearMarkedText()
        keyboardRows.finishDraftPresses()
        drawers?.handwriting?.forgetSelection()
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
        candidateRow.cancelPresses()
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
        val reviewHeight = if (useDrawer) height else opened.heightFor(imePanel.width, height)
        imePanel.addView(opened.root, 0, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, reviewHeight))
        tap(source)
    }

    private fun canUseCandidate(source: View) = imePanelExpanded && !editRenderPending && !holdingRotationPage &&
        source.isEnabled && source.isAttachedToWindow && source.isShown

    private fun dispatchCandidate(source: View, intent: CandidateIntent) {
        val target = intent.target
        if (!canUseCandidate(source) || !nativeActive || !editorPolicy.compositionEnabled ||
            target !== candidateRow.page || target.field != editor.generation ||
            target.language != typingLanguage.code
        ) return
        forgetRotation()
        closeLanguagePicker()
        val accepted = inlineDraft?.let { ownsInlineDraft(it) && it.candidate(intent) } ?: when (intent) {
            is CandidateIntent.Choose -> commitSelected(force = true, candidate = intent)
            is CandidateIntent.TurnPage -> nativeCandidates.turn(intent)
        }
        if (accepted) tap(source)
        refreshImeUi()
    }

    private fun refreshDrawerVisibility() {
        if (editorPolicy.secureInput) drawerMode = DrawerMode.KEYBOARD
        toolbar.render(drawerMode, editorPolicy, chat != null)
        val typing = drawerMode == DrawerMode.KEYBOARD
        setVisibilityIfChanged(keyboardDrawer, when {
            !typing -> View.GONE
            grid?.open == true -> View.INVISIBLE
            else -> View.VISIBLE
        })
        val panels = drawers ?: return
        panels.show(drawerMode)
        when (drawerMode) {
            DrawerMode.VOICE -> dictation?.render()
            DrawerMode.HANDWRITE -> panels.handwriting?.render(chat != null)
            else -> Unit
        }
    }

    private fun emptyHint() = when {
        chat?.plan is KeyboardChange -> R.string.keyboard_change_scope
        unreportedWrite != null || workspace?.draft?.checkBeforeWritingAgain == true -> R.string.writing_check_notice
        workspace != null -> R.string.writing_notice
        !editorPolicy.conversionOnly -> R.string.candidate_empty
        language == SuzakuInputLanguage.ENGLISH -> R.string.candidate_switch_to_convert
        language == SuzakuInputLanguage.CHINESE -> R.string.candidate_pinyin_only
        else -> R.string.candidate_romaji_only
    }

    private fun editorCompletionLabel(completion: CompletionInfo): String =
        completion.label
            ?.toString()
            ?.takeIf { it.isNotBlank() }
            ?: completion.text.toString()

    private fun commitEditorCompletion(source: View, page: CandidateRenderState, index: Int) {
        if (!canUseCandidate(source) || page !== candidateRow.page || page.field != editor.generation ||
            !editorPolicy.editorCompletionsEnabled || editorPolicy.secureInput
        ) return
        val choices = editorCompletions
        val completion = choices.getOrNull(index) ?: return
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

    private fun commitSelected(force: Boolean, candidate: CandidateIntent.Choose? = null): Boolean {
        if (workspace != null) return false
        chat?.let {
            return ownsChat(it) && (if (candidate != null) it.candidate(candidate) else it.finishSegment())
        }
        val connection = currentInputConnection ?: return false
        if (!editorPolicy.compositionEnabled) return false
        val field = editor.generation
        val start = composingStart
        val original = candidate?.target?.spelling ?: SuzakuNativeBridge.nativeDisplayText()
        // With the AI lane visible, a hidden local first choice is never
        // implicit. Keep the existing composing span exactly as typed.
        if (candidate == null && smart?.usesModel == true) {
            choiceUpdates.replace(start, original.length, original.length)
            val finished = connection.finishComposingText()
            if (!editor.owns(field, connection)) return false
            if (!finished) {
                choiceUpdates.clear()
                return false
            }
            finishSmartDraft()
            return true
        }
        val text = nativeCandidates.take(force, candidate) ?: return false
        smart?.clear()
        choiceUpdates.replace(start, original.length, text.length)
        composingStart = -1
        if (candidate != null) {
            val choice = if (editorPolicy.suggestionsEnabled) {
                SuzakuNextWord.afterChoice(start, text.length, language)
            } else null
            nextWord = choice
            if (choice == null) SuzakuNativeBridge.nativeClearMarkedText()
        }
        // commitText replaces the composing region. Finishing it first would
        // keep the phonetic spelling and append the conversion a second time.
        val written = text.isNotEmpty() &&
            commitPreparedDraft(connection, text, endInlineSpelling = original.isNotEmpty())
        if (!editor.owns(field, connection)) return false
        if (!written) {
            choiceUpdates.clear()
            nextWord = null
            composingStart = start
            SuzakuNativeBridge.nativeClearMarkedText()
            SuzakuNativeBridge.nativeReplaceMarkedText(original)
            return false
        }
        pinyin = PinyinDraft.EMPTY
        keyboardRows.finishDraftPresses()
        drawers?.handwriting?.forgetSelection()
        refreshAutomaticShift()
        return true
    }

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    private fun refreshPanelVisibility() {
        panelAnimator.sync(imePanelExpanded)
    }

    private fun expandIme(mode: DrawerMode) {
        if (workspace != null) return
        if (chat != null && mode == DrawerMode.CLIPBOARD) return
        chatPanel?.setExpanded(false)
        cancelKeyPresses()
        val next = if (editorPolicy.secureInput) DrawerMode.KEYBOARD else mode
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

    private fun hideTyping() {
        if (!isInputViewShown || !imePanelExpanded || workspace != null) return
        prepareTypingHide()
        requestHideSelf(0)
    }

    private fun prepareTypingHide() {
        cancelKeyPresses()
        candidateRow.cancelPresses()
        forgetHiddenDraft()
        if (nativeActive && chat == null && nextWord == null &&
            currentInputEditorInfo?.imeOptions?.and(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) == 0
        ) {
            captureDraft(forHide = true)?.let {
                requestedHide = SuzakuHiddenDraft(it.draft, it.choices, draftOwner?.pendingEditCaret)
                rotationHandler.postDelayed(expireHideRequest, SuzakuRotationDraft.LIFETIME_MS)
            }
        }
        smart?.clear()
    }

    private fun matchesHiddenOwner(saved: SuzakuHiddenDraft): Boolean {
        val info = currentInputEditorInfo ?: return false
        val caret = editorCaret ?: return false
        return nativeActive && editorPolicy.compositionEnabled && saved.canKeepAt(caret) &&
            saved.draft.sameOwner(draftField(info), language)
    }

    private fun forgetHiddenDraft(finish: Boolean = true) {
        if (requestedHide != null) {
            requestedHide = null
            rotationHandler.removeCallbacks(expireHideRequest)
        }
        val saved = hiddenDraft ?: return
        hiddenDraft = null
        saved.cancel()
        if (finish && matchesHiddenOwner(saved)) {
            // A key can land before the app answers the anchor request. Keep
            // the old spelling as literal text. Its delayed acknowledgement
            // of a closed span must not cancel the new key's span.
            val caret = saved.draft.end
            choiceUpdates.close(editorCaret, caret)
            if (currentInputConnection?.finishComposingText() != true) choiceUpdates.clear()
        }
        if (isInputViewShown && !hasDraft()) keyboardRows.showDraftConfirmation(false)
    }

    override fun onUpdateCursorAnchorInfo(cursorAnchorInfo: CursorAnchorInfo?) {
        val saved = hiddenDraft ?: return
        // Ignore notifications that were already in flight before reopening.
        if (!saved.checking) return
        val connection = currentInputConnection
        if (connection == null || !isInputViewShown || !matchesHiddenOwner(saved) ||
            cursorAnchorInfo == null || !saved.matches(cursorAnchorInfo) ||
            !SuzakuNativeBridge.nativeReplaceMarkedText(saved.draft.spelling)
        ) return forgetHiddenDraft()
        forgetHiddenDraft(finish = false)
        selectionStart = cursorAnchorInfo.selectionStart
        selectionEnd = cursorAnchorInfo.selectionEnd
        composingStart = saved.draft.start
        restorePinyin(saved.draft.pinyin, saved.draft.spelling)
        if (saved.draft.page > 0) nativeCandidates.move(saved.draft.page)
        saved.choices?.let { smart?.resumeQuickDraft(it, connection, editor.generation) }
        refreshImeUi()
    }

    private fun collapseIme() {
        if (workspace != null) return
        dock.clearSettingsNotice()
        dismissChat()
        smart?.show(false)
        candidateRow.cancelPresses()
        cancelKeyPresses()
        cancelDrawerInput()
        clearClipboardPreview()
        val wasExpanded = imePanelExpanded
        imePanelExpanded = false
        foldedEditor = FoldedEditor(currentInputBinding?.connectionToken, currentInputEditorInfo?.fieldId)
        dock.foldedPosition = initialPosition()
        SuzakuBubbleService.folded(this, true)
        if (wasExpanded) panelAnimator.collapse()
        else refreshPanelVisibility()
        dictation?.hideMeter()
    }
}
