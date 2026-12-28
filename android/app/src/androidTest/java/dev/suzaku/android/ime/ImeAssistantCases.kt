package dev.suzaku.android.ime

import android.content.Intent
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.util.concurrent.TimeUnit

internal fun ImeTestSession.localPracticeAiShortcutChangesFieldsWithoutCopyingTextOrGrantingAccess() {
    val home = instrumentation.startActivitySync(
        Intent(context, SuzakuPanelActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    ) as SuzakuPanelActivity
    try {
        await("local typing exercise") { onMain { home.hasWindowFocus() } }
        val local = home.findViewById<EditText>(R.id.practiceField)
        val practice = home.findViewById<EditText>(R.id.assistantPractice)
        focus(local, R.string.candidate_empty)
        type("hi")
        expect(local, "hi", 0)
        check(imeView("toolAssistant") == null && imeView("smartAction") == null)
        expectUnclipped(R.id.smartPause)
        check(imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_try_description))
        check(onMain { local.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0 })
        click("smartPause")
        await("focus moved to the distinct trial editor") { onMain { practice.isShown && practice.hasFocus() } }
        focusedEditor = practice
        await("AI keyboard invitation") {
            imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_start)
        }
        expect(practice, "")
        check(onMain { local.text.toString() == "hi" })
        check(imeView("smartApproval") == null && imeView("smartAction") == null)
        check(AssistantAccess.smart(context).read() == null && AssistantAccess(context).read() == null)
    } finally {
        instrumentation.finishTestWindows(home)
    }
}

