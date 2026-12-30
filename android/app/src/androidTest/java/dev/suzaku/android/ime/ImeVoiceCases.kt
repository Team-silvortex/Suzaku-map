package dev.suzaku.android.ime

import android.content.ContextWrapper
import android.content.Intent
import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.graphics.RectF
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inputmethod.BaseInputConnection
import android.widget.EditText
import android.widget.ScrollView
import android.widget.TextView
import java.util.concurrent.TimeUnit

private fun ImeTestSession.openVoiceTool() {
    showTool(R.id.toolVoice)
    click("toolVoice")
    await("dictation drawer") { imeView("voicePrivacyHint") != null }
}

private fun ImeTestSession.expectDictationActions(label: Int) {
    expectUnclipped(R.id.voiceStatus, R.id.voiceClearButton, R.id.voiceUseTranscriptButton, R.id.voiceListenButton)
    val cancel = bounds(R.id.voiceClearButton)
    val insert = bounds(R.id.voiceUseTranscriptButton)
    val listen = bounds(R.id.voiceListenButton)
    val rtl = screen.resources.configuration.layoutDirection == View.LAYOUT_DIRECTION_RTL
    val (left, right) = if (rtl) listen to cancel else cancel to listen
    check(left.right <= insert.left && insert.right <= right.left &&
        insert.width() > maxOf(left.width(), right.width())) {
        "Keep the wider insert action between Cancel and Listen"
    }
    check(imeView("voiceUseTranscriptButton")?.text?.toString() == captions.getString(label))
}

internal fun ImeTestSession.homeShortcutsOpenOnlyTheRequestedToolAndNeverRecordTheLocalExercise() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val home = instrumentation.startActivitySync(
        Intent(context, SuzakuPanelActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    ) as SuzakuPanelActivity
    try {
        app.speech = sample
        val local = home.findViewById<EditText>(R.id.practiceField)
        val practice = home.findViewById<EditText>(R.id.assistantPractice)
        val assistant = home.findViewById<TextView>(R.id.homeAssistant)
        val voice = home.findViewById<TextView>(R.id.homeVoice)
        await("home assistant and voice actions") { onMain {
            home.hasWindowFocus() && assistant.isShown && voice.isShown && assistant.isLaidOut &&
                voice.isLaidOut && assistant.text == home.getString(R.string.assistant_home)
        } }
        focus(local, R.string.candidate_empty)
        type("hi")
        expect(local, "hi", 0)
        openVoiceTool()
        check(imeView("voiceListenButton")?.isEnabled == false)
        check(imeView("voicePrivacyHint")?.text == captions.getString(R.string.voice_local_practice))
        check(imeView("toolAssistant") == null && sample.languages.isEmpty())
        onMain {
            focusedEditor = practice
            check(assistant.performClick())
        }
        expectChat(captions.getString(R.string.assistant_compose))
        expect(practice, "")
        check(onMain { local.text.toString() == "hi" } && sample.languages.isEmpty())
        click("toolAssistant")
        // A replay without a fresh tap is inert, even on the matching field.
        onMain { inputService().onAppPrivateCommand(PracticeTool.SHOW, null) }
        check(imeView("assistantPanel") == null)
        onMain { check(assistant.performClick()) }
        expectChat(captions.getString(R.string.assistant_compose))
        click("toolAssistant")
        onMain { check(voice.performClick()) }
        await("voice shortcut on the same editor") { imeView("voiceListenButton")?.isEnabled == true }
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        check(imeView("voiceCommitButton") == null)
        check(sample.languages.isEmpty())
        click("inputLanguage")
        expectLanguage("中")
        check(sample.languages.isEmpty())
        click("voiceListenButton")
        check(sample.languages == listOf("zh-CN"))
        val retired = onMain { sample.listener }
        focus(local, R.string.candidate_empty)
        onMain { retired.onResults(sample.words("late")) }
        check(sample.cancelled == 1 && sample.closed == 1)
        check(imeView("assistantPanel") == null && imeView("voiceDrawer") == null)
        expect(local, "hi")
        expect(practice, "")
    } finally {
        app.speech = null
        instrumentation.finishTestWindows(home)
    }
}