internal fun ImeTestSession.assistantPracticeIsSeparateFromTheProtectedTypingField() {
    val setup = instrumentation.startActivitySync(
        Intent(context, SuzakuPanelActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    ) as SuzakuPanelActivity
    try {
        val regular = onMain { setup.findViewById<EditText>(R.id.practiceField) }
        val practice = onMain { setup.findViewById<EditText>(R.id.assistantPractice) }
        val toggle = onMain { setup.findViewById<View>(R.id.tryAssistant) }
        await("selected keyboard and launcher") { onMain { setup.hasWindowFocus() && toggle.isShown } }
        focus(regular, R.string.candidate_empty)
        type("hi")
        expect(regular, "hi", 0)
        check(imeView("toolAssistant") == null)
        onMain {
            check(!practice.isShown && !practice.isSaveEnabled)
            focusedEditor = practice
            check(toggle.performClick())
        }
        await("assistant practice keyboard") { imeView("toolAssistant") != null }
        expect(practice, "")
        type("go")
        expect(practice, "go", 0)
        click("toolAssistant")
        expectChat(captions.getString(R.string.assistant_compose))
        type("bye")
        expectChat("bye")
        expect(practice, "go", 0)
        onMain { check(toggle.performClick()) }
        await("cleared practice") { onMain { !practice.isShown && practice.text.isEmpty() } }
        focus(regular, R.string.candidate_empty)
        check(imeView("toolAssistant") == null && imeView("assistantPanel") == null)
        check(onMain { regular.text.toString() == "hi" })
    } finally {
        instrumentation.finishTestWindows(setup)
    }
}

internal fun ImeTestSession.keyboardHomeChatKeepsOriginalDraftAndLanguageUntilExplicitApply() {
    expectUnclipped(R.id.toolAssistant)
    captureKeyboard("assistant-home")
    click("inputLanguage")
    type("ni")
    click("candidateNext")
    expectPage(2)
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    check(imeView("assistantSend") == null)
    expectUnclipped(R.id.toolAssistant)
    captureKeyboard("assistant-local")
    val back = bounds(R.id.toolAssistant)
    chooseLanguage("languageJapanese")
    expectLanguage("日")
    click("inputLanguage")
    expectLanguage("中")
    chooseLanguage("languageEnglish")
    expectLanguage("EN")
    type("hel")
    expectChat("hel")
    check(bounds(R.id.toolAssistant) == back)
    click("candidateStrip", "hello")
    key("Enter")
    expectChat("hello")
    check(bounds(R.id.toolAssistant) == back)
    expect(screen.first, "ni", 0)
    click("toolAssistant")
    expectPage(2)
    expectLanguage("中")
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    type("nihao")
    click("candidateStrip", "你好")
    expectChat("你好")
    expect(screen.first, "ni", 0)
    click("assistantPreview")
    captureKeyboard("assistant-review")
    expect(screen.first, "ni", 0)
    click("assistantApply")
    expect(screen.first, "你好", 0)
    check(imeView("assistantPanel") == null)
}

internal fun ImeTestSession.assistantCanReviewTypingLevelsWithoutTouchingTheEditorOrChangingRecipients() {
    val app = context.applicationContext as ImePreviewApplication
    val second = ModelCredentialStore(app, 1)
    val typing = AssistantAccess.smart(app)
    val chat = AssistantAccess(app)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    check(second.entry() == null && chat.read() == null)
    val completions = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text ->
        completions.add(text)
        arrayOf("ok", "$text there.")
    }) {
        try {
            val first = checkNotNull(ModelCredentialStore(app).entry())
            typing.enable(first, "daily", "compatible-low", typing.read(), TypingOptions(5_000, 3, false))
            val original = checkNotNull(typing.read())
            await("tap-only typing loaded before editing") {
                imeView("smartAction")?.contentDescription?.contains(captions.getString(R.string.smart_tap_idle)) == true
            }
            second.save(ImePreviewApplication.CHAT_ENDPOINT, "disposable-chat".toByteArray(), null)
            chat.enable(checkNotNull(second.entry()), "chat", "chat-completions-high", null)
            val sender = checkNotNull(chat.read())
            val claim = "Switched to fast typing."
            app.chat = { arrayOf("ok", claim) }
            type("hi")
            expect(screen.first, "hi", 0)
            await("manual completion ready before tuning") { imeView("smartAction")?.isClickable == true }
            click("toolAssistant")
            await("assistant ready for local and model proposals") {
                imeView("assistantResult")?.text == captions.getString(R.string.assistant_ready, "chat")
            }
            // A weak provider may claim a change in plain text. Only
            // a validated Lese proposal can offer an action for review.
            type("go quick")
            click("assistantSend")
            await("message without an operation") { imeView("assistantResult")?.text == claim }
            expectMode(R.string.keyboard_reply)
            check(imeView("assistantApply") == null && typing.read() == original && sender == chat.read())
            expect(screen.first, "hi", 0)
            captureKeyboard("assistant-message-only")
            click("assistantClear")
            app.chat = { turns ->
                calls.add(turns.toList())
                arrayOf("ok", "Review the proposed typing level.", "tune", "deep")
            }
            click("assistantCommands")
            expectCommandHint(captions.getString(R.string.tune_commands, captions.getString(R.string.tune_balanced)))
            captureKeyboard("assistant-levels")
            onMain {
                val viewport = ownedPanel().findViewById<ViewGroup>(R.id.assistantChoices)
                val commands = viewport.getChildAt(0) as LinearLayout
                for (level in SmartLevel.entries) {
                    val item = commands.getChildAt(level.ordinal) as TextView
                    check(item.text == captions.getString(level.label) && item.left >= viewport.scrollX &&
                        item.right <= viewport.scrollX + viewport.width) { "level not in initial view: $level" }
                    check(item.isSelected == (level == SmartLevel.BALANCED))
                }
            }
            click("assistantCommandHelp")
            await("local level commands in expanded help") {
                val help = imeView("assistantResult")?.text?.toString() ?: return@await false
                SmartLevel.entries.all { "/tune " + it.code in help } && "/input en" in help
            }
            click("assistantCommandHelp")
            expectCommandHint(captions.getString(R.string.tune_commands, captions.getString(R.string.tune_balanced)))
            click("assistantChoices", captions.getString(R.string.tune_quick))
            await("review local level") {
                imeView("assistantApply")?.text == captions.getString(R.string.tune_apply_quick)
            }
            click("assistantDismissTuning")
            check(typing.read() == original && calls.isEmpty() && completions.isEmpty())
            expect(screen.first, "hi", 0)
            fun propose() {
                type("go deep")
                click("assistantSend")
                await("reviewable tuning suggestion") { imeView("assistantApply")?.isEnabled == true }
                expectMode(R.string.keyboard_review)
            }
            propose()
            captureKeyboard("assistant-tune")
            check(typing.read() == original)
            click("assistantTuningDetails")
            await("details show the exact prior typing model") {
                imeView("assistantResult")?.text?.contains("daily") == true
            }
            captureKeyboard("assistant-tune-details")
            click("assistantDismissTuning")
            await("reply retained on dismiss") {
                imeView("assistantResult")?.text?.contains("Review the proposed typing level.") == true &&
                    imeView("assistantApply") == null
            }
            click("assistantClear")
            check(typing.read() == original)
            propose()
            check(typing.read() == original)
            expect(screen.first, "hi", 0)
            // Hold persistence across a UI frame. The old grant must not
            // offer a tappable star while the replacement is being saved.
            val release = java.util.concurrent.CountDownLatch(1)
            var lastEdit: Result<Unit>? = null
            byokWorker.execute { release.await(8, TimeUnit.SECONDS) }
            try {
                click("assistantApply")
                await("normal keys visible during settings write") {
                    imeView("keyboardRows") != null && imeView("smartAction") != null
                }
                val action = checkNotNull(imeView("smartAction"))
                check(!action.isEnabled && !action.isClickable) { "stale typing action during settings write" }
                key("x")
                expect(screen.first, "hix", 0)
                key("Backspace")
                expect(screen.first, "hi", 0)
                check(typing.read() == original && completions.isEmpty())
                // Deliver a second, already-queued edit in the precise
                // gap between the disk write and the IME seeing it.
                onMain {
                    val publish = checkNotNull(SmartRequests.onAccessChanged)
                    SmartRequests.onAccessChanged = { change, generation ->
                        SmartRequests.onAccessChanged = publish
                        lastEdit = runCatching {
                            check(change?.before == original)
                            check(softButton("z").performClick())
                            check(softButton("Backspace").performClick())
                        }
                        publish(change, generation)
                    }
                }
            } finally {
                release.countDown()
            }
            await("explicitly applied level") { typing.read()?.protocol == "compatible-high" }
            await("queued edit on grant publication") { onMain { lastEdit != null } }
            onMain { checkNotNull(lastEdit).getOrThrow() }
            val applied = checkNotNull(typing.read())
            check(applied.typing == TypingOptions(12_000, 3, false))
            check(applied.matches(first) && applied.model == "daily")
            check(sender == chat.read())
            check(calls.toList() == listOf(listOf("go deep"), listOf("go deep")))
            expect(screen.first, "hi", 0)
            expectLanguage("EN")
            check(completions.isEmpty())
            await("typed draft can still be completed manually after a level change") {
                imeView("smartAction")?.let { it.isEnabled && it.isClickable } == true
            }
            click("smartAction")
            await("exactly one local fixture call for the original spelling") { completions.size == 1 }
            await("same draft after tuning") {
                imeView("smartAction")?.contentDescription?.contains("hi there.") == true
            }
            check(completions.toList() == listOf("hi"))
            expect(screen.first, "hi", 0)
        } finally {
            app.chat = null
            second.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { second.clear(it) }
        }
    }
}

internal fun ImeTestSession.keyboardCommandsFromHandwritingReturnToUsableKeys() {
    type("hi")
    reviewKeyboard(KeyboardChange.Switch(KeyboardChange.Option.HAPTICS, false))
    click("toolMore")
    click("toolHandwrite")
    await("writing by hand in chat") { imeView("handwriteCanvas") != null }
    click("assistantApply")
    await("keyboard change from handwriting") {
        imeView("keyboardRows") != null && imeView("assistantPanel") == null && !preferences.load().hapticFeedback
    }
    expect(screen.first, "hi", 0)
}

internal fun ImeTestSession.returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult() {
    val wait = java.util.concurrent.CountDownLatch(1)
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, text ->
        calls.incrementAndGet()
        wait.await(10, TimeUnit.SECONDS)
        arrayOf("ok", "$text late result.")
    }) {
        try {
            type("hello")
            await("request in flight") { calls.get() == 1 }
            changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.HAPTICS, false))
            expect(screen.first, "hello", 0)
        } finally {
            wait.countDown()
        }
        SystemClock.sleep(1200)
        check(calls.get() == 1 && imeView("fanArc") == null)
        check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_now))
        expect(screen.first, "hello", 0)
        key("Backspace")
        expect(screen.first, "hell", 0)
    }
}