internal fun ImeTestSession.dictationNeedsOneMicTapAndAnExplicitUseForTheCurrentField() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val sentence = "今天是个好天气"
    try {
        app.speech = sample
        click("inputLanguage")
        expectLanguage("中")
        openVoiceTool()
        check(sample.languages == listOf("zh-CN"))
        await("listening") { imeView("voiceListenButton")?.text == captions.getString(R.string.voice_stop) }
        expectUnclipped(R.id.voicePrivacyHint, R.id.voiceListenButton, R.id.voiceClearButton)
        onMain {
            // The level bars animate beyond their unscaled layout rectangles.
            val row = ownedPanel().findViewById<ViewGroup>(R.id.voiceLevelRow)
            check(unclipped(row) && row.childCount > 0)
            for (i in 0 until row.childCount) {
                val bar = row.getChildAt(i)
                val frame = RectF(0f, 0f, bar.width.toFloat(), bar.height.toFloat())
                bar.matrix.mapRect(frame)
                frame.offset(bar.left.toFloat(), bar.top.toFloat())
                check(frame.top >= 0 && frame.bottom <= row.height) {
                    "Voice bar $i spans ${frame.top}..${frame.bottom} in ${row.height}px"
                }
            }
        }
        onMain { sample.partial("今天") }
        expect(screen.first, "")
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        click("voiceListenButton")
        check(sample.stops == 1)
        onMain { sample.finishWith(sentence); sample.finishWith("duplicate") }
        onMain {
            val preview = ownedPanel().findViewById<EditText>(R.id.voiceTranscriptInput)
            check(preview.text.toString() == sentence && preview.isShown) {
                "Expected only the first final transcript, visible=${preview.isShown}, length=${preview.length()}"
            }
        }
        captureKeyboard("dictation-ready")
        await("final voice preview") { imeView("voiceTranscriptInput")?.text?.toString() == sentence }
        expect(screen.first, "")
        check(imeView("voiceUseTranscriptButton")?.isEnabled == true)
        check(imeView("voiceCommitButton") == null)
        expectDictationActions(R.string.voice_use_transcript)
        click("voiceUseTranscriptButton")
        expect(screen.first, sentence)
        await("one tap returns to the keys") { imeView("keyboardRows") != null && imeView("voiceDrawer") == null }
        check(sample.languages.size == 1 && sample.closed == 1)
        openVoiceTool()
        check(sample.languages.size == 2)
        check(imeView("voiceCommitButton") == null)
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        val late = onMain { sample.listener }
        click("toolKeyboard")
        onMain { late.onResults(sample.words("late")) }
        expect(screen.first, sentence)
        check(sample.cancelled == 1 && sample.closed == 2)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.dictationPreservesTheSpellingAndInsertsTheExactWordsOnce() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val sentence = "今天是个好天气"
    try {
        app.speech = sample
        click("inputLanguage")
        expectLanguage("中")
        type("nihao")
        expect(screen.first, "nihao", 0)
        openVoiceTool()
        onMain { sample.finishWith(sentence) }
        expect(screen.first, "nihao", 0)
        expectDictationActions(R.string.voice_append)
        captureKeyboard("voice-append")
        val action = onMain { ownedPanel().findViewById<View>(R.id.voiceUseTranscriptButton) }
        click("voiceUseTranscriptButton")
        await("dictation appended to the original spelling without an implicit candidate") {
            onMain {
                val text = screen.first.text
                if (text.toString() == sentence) error("Dictation discarded the original spelling")
                text.toString() == "nihao$sentence" && BaseInputConnection.getComposingSpanStart(text) == -1
            }
        }
        await("keys after dictation") { imeView("keyboardRows") != null && imeView("voiceDrawer") == null }
        onMain { action.performClick() }
        expect(screen.first, "nihao$sentence")
        check(sample.languages == listOf("zh-CN") && sample.closed == 1)
    } finally {
        app.speech = null
    }
}