internal fun ImeTestSession.assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, text ->
        calls.add(text)
        arrayOf("ok", "$text together", "$text tonight")
    }) {
        type("we can")
        fun ready() = await("same paid choices after reviewing keyboard settings") {
            imeView("smartAction")?.contentDescription?.contains("we can together") == true
        }
        ready()
        val sent = calls.toList()
        check(sent.last() == "we can")
        changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
        expect(screen.first, "we can", 0)
        ready()
        changeKeyboard(KeyboardChange.Theme(SuzakuSkin.BAIHU))
        expectSkin(SuzakuSkin.BAIHU)
        ready()
        reviewKeyboard(KeyboardChange.Hand(SuzakuHand.LEFT))
        click("assistantDismissTuning")
        click("toolAssistant")
        ready()
        check(calls.toList() == sent)
        click("smartAction")
        click("fanApply")
        expect(screen.first, "we can together")
        check(calls.toList() == sent)
        type("we can")
        ready()
        reviewKeyboard(KeyboardChange.Hand(SuzakuHand.LEFT))
        focus(screen.second, R.string.smart_idle)
        check(imeView("assistantPanel") == null)
        expect(screen.second, "")
        check(preferences.hand == SuzakuHand.FULL)
    }
}

private fun ImeTestSession.expectCommandHint(title: String) {
    val hint = captions.getString(R.string.assistant_command_hint, title)
    await("complete command hint with help available", { onMain {
        val text = activeView(R.id.assistantResult) as? TextView ?: return@onMain "missing message"
        "body=${text.layout?.height} viewport=${(text.parent as? View)?.height} " +
            "padding=${text.totalPaddingTop} lines=${text.lineCount} match=${text.text == hint}"
    } }) {
        onMain {
            val panel = ownedPanel()
            val text = panel.findViewById<TextView>(R.id.assistantResult)
            val scroll = text.parent as ScrollView
            val layout = text.layout ?: return@onMain false
            text.text == hint && !text.isLayoutRequested && scroll.scrollY == 0 &&
                text.totalPaddingTop + layout.getLineBottom(layout.lineCount - 1) <= scroll.height &&
                panel.findViewById<View>(R.id.assistantCommandHelp)?.isShown == true &&
                panel.findViewById<View>(R.id.assistantClear) == null
        }
    }
}

internal fun ImeTestSession.assistantCommandsAndHandwritingAreReviewedBeforeInsertion() {
    type("hi")
    click("toolAssistant")
    click("assistantCommands")
    expectCommandHint(captions.getString(R.string.assistant_local_commands))
    captureKeyboard("assistant-commands")
    click("assistantCommandHelp")
    await("help only offers available local commands") {
        imeView("assistantResult")?.text == captions.getString(R.string.assistant_help)
    }
    click("assistantChoices", "/input ja")
    await("return to keyboard after a preview from help") { imeView("keyboardRows") != null }
    expectLanguage("EN")
    expect(screen.first, "hi", 0)
    click("assistantApply")
    expectLanguage("日")
    expect(screen.first, "hi", 0)
    click("toolAssistant")
    type("a")
    click("toolMore")
    click("toolHandwrite")
    await("chat handwriting") { imeView("handwriteStatus") != null }
    onMain {
        val canvas = ownedPanel().findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
        canvas.touch(MotionEvent.ACTION_DOWN, 2f)
        canvas.touch(MotionEvent.ACTION_UP)
    }
    await("handwriting candidates") { onMain {
        ownedPanel().findViewById<LinearLayout>(R.id.handwriteCandidateStrip).childCount > 0
    } }
    expectChat("a")
    captureKeyboard("assistant-pen")
    click("handwriteApplyButton")
    expectChat("awave")
    expect(screen.first, "hi", 0)
    click("toolMore")
    click("toolVoice")
    await("voice recognizer notice") { imeView("voicePrivacyHint") != null }
    check(imeView("voiceCommitButton") == null)
    onMain {
        ownedPanel().findViewById<EditText>(R.id.voiceTranscriptInput).setText("合成音声")
    }
    expectChat("awave")
    expect(screen.first, "hi", 0)
    captureKeyboard("assistant-voice")
    click("voiceUseTranscriptButton")
    expectChat("awave合成音声")
    expect(screen.first, "hi", 0)
    click("assistantClear")
    expectChat(captions.getString(R.string.assistant_compose))
    click("toolAssistant")
    expect(screen.first, "hi", 0)
}

internal fun ImeTestSession.staleChatActionsCannotReachOtherOrPrivateEditors() {
    type("hi")
    click("toolAssistant")
    type("abc")
    expectChat("abc")
    onMain {
        val held = ownedPanel().findViewById<View>(R.id.assistantPreview)
        held.touch(MotionEvent.ACTION_DOWN)
        check(held.isPressed)
        check(softButton("d").performClick())
        check(softButton("Backspace").performClick())
        check(!held.isAttachedToWindow)
        held.performClick()
    }
    expectChat("abc")
    check(imeView("assistantApply") == null)
    click("assistantPreview")
    val old = onMain { ownedPanel().findViewById<View>(R.id.assistantApply) }
    key("d")
    onMain { old.performClick() }
    expectChat("abcd")
    expect(screen.first, "hi", 0)
    click("assistantPreview")
    val stale = onMain { ownedPanel().findViewById<View>(R.id.assistantApply) }
    focus(screen.password, R.string.candidate_secure_input)
    check(imeView("toolAssistant") == null && imeView("assistantPanel") == null)
    onMain { stale.performClick() }
    expect(screen.password, "")
    focus(screen.number, R.string.candidate_direct_input)
    check(imeView("toolAssistant") == null)
    focus(screen.second, R.string.candidate_empty)
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    onMain { stale.performClick() }
    expect(screen.second, "")
    click("toolAssistant")
    key("x")
    expect(screen.second, "x", 0)
}

internal fun ImeTestSession.assistantUsesLocalWheelWithoutWritingToTheApp() {
    type("hi")
    click("toolAssistant")
    click("inputLanguage")
    type("mingtianxiawu")
    openWheel(2)
    check(imeView("assistantPanel") == null)
    click("fanApply")
    expectChat("明天下午可以安排。")
    expect(screen.first, "hi", 0)
    click("toolAssistant")
    expectLanguage("EN")
    expect(screen.first, "hi", 0)
}

internal fun ImeTestSession.aToolbarSlideDoesNotOpenSettingsOrDiscardTheAssistantMessage() {
    val monitor = instrumentation.addMonitor(SuzakuPanelActivity::class.java.name, null, true)
    try {
        type("hi")
        expect(screen.first, "hi", 0)
        leaveAction(R.id.toolPanel, returnInside = false)
        showTool(R.id.toolSettings)
        leaveAction(R.id.toolSettings, returnInside = true)
        check(monitor.hits == 0) { "Unintended app launch while leaving the toolbar" }
        expect(screen.first, "hi", 0)
    } finally {
        instrumentation.removeMonitor(monitor)
    }
    if (imeView("toolAssistant") == null) click("toolMore")
    click("toolAssistant")
    type("hello")
    expectChat("hello")
    leaveAction(R.id.toolAssistant, returnInside = false)
    expectChat("hello")
    click("toolAssistant")
    expect(screen.first, "hi", 0)
}