private fun ImeTestSession.withWordAndTranscript(review: (String) -> Unit) {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    val transcript = "下周见"
    try {
        app.speech = speech
        chooseLanguage("languageChinese")
        type("nihao")
        expectLocalPage(1, "nihao", "你好")
        openVoiceTool()
        onMain { speech.finishWith(transcript) }
        await("voice preview above a spelling") { imeView("voiceUseTranscriptButton")?.isEnabled == true }
        review(transcript)
        check(speech.languages == listOf("zh-CN") && speech.closed == 1)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.aShortPullCannotChooseAWordInPlaceOfTheVoicePreview() =
    withWordAndTranscript { transcript ->
        // The preview occupies the keys. This pull cannot expand or accept a word.
        for ((end, move) in listOf(16f to 16f, 0f to 16f, 16f to null)) {
            pressInCandidateRow(visibleLocalGreeting(), end, move)
            val wordTaken = onMain { screen.first.text.toString() == "你好" }
            check(!wordTaken) { "A short pull selected the greeting during dictation, end=$end move=$move" }
            expect(screen.first, "nihao", 0)
            check(imeView("candidateGrid") == null)
            check(imeView("voiceTranscriptInput")?.text?.toString() == transcript)
        }
        click("voiceClearButton")
        expectLocalPage(1, "nihao", "你好")
        for (move in listOf(16f, null)) {
            pressInCandidateRow(visibleLocalGreeting(), 16f, move)
            expect(screen.first, "nihao", 0)
        }
        pressInCandidateRow(visibleLocalGreeting(), 2f, 2f)
        expect(screen.first, "你好")
    }

internal fun ImeTestSession.browsingWordsDuringDictationKeepsThePreviewUntilCancel() =
    withWordAndTranscript { transcript ->
        fun page(number: Int, arrow: Int): View {
            await("visible dictation page $number") {
                imeView("candidatePage")?.text?.toString() == captions.getString(R.string.candidate_page, number, 2)
            }
            expectUnclipped(R.id.candidatePage, arrow)
            expectDictationActions(R.string.voice_append)
            expect(screen.first, "nihao", 0)
            check(imeView("voiceTranscriptInput")?.text?.toString() == transcript)
            check(imeView("voiceUseTranscriptButton")?.isEnabled == true)
            captureKeyboard("voice-page-$number")
            return onMain { checkNotNull(activeView(arrow)).also { checkCandidateTarget(it) } }
        }
        pressInCandidateRow(page(1, R.id.candidateNext))
        pressInCandidateRow(page(2, R.id.candidatePrevious))
        pressInCandidateRow(visibleLocalGreeting())
        expect(screen.first, "你好")
        expectDictationActions(R.string.voice_use_transcript)
        check(imeView("voiceTranscriptInput")?.text?.toString() == transcript)
        click("voiceClearButton")
        await("letters after cancelling the preview") { imeView("keyboardRows") != null }
        expect(screen.first, "你好")
        type("n")
        expect(screen.first, "你好n", 2)
    }

internal fun ImeTestSession.choosingAWordRetiresAHeldVoiceAppend() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val words = "下周见"
    try {
        app.speech = sample
        chooseLanguage("languageChinese")
        type("nihao")
        expect(screen.first, "nihao", 0)
        openVoiceTool()
        onMain { sample.finishWith(words) }
        await("voice append for the current spelling") {
            imeView("voiceUseTranscriptButton")?.isEnabled == true
        }
        expectDictationActions(R.string.voice_append)
        val word = visibleLocalGreeting()
        val held = onMain { checkNotNull(activeView(R.id.voiceUseTranscriptButton)) }
        val stroke = onMain {
            TwoThumbStroke(ownedPanel().parent as SuzakuKeyboardDock).also {
                it.send(MotionEvent.ACTION_DOWN, held)
            }
        }
        // Android can defer the pressed state inside a scrolling view.
        await("holding Append") { onMain { held.isPressed } }
        onMain {
            stroke.send(MotionEvent.ACTION_POINTER_DOWN, held, word)
            stroke.send(MotionEvent.ACTION_POINTER_UP, held, word)
        }
        expect(screen.first, "你好")
        await("Insert after the other thumb chose the greeting") {
            imeView("voiceUseTranscriptButton")?.text == captions.getString(R.string.voice_use_transcript)
        }
        onMain { stroke.send(MotionEvent.ACTION_UP, held) }
        instrumentation.waitForIdleSync()
        val actual = onMain { screen.first.text.toString() }
        check(actual == "你好") {
            "Releasing Append changed the greeting, includes transcript=${actual == "你好$words"}"
        }
        check(imeView("voiceTranscriptInput")?.text?.toString() == words)
        click("voiceUseTranscriptButton")
        expect(screen.first, "你好$words")
        check(sample.languages == listOf("zh-CN") && sample.closed == 1)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.aQueuedInsertCannotOutliveAnEditToTheVoicePreview() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val words = "meet on Friday"
    try {
        app.speech = sample
        openVoiceTool()
        onMain { sample.finishWith(words) }
        await("the insert button for the completed transcript") {
            imeView("voiceUseTranscriptButton")?.isEnabled == true
        }
        expectDictationActions(R.string.voice_use_transcript)
        onMain {
            val panel = ownedPanel()
            val preview = panel.findViewById<EditText>(R.id.voiceTranscriptInput)
            val insert = panel.findViewById<View>(R.id.voiceUseTranscriptButton)
            val stroke = TwoThumbStroke(panel.parent as SuzakuKeyboardDock)
            stroke.send(MotionEvent.ACTION_DOWN, insert)
            stroke.send(MotionEvent.ACTION_UP, insert)
            check(screen.first.text.isEmpty() && preview.isShown)
            // Edit the actual reader before Android delivers the posted
            // click. Restoring the old words must not renew that gesture.
            preview.text.append("!")
            preview.text.delete(words.length, words.length + 1)
            check(preview.text.toString() == words)
        }
        instrumentation.waitForIdleSync()
        check(onMain { screen.first.text.isEmpty() }) {
            "A queued Insert survived editing and restoring the same transcript"
        }
        check(imeView("voiceTranscriptInput")?.text?.toString() == words)
        click("voiceUseTranscriptButton")
        expect(screen.first, words)
        check(sample.languages.size == 1 && sample.closed == 1)
    } finally {
        app.speech = null
    }
}

private fun ImeTestSession.checkTranscriptLine() {
    var detail = "waiting for layout"
    await("one complete line of the final transcript", { detail }) {
        onMain {
            val preview = ownedPanel().findViewById<EditText>(R.id.voiceTranscriptInput)
            val lines = preview.layout ?: return@onMain false
            val box = Rect()
            if (preview.isLayoutRequested || !preview.getLocalVisibleRect(box)) return@onMain false
            val height = preview.height - preview.compoundPaddingTop - preview.compoundPaddingBottom
            val last = lines.lineCount - 1
            val needed = lines.getLineBottom(last) - lines.getLineTop(last)
            check(height >= needed) { "Last line needs $needed px in a $height px voice preview" }
            // A tall enough reader may still straddle two partial lines.
            // Compare the visible content and text in layout coordinates.
            val top = maxOf(box.top, preview.scrollY + preview.compoundPaddingTop) - preview.totalPaddingTop
            val bottom = minOf(box.bottom, preview.scrollY + preview.height - preview.compoundPaddingBottom) -
                preview.totalPaddingTop
            detail = "visible=$top..$bottom lines=${lines.lineCount} needed=$needed"
            (lines.getLineForVertical(top)..lines.getLineForVertical(bottom)).any { line ->
                lines.getLineTop(line) >= top && lines.getLineBottom(line) <= bottom &&
                    lines.getLineVisibleEnd(line) > lines.getLineStart(line) && lines.getEllipsisCount(line) == 0
            }
        }
    }
}

internal fun ImeTestSession.longDictationInLandscapeLeavesTheOriginalLineVisibleAndEditable() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    try {
        app.speech = sample
        val wide = landscapeFrom(bounds(R.id.imePanel))
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape keys before dictation", wide)
        val settled = onMain { trackImeMotion() }
        type("hi")
        expect(screen.first, "hi", 0)
        openVoiceTool()
        val words = "请把碰面时间改到周五下午，地点不变。".repeat(20)
        onMain { sample.partial(words) }
        await("landscape partial transcript") { imeView("voiceTranscriptInput") != null }
        expectDictationActions(R.string.voice_append)
        expectCaretAboveKeyboard(settled)
        val button = bounds(R.id.voiceUseTranscriptButton)
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        onMain { sample.finishWith(words) }
        await("landscape transcript") { imeView("voiceTranscriptInput")?.text?.toString() == words }
        expectDictationActions(R.string.voice_append)
        expectCaretAboveKeyboard(settled)
        checkTranscriptLine()
        check(bounds(R.id.voiceUseTranscriptButton) == button)
        captureKeyboard("voice-landscape")
        click("voiceClearButton")
        expect(screen.first, "hi", 0)
        key("t")
        expect(screen.first, "hit", 0)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.longDictationScrollsWithoutMovingTheActionsOrWritingEarly() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    val settled = onMain { trackImeMotion() }
    val words = "第一句，" + "今天是个好天气，我们一起出去走走吧。".repeat(20) + "最后一句。"
    try {
        app.speech = sample
        openVoiceTool()
        expectUnclipped(R.id.voicePrivacyHint, R.id.voiceStatus, R.id.voiceListenButton, R.id.voiceClearButton)
        captureKeyboard("voice-disclosure")
        val stop = bounds(R.id.voiceListenButton)
        val cancel = bounds(R.id.voiceClearButton)
        val insert = bounds(R.id.voiceUseTranscriptButton)
        onMain {
            sample.partial(words)
            val panel = ownedPanel()
            val preview = panel.findViewById<EditText>(R.id.voiceTranscriptInput)
            check(preview.hint.toString() == words && preview.text.isEmpty())
            check(!panel.findViewById<View>(R.id.voiceUseTranscriptButton).isEnabled)
        }
        await("partial preview") { imeView("voiceTranscriptInput") != null }
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        expectDictationActions(R.string.voice_use_transcript)
        val reader = bounds(R.id.voiceTranscriptInput)
        fun checkReader() {
            expectCaretAboveKeyboard(settled)
            check(bounds(R.id.voiceListenButton) == stop && bounds(R.id.voiceClearButton) == cancel)
            check(bounds(R.id.voiceUseTranscriptButton) == insert && bounds(R.id.voiceTranscriptInput) == reader)
            onMain {
                val port = ownedPanel().findViewById<ScrollView>(R.id.auxiliaryDrawers)
                check(!port.canScrollVertically(1) && !port.canScrollVertically(-1))
            }
        }
        checkReader()
        captureKeyboard("voice-temporary")
        expect(screen.first, "")
        onMain { sample.finishWith(words) }
        expectDictationActions(R.string.voice_use_transcript)
        await("scrollable transcript") { onMain {
            val preview = activeView(R.id.voiceTranscriptInput) as? EditText ?: return@onMain false
            preview.text.toString() == words && (preview.canScrollVertically(-1) || preview.canScrollVertically(1))
        } }
        checkReader()
        checkTranscriptLine()
        captureKeyboard("voice-review")
        // Send the gesture through the parent, so a scrolling drawer
        // intercepting the reader's drag cannot pass this check.
        onMain {
            val drawer = ownedPanel().findViewById<ScrollView>(R.id.auxiliaryDrawers)
            val preview = drawer.findViewById<EditText>(R.id.voiceTranscriptInput)
            val area = Rect().also { preview.getDrawingRect(it) }
            drawer.offsetDescendantRectToMyCoords(preview, area)
            val from = preview.scrollY
            val down = preview.canScrollVertically(-1)
            val start = SystemClock.uptimeMillis()
            fun dispatch(action: Int, fraction: Float, ms: Long) {
                val y = area.top + area.height() * if (down) fraction else 1f - fraction
                val event = MotionEvent.obtain(start, start + ms, action, area.exactCenterX(), y, 0)
                try { check(drawer.dispatchTouchEvent(event)) } finally { event.recycle() }
            }
            dispatch(MotionEvent.ACTION_DOWN, 0.1f, 0)
            dispatch(MotionEvent.ACTION_MOVE, 0.5f, 50)
            dispatch(MotionEvent.ACTION_MOVE, 0.9f, 100)
            dispatch(MotionEvent.ACTION_UP, 0.9f, 150)
            check(preview.scrollY != from && drawer.scrollY == 0) { "Swipe must move only the transcript" }
        }
        checkReader()
        expect(screen.first, "")
        click("voiceUseTranscriptButton")
        expect(screen.first, words)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.movingTheCaretOrCancellingInvalidatesTheVoicePreview() {
    val app = context.applicationContext as ImePreviewApplication
    val sample = SyntheticSpeech()
    try {
        app.speech = sample
        openVoiceTool()
        onMain { sample.finishWith("A🙂B") }
        click("voiceUseTranscriptButton")
        expect(screen.first, "A🙂B")
        openVoiceTool()
        val late = onMain {
            screen.first.setSelection(1)
            sample.listener
        }
        await("caret change cancels the voice turn") {
            imeView("keyboardRows") != null && imeView("voiceDrawer") == null
        }
        onMain { late.onResults(sample.words("late")) }
        expect(screen.first, "A🙂B")
        check(sample.cancelled == 1)
        openVoiceTool()
        onMain { sample.finishWith("do not insert") }
        click("voiceClearButton")
        await("Cancel returns to the keys") { imeView("keyboardRows") != null }
        expect(screen.first, "A🙂B")
        openVoiceTool()
        onMain { sample.finishWith("中") }
        check(imeView("voiceListenButton")?.text == captions.getString(R.string.voice_retry))
        click("voiceListenButton")
        check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
        onMain { sample.finishWith("日") }
        click("voiceUseTranscriptButton")
        expect(screen.first, "A日🙂B")
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.voiceWithoutPermissionLinksToTheActualSetupAndNeverRequestsOnOpen() {
    check(!context.canUseMicrophone())
    openVoiceTool()
    expectUnclipped(R.id.voicePrivacyHint, R.id.voiceStatus, R.id.voiceListenButton, R.id.voiceClearButton)
    captureKeyboard("voice-setup")
    check(imeView("voiceListenButton")?.text == captions.getString(R.string.voice_setup_action))
    check(imeView("voicePrivacyHint")?.text == captions.getString(R.string.voice_permission_needed))
    check(imeView("voiceCommitButton") == null)
    check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
    click("voiceListenButton")
    fun launcher() = activeView(R.id.panelTabs)?.context?.let { theme ->
        generateSequence(theme) { (it as? ContextWrapper)?.baseContext }
            .filterIsInstance<SuzakuPanelActivity>().firstOrNull()
    }
    try {
        await("voice setup focused in Typing") { onMain {
            activeView(R.id.voiceSetupHint)?.hasWindowFocus() == true &&
                activeView(R.id.panelTabTyping)?.isSelected == true
        } }
        onMain {
            val home = checkNotNull(launcher())
            check(!home.canUseMicrophone() && home.hasWindowFocus())
            check(!home.findViewById<View>(R.id.tryVoice).isShown)
            val available = SuzakuVoiceRecognizer.available(home)
            check(home.findViewById<View>(R.id.allowVoice).isShown == available)
            val hint = if (available) R.string.voice_disclosure else R.string.voice_missing
            check(home.findViewById<TextView>(R.id.voiceSetupHint).text == home.getString(hint))
        }
    } finally {
        instrumentation.finishTestWindows(onMain { launcher() })
    }
}

internal fun ImeTestSession.spokenFollowUpsAreSingleShotEditableAndBoundToTheCurrentChat() {
    val app = context.applicationContext as ImePreviewApplication
    val store = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val history = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    val first = "给我写一段给朋友的圣诞贺词"
    val answer = "圣诞快乐呀！愿你这个冬天有暖洋洋的陪伴，还有不期而遇的小惊喜。"
    val again = "再短一点，像平时聊天，不要超过二十个字。"
    val revised = "圣诞快乐呀！有空一起吃顿好的🎄"
    val sample = SyntheticSpeech()
    fun start() {
        click("toolAssistant")
        await("authorized microphone in keyboard chat") { imeView("assistantMic")?.isEnabled == true &&
            imeView("assistantSend") != null }
        click("inputLanguage")
        expectLanguage("中")
        click("assistantMic")
        await("speech controls") { imeView("assistantVoiceCancel") != null }
        check(sample.languages.last() == "zh-CN")
    }
    check(store.entry() == null && chat.read() == null)
    try {
        store.save(ImePreviewApplication.CHAT_ENDPOINT, "test-chat".toByteArray(), null)
        val entry = checkNotNull(store.entry())
        chat.enable(entry, "chat", "chat-completions-medium", null)
        val manual = checkNotNull(chat.read())
        check(!manual.directVoice)
        app.speech = sample
        app.chat = { turns ->
            history.add(turns.toList())
            arrayOf("ok", if (turns.size == 1) answer else revised)
        }
        type("hi")
        start()
        onMain { sample.partial("未完成"); sample.finishWith(first) }
        expectChat(first)
        check(history.isEmpty())
        expect(screen.first, "hi", 0)
        click("toolAssistant")
        chat.setDirectVoice(manual, true)
        val auto = checkNotNull(chat.read())
        check(auto.directVoice && auto.epoch != manual.epoch)
        check(runCatching { chat.setDirectVoice(manual, true) }.isFailure)
        start()
        val old = onMain { sample.listener }
        onMain { sample.partial("给我写一段") }
        await("partial in speech preview") {
            imeView("assistantResult")?.text?.contains("给我写一段") == true
        }
        expectChat(captions.getString(R.string.assistant_compose))
        captureKeyboard("voice-live")
        click("assistantVoiceDone")
        check(sample.stops == 1 && history.isEmpty())
        onMain { sample.partial("ignored"); sample.finishWith(first); sample.finishWith("duplicate") }
        await("first draft") { imeView("assistantResult")?.text == answer }
        expectMode(R.string.keyboard_reply)
        check(imeView("assistantApply") == null)
        captureKeyboard("voice-first")
        expect(screen.first, "hi", 0)
        click("assistantMic")
        onMain { old.onResults(sample.words("stale")); sample.finishWith(again) }
        await("revised draft") { imeView("assistantResult")?.text == revised }
        expectUnclipped(R.id.toolAssistant, R.id.assistantMic, R.id.assistantCommands, R.id.assistantClear, R.id.assistantReview)
        captureKeyboard("voice-revised")
        check(history.toList() == listOf(listOf(first), listOf(first, answer, again)))
        click("assistantReview")
        expectMode(R.string.keyboard_review)
        expect(screen.first, "hi", 0)
        click("assistantApply")
        expect(screen.first, revised, 0)
        start()
        click("assistantVoiceCancel")
        onMain { sample.finishWith("cancelled") }
        expectChat(captions.getString(R.string.assistant_compose))
        click("assistantMic")
        key("a")
        onMain { sample.finishWith("edited") }
        expectChat("a")
        click("assistantMic")
        focus(screen.password, R.string.candidate_secure_input)
        onMain { sample.finishWith("wrong field") }
        check(imeView("assistantMic") == null)
        expect(screen.password, "")
        check(sample.cancelled >= 3 && sample.closed == sample.languages.size)
        check(history.size == 2)
        chat.enable(entry, "chat", "chat-completions-medium", auto)
        check(chat.read()?.directVoice == false)
    } finally {
        app.speech = null
        app.chat = null
        store.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { store.clear(it) }
    }
}

internal fun ImeTestSession.aLanguageMenuInterruptsVoiceAndAnotherFieldRetiresTheDelayedAnswer() {
    val app = context.applicationContext as ImePreviewApplication
    val store = ModelCredentialStore(app, 1)
    val access = AssistantAccess(app)
    val speech = SyntheticSpeech()
    val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    check(store.entry() == null && access.read() == null)
    try {
        store.save(ImePreviewApplication.CHAT_ENDPOINT, "test-chat".toByteArray(), null)
        access.enable(checkNotNull(store.entry()), "chat", "chat-completions-medium", null)
        access.setDirectVoice(checkNotNull(access.read()), true)
        app.speech = speech
        app.chat = { turns ->
            calls.add(turns.toList())
            release.await(8, TimeUnit.SECONDS)
            returned.countDown()
            arrayOf("ok", "An answer for the old field.")
        }
        type("hi")
        click("toolAssistant")
        await("one-shot voice is available") { imeView("assistantMic")?.isEnabled == true &&
            imeView("assistantSend") != null }
        leaveAction(R.id.assistantMic, false)
        check(speech.languages.isEmpty() && calls.isEmpty()) { "A cancelled tap started a voice question" }
        fun interrupt(text: String, turn: Int) {
            click("assistantMic")
            await("active microphone") { imeView("assistantVoiceCancel") != null }
            onMain { speech.partial("preview") }
            openLanguages()
            val stopped = onMain { speech.cancelled == turn && speech.closed == turn }
            onMain { speech.finishWith("ignored after opening the language menu") }
            instrumentation.waitForIdleSync()
            check(stopped && calls.isEmpty()) { "The language menu left an old voice turn armed" }
            click("languageCancel")
            expectChat(text.ifEmpty { captions.getString(R.string.assistant_compose) })
            check(imeView("assistantVoiceCancel") == null)
            expect(screen.first, "hi", 0)
        }
        interrupt("", 1)
        type("hello")
        interrupt("hello", 2)
        click("assistantSend")
        await("only the typed question went to the delayed fixture") { calls.size == 1 }
        focus(screen.second, R.string.candidate_empty)
        type("hi")
        release.countDown()
        check(returned.await(3, TimeUnit.SECONDS))
        instrumentation.waitForIdleSync()
        expect(screen.first, "hi")
        expect(screen.second, "hi", 0)
        check(calls.toList() == listOf(listOf("hello")) && imeView("assistantPanel") == null)
        click("toolAssistant")
        expectChat(captions.getString(R.string.assistant_compose))
        check(imeView("assistantReview") == null && imeView("assistantApply") == null)
    } finally {
        release.countDown()
        app.speech = null
        app.chat = null
        store.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { store.clear(it) }
    }
}

internal fun ImeTestSession.slidingOffTheMicrophoneCannotBeginDictationOrDiscardItsPreview() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    try {
        app.speech = speech
        type("hi")
        showTool(R.id.toolVoice)
        for (back in listOf(false, true)) {
            leaveAction(R.id.toolVoice, back)
            check(speech.languages.isEmpty() && imeView("voiceDrawer") == null) {
                "A cancelled toolbar tap began dictation (starts=${speech.languages.size})"
            }
        }
        openVoiceTool()
        onMain { speech.finishWith("there") }
        await("preview before changing my mind") { imeView("voiceUseTranscriptButton")?.isEnabled == true }
        for (id in listOf(R.id.voiceListenButton, R.id.voiceClearButton, R.id.voiceUseTranscriptButton)) {
            leaveAction(id, true)
            check(speech.languages.size == 1 && imeView("voiceTranscriptInput")?.text?.toString() == "there")
            expect(screen.first, "hi", 0)
        }
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.aFinalTranscriptWhileHoldingStopCannotStartAnotherRecording() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    try {
        app.speech = speech
        type("hi")
        openVoiceTool()
        await("visible stop action") { imeView("voiceListenButton")?.text == captions.getString(R.string.voice_stop) }
        val time = SystemClock.uptimeMillis()
        val button = onMain {
            checkNotNull(activeView(R.id.voiceListenButton)).also {
                it.touch(MotionEvent.ACTION_DOWN, pressTime = time)
                speech.finishWith("there")
            }
        }
        await("the recognizer finished before release") { imeView("voiceUseTranscriptButton")?.isEnabled == true }
        onMain { button.touch(MotionEvent.ACTION_UP, pressTime = time) }
        instrumentation.waitForIdleSync()
        check(speech.languages.size == 1) { "Releasing Stop started a second recording" }
        check(imeView("voiceTranscriptInput")?.text?.toString() == "there")
        expect(screen.first, "hi", 0)
        click("voiceListenButton")
        check(speech.languages.size == 2)
        // The recognizer can also reply after UP, while Android is
        // waiting to run the click on the next main-loop turn.
        await("stop action for the second start") {
            imeView("voiceListenButton")?.text == captions.getString(R.string.voice_stop)
        }
        onMain {
            val again = SystemClock.uptimeMillis()
            button.touch(MotionEvent.ACTION_DOWN, pressTime = again)
            button.touch(MotionEvent.ACTION_UP, pressTime = again)
            speech.finishWith("next")
        }
        instrumentation.waitForIdleSync()
        check(speech.languages.size == 2 && imeView("voiceTranscriptInput")?.text?.toString() == "next")
        click("voiceClearButton")
        expect(screen.first, "hi", 0)
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.aStopClickBeforeTheRetryLabelPaintsCannotBeginDictationAgain() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    try {
        app.speech = speech
        openVoiceTool()
        await("visible stop control") { imeView("voiceListenButton")?.text == captions.getString(R.string.voice_stop) }
        onMain {
            val button = checkNotNull(activeView(R.id.voiceListenButton))
            speech.finishWith("ready")
            button.performAccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, null)
        }
        instrumentation.waitForIdleSync()
        check(speech.languages.size == 1) { "The old Stop action restarted dictation before Retry was drawn" }
        check(imeView("voiceTranscriptInput")?.text?.toString() == "ready")
        click("voiceListenButton")
        check(speech.languages.size == 2)
        click("voiceClearButton")
        expect(screen.first, "")
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.aHeldMicrophoneCannotStartListeningInAnotherEditor() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    try {
        app.speech = speech
        val wide = landscapeFrom(bounds(R.id.imePanel))
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape toolbar", wide)
        showTool(R.id.toolVoice)
        val time = SystemClock.uptimeMillis()
        val held = onMain {
            checkNotNull(activeView(R.id.toolVoice)).apply {
                touch(MotionEvent.ACTION_DOWN, pressTime = time)
                check(isPressed)
            }
        }
        focus(screen.second, R.string.candidate_empty)
        onMain { held.touch(MotionEvent.ACTION_UP, pressTime = time) }
        instrumentation.waitForIdleSync()
        check(speech.languages.isEmpty() && imeView("voiceDrawer") == null) {
            "The microphone started in another field"
        }
        openVoiceTool()
        check(speech.languages.size == 1)
        click("voiceClearButton")
        expect(screen.first, "")
        expect(screen.second, "")
    } finally {
        app.speech = null
    }
}

internal fun ImeTestSession.openingLanguagesRetiresOnlyUnfinishedDictationAndKeepsAReadyPreview() {
    val app = context.applicationContext as ImePreviewApplication
    val speech = SyntheticSpeech()
    try {
        app.speech = speech
        type("hi")
        openVoiceTool()
        onMain { speech.partial("unfinished") }
        click("voiceListenButton")
        check(speech.stops == 1)
        openLanguages()
        val cancelled = onMain { speech.cancelled == 1 }
        onMain { speech.finishWith("late") }
        click("languageCancel")
        check(cancelled && imeView("voiceUseTranscriptButton")?.isEnabled == false) {
            "A result from the interrupted dictation is still actionable"
        }
        expect(screen.first, "hi", 0)
        click("voiceListenButton")
        onMain { speech.finishWith("later") }
        await("another intentional voice preview") { imeView("voiceUseTranscriptButton")?.isEnabled == true }
        openLanguages()
        click("languageCancel")
        check(imeView("voiceTranscriptInput")?.text?.toString() == "later")
        check(speech.languages.size == 2 && speech.cancelled == 1)
        expect(screen.first, "hi", 0)
    } finally {
        app.speech = null
    }
}
