package dev.suzaku.android.ime

import android.content.Intent
import android.graphics.Rect
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.HorizontalScrollView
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
    turnCandidatePage(forward = true)
    expectPage(2)
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    check(imeView("assistantSend") == null)
    val local = captions.getString(if (BuildConfig.ASSISTANT_ONLINE) R.string.assistant_off_short else R.string.assistant_local)
    await("local assistant availability") { imeView("assistantResult")?.text == local }
    // The second line of this short status used to disappear under the
    // controls at 200%. A scrollable answer is fine, this label must fit.
    expectUnclipped(R.id.assistantResult, R.id.toolAssistant, R.id.assistantMic, R.id.assistantCommands,
        R.id.assistantClear, R.id.assistantPreview)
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
    bounds(R.id.assistantApply)
    onMain {
        val body = ownedPanel().findViewById<TextView>(R.id.assistantResult)
        val expected = android.util.TypedValue.applyDimension(
            android.util.TypedValue.COMPLEX_UNIT_SP, 15f, body.resources.displayMetrics,
        )
        check(kotlin.math.abs(body.textSize - expected) < 1f) { "Local hint size leaked into the draft" }
    }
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

private fun ImeTestSession.withQuickLevel(
    whileSaving: () -> Unit,
    replaceWith: SmartLevel? = null,
    afterSave: () -> Unit,
) {
    val requests = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        requests.incrementAndGet()
        arrayOf("ok", "你好")
    }) {
        click("smartPause")
        await("local mode") { imeView("smartAction") == null && imeView("candidateStrip") != null }
        val typing = AssistantAccess.smart(context)
        val before = checkNotNull(typing.read())
        click("toolAssistant")
        click("assistantCommands")
        click("assistantChoices", captions.getString(R.string.tune_quick))
        await("review quick completion level") {
            imeView("assistantApply")?.text == captions.getString(R.string.tune_apply_quick)
        }
        val release = java.util.concurrent.CountDownLatch(1)
        var replacement: AssistantAccess.Grant? = null
        byokWorker.execute { release.await(10, TimeUnit.SECONDS) }
        try {
            click("assistantApply")
            await("back on the keyboard, still saving") {
                imeView("assistantPanel") == null && imeView("smartPause")?.isEnabled == false
            }
            check(imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_home))
            whileSaving()
            check(typing.read() == before)
            if (replaceWith != null) {
                // The user selected a different level while the original save was queued.
                typing.tune(before, replaceWith, null)
                replacement = checkNotNull(typing.read())
                check(replacement.typing.waitMs == replaceWith.waitMs)
            }
        } finally {
            release.countDown()
        }
        if (replacement == null) {
            await("quick applied and mode switch rearmed") {
                typing.read()?.typing?.waitMs == SmartLevel.QUICK.waitMs && imeView("smartPause")?.isEnabled == true
            }
        } else {
            await("newer choice kept and mode switch rearmed") {
                typing.read() == replacement && imeView("smartPause")?.isEnabled == true
            }
        }
        check(SmartRequests.localSelected(context))
        afterSave()
        check(requests.get() == 0)
    }
}

internal fun ImeTestSession.aReplacedLevelLeavesTheFirstGestureForTyping() {
    withQuickLevel({}, replaceWith = SmartLevel.DEEP) {
        pullAndChooseFromWindow("pull-after-replacement")
        check(AssistantAccess.smart(context).read()?.typing?.waitMs == SmartLevel.DEEP.waitMs)
    }
}

internal fun ImeTestSession.aLevelConflictReportsTheActualLevelWhenReopened() {
    val home = captions.getString(R.string.assistant_home)
    val checkLevel = captions.getString(R.string.tune_unconfirmed, captions.getString(R.string.tune_quick))
    val current = captions.getString(R.string.tune_commands, captions.getString(R.string.tune_deep))
    val keys = bounds(R.id.keyboardRows)
    val button = bounds(R.id.toolAssistant)
    withQuickLevel({ type("hi") }, replaceWith = SmartLevel.DEEP) {
        val action = checkNotNull(imeView("toolAssistant"))
        check(action.isClickable && action.isEnabled && action.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE)
        check(action.contentDescription?.contains(home) == true &&
            action.contentDescription?.contains(checkLevel) == true)
        check(bounds(R.id.toolAssistant) == button && bounds(R.id.keyboardRows) == keys)
        expect(screen.first, "hi", 0)
        captureKeyboard("level-needs-review")
        click("toolAssistant")
        await("current level read back on opening the assistant") { imeView("assistantResult")?.text == current }
        expectUnclipped(R.id.assistantResult, R.id.toolAssistant)
        check(imeView("assistantApply") == null)
        captureKeyboard("level-checked")
        click("toolAssistant")
        await("returned to the same draft") { imeView("toolAssistant")?.contentDescription == home }
        expect(screen.first, "hi", 0)
        click("toolAssistant")
        await("no stale review on another visit") {
            imeView("assistantResult")?.text == captions.getString(R.string.assistant_off_short)
        }
        click("toolAssistant")
        expect(screen.first, "hi", 0)
        check(AssistantAccess.smart(context).read()?.typing?.waitMs == SmartLevel.DEEP.waitMs)
    }
}

internal fun ImeTestSession.aLevelConflictDoesNotFollowTheWriterToAnotherField() {
    withQuickLevel({ focus(screen.second, R.string.candidate_empty) }, replaceWith = SmartLevel.DEEP) {
        check(imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_home))
        click("toolAssistant")
        await("no level notice from the previous editor") {
            imeView("assistantResult")?.text == captions.getString(R.string.assistant_off_short)
        }
        click("toolAssistant")
        expect(screen.first, "")
        expect(screen.second, "")
    }
}

private fun ImeTestSession.levelTitle(level: SmartLevel) =
    captions.getString(R.string.tune_commands, captions.getString(level.label))

private fun ImeTestSession.expectLevelChanged() {
    await("prompt to check the changed settings") {
        imeView("assistantResult")?.text == captions.getString(R.string.tune_changed)
    }
    expectUnclipped(R.id.assistantResult)
}

private fun ImeTestSession.reopenLevelCommands(level: SmartLevel) {
    click("toolAssistant")
    await("fresh typing profile") {
        imeView("assistantResult")?.text == captions.getString(R.string.assistant_off_short)
    }
    click("assistantCommands")
    expectCommandHint(levelTitle(level))
    click("toolAssistant")
}

internal fun ImeTestSession.readbackStopsCallingTheEarlierLevelCurrentAfterAnotherEdit() {
    withQuickLevel({ type("hi") }, replaceWith = SmartLevel.DEEP) {
        val typing = AssistantAccess.smart(context)
        click("toolAssistant")
        val initial = levelTitle(SmartLevel.DEEP)
        await("first readback") { imeView("assistantResult")?.text == initial }
        expectUnclipped(R.id.assistantResult)
        captureKeyboard("level-before-edit")
        typing.tune(checkNotNull(typing.read()), SmartLevel.BALANCED, null)
        await("the previous level no longer describes this draft") {
            imeView("assistantResult")?.text?.let { it.isNotEmpty() && it != initial } == true
        }
        expectLevelChanged()
        captureKeyboard("level-after-edit")
        expect(screen.first, "hi", 0)
        click("toolAssistant")
        reopenLevelCommands(SmartLevel.BALANCED)
        check(typing.read()?.typing?.waitMs == SmartLevel.BALANCED.waitMs)
        expect(screen.first, "hi", 0)
    }
}

private fun ImeTestSession.withLevelCommands(block: (AssistantAccess) -> Unit) {
    val sent = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        sent.incrementAndGet()
        arrayOf("ok", "hi there")
    }) {
        type("hi")
        click("toolAssistant")
        await("typing profile ready") {
            imeView("assistantResult")?.text == captions.getString(R.string.assistant_off_short)
        }
        click("assistantCommands")
        expectCommandHint(levelTitle(SmartLevel.BALANCED))
        val typing = AssistantAccess.smart(context)
        block(typing)
        expect(screen.first, "hi", 0)
        check(typing.read()?.typing?.waitMs == SmartLevel.DEEP.waitMs && sent.get() == 0)
    }
}

internal fun ImeTestSession.commandStripRetiresTheOldLevelWithoutMovingTheOtherChoices() {
    withLevelCommands { typing ->
        val before = bounds(R.id.assistantChoices)
        captureKeyboard("current-command-row")
        typing.tune(checkNotNull(typing.read()), SmartLevel.DEEP, null)
        await("stale level no longer selected in the open strip") { onMain {
            val strip = activeView(R.id.assistantChoices) as? ViewGroup ?: return@onMain false
            val choices = strip.getChildAt(0) as LinearLayout
            SmartLevel.entries.none { choices.getChildAt(it.ordinal).isSelected }
        } }
        expectLevelChanged()
        expectOpenCommandRow()
        captureKeyboard("changed-command-row")
        check(bounds(R.id.assistantChoices) == before)
        onMain {
            val strip = activeView(R.id.assistantChoices) as ViewGroup
            val choices = strip.getChildAt(0) as LinearLayout
            check(SmartLevel.entries.none { choices.getChildAt(it.ordinal).isEnabled })
            val english = choices.getChildAt(SmartLevel.entries.size)
            check(english.isEnabled && english.contentDescription == "/input en")
        }
        click("assistantCommands")
        click("toolAssistant")
    }
}

internal fun ImeTestSession.aLevelChangeWithdrawsTheEarlierApplyActionWithoutLosingText() {
    withLevelCommands { typing ->
        click("assistantChoices", captions.getString(R.string.tune_quick))
        await("preview available") { imeView("assistantApply")?.isEnabled == true }
        typing.tune(checkNotNull(typing.read()), SmartLevel.DEEP, null)
        await("old approval action withdrawn") { imeView("assistantApply")?.isEnabled != true }
        expectLevelChanged()
        check(imeView("assistantPanel") != null)
        check(imeView("assistantTuningDetails")?.isEnabled != true)
        // Matching values again do not authorise the previous proposal.
        typing.tune(checkNotNull(typing.read()), SmartLevel.BALANCED, null)
        instrumentation.waitForIdleSync()
        check(imeView("assistantApply")?.isEnabled != true)
        typing.tune(checkNotNull(typing.read()), SmartLevel.DEEP, null)
        click("assistantDismissTuning")
        click("toolAssistant")
        reopenLevelCommands(SmartLevel.DEEP)
    }
}

internal fun ImeTestSession.aReviewedLevelLeavesTheFirstGestureForTyping() {
    withQuickLevel({}) { pullAndChooseFromWindow("pull-after-level") }
}

internal fun ImeTestSession.typingDuringALevelSaveKeepsTheAssistantActionAndItsNamedResult() {
    val fixed = listOf(R.id.toolAssistant, R.id.keyboardRows)
    val original = fixed.map(::bounds)
    val empty = bounds(R.id.composePreview)
    lateinit var typed: Rect
    var expand: Rect? = null
    val home = captions.getString(R.string.assistant_home)
    val saved = captions.getString(R.string.tune_applied, captions.getString(R.string.tune_quick))
    withQuickLevel({
        type("hi")
        expect(screen.first, "hi", 0)
        check(fixed.map(::bounds) == original)
        typed = bounds(R.id.composePreview)
        expand = visibleBounds(R.id.candidateExpand)
        // Typing may add one inline button. It must account for the
        // entire space given up by the empty preview, without overlap.
        val used = Rect(typed)
        expand?.let { button ->
            check(typed.right == button.left && typed.top == button.top && typed.bottom == button.bottom)
            used.union(button)
        }
        check(used == empty)
        captureKeyboard("quick-saving")
    }) {
        val action = checkNotNull(imeView("toolAssistant"))
        check(action.isClickable && action.isEnabled && action.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE)
        check(action.contentDescription?.contains(home) == true && action.contentDescription?.contains(saved) == true)
        expect(screen.first, "hi", 0)
        check(fixed.map(::bounds) == original)
        check(bounds(R.id.composePreview) == typed && visibleBounds(R.id.candidateExpand) == expand)
        expectUnclipped(R.id.toolAssistant, R.id.composePreview)
        captureKeyboard("quick-saved")
        click("toolAssistant")
        check(imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_close))
        click("toolAssistant")
        await("assistant back home") { imeView("toolAssistant")?.contentDescription == home }
        expect(screen.first, "hi", 0)
    }
}

internal fun ImeTestSession.aNewFieldDoesNotInheritAPendingLevelNotice() {
    withQuickLevel({ focus(screen.second, R.string.candidate_empty) }) {
        check(imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_home))
        expect(screen.first, "")
        expect(screen.second, "")
    }
}

internal fun ImeTestSession.aNewAssistantVisitRetiresAPendingLevelNotice() {
    val home = captions.getString(R.string.assistant_home)
    withQuickLevel({
        click("toolAssistant")
        await("new assistant visit") {
            imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_close)
        }
        click("toolAssistant")
        await("back during save") { imeView("toolAssistant")?.contentDescription == home }
    }) {
        check(imeView("toolAssistant")?.contentDescription == home)
        expect(screen.first, "")
    }
}

internal fun ImeTestSession.aReviewedKeyboardChangeLeavesTheFirstGestureForTyping() {
    changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.HAPTICS, false))
    check(!preferences.load().hapticFeedback)
    expect(screen.first, "")
    pullAndChooseFromWindow("pull-after-keyboard-change")
}

internal fun ImeTestSession.theSavedCheckKeepsTheDraftAndDoesNotFollowTheAssistantOrAnotherField() {
    type("hi")
    expect(screen.first, "hi", 0)
    val parts = listOf(R.id.toolAssistant, R.id.composePreview, R.id.candidateStrip, R.id.keyboardRows)
    val start = parts.map(::bounds)
    val home = captions.getString(R.string.assistant_home)
    val saved = captions.getString(R.string.keyboard_change_saved)
    val label = onMain { ownedPanel().findViewById<TextView>(R.id.toolAssistant).text.toString() }
    captureKeyboard("settings-before")

    fun change(enabled: Boolean) {
        changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.HAPTICS, enabled))
        check(preferences.load().hapticFeedback == enabled)
        await("saved, still an assistant key") {
            imeView("toolAssistant")?.let {
                it.isClickable && it.isEnabled && it.liveRegion == View.ACCESSIBILITY_LIVE_REGION_POLITE &&
                    it.contentDescription?.contains(home) == true && it.contentDescription?.contains(saved) == true
            } == true
        }
        expect(screen.first, "hi", 0)
        check(parts.map(::bounds) == start)
        check(onMain { ownedPanel().findViewById<TextView>(R.id.toolAssistant).text.toString() == label })
        expectUnclipped(R.id.toolAssistant, R.id.composePreview)
    }
    change(false)
    captureKeyboard("settings-saved")
    click("toolAssistant")
    expectChat(captions.getString(R.string.assistant_compose))
    check(imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_close))
    click("toolAssistant")
    await("assistant back home") { imeView("toolAssistant")?.contentDescription == home }
    expect(screen.first, "hi", 0)

    change(true)
    focus(screen.second, R.string.candidate_empty)
    expect(screen.second, "")
    check(imeView("toolAssistant")?.contentDescription == home)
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
    expectOpenCommandRow()
}

private fun ImeTestSession.expectOpenCommandRow() {
    expectUnclipped(R.id.assistantResult, R.id.assistantCommands, R.id.assistantCommandHelp,
        R.id.assistantChoices, R.id.keyboardRows)
    val close = bounds(R.id.assistantCommands)
    val help = bounds(R.id.assistantCommandHelp)
    val hint = bounds(R.id.assistantResult)
    check(!Rect.intersects(hint, close) && !Rect.intersects(hint, help) && !Rect.intersects(close, help))
    onMain {
        val panel = ownedPanel()
        val geometry = (panel.parent as SuzakuKeyboardDock).geometry
        val space = softButton("Space")
        check(unclipped(space)) {
            val visible = Rect()
            space.getGlobalVisibleRect(visible)
            "Clipped space bar $visible in ${space.width} x ${space.height} with commands"
        }
        val density = panel.resources.displayMetrics.density
        val rows = panel.findViewById<LinearLayout>(R.id.keyboardRows)
        for (i in 0 until rows.childCount) {
            val row = rows.getChildAt(i)
            check(row.height >= (30 * density).toInt() && unclipped(row)) {
                "Command row $i is only ${row.height} px at density $density"
            }
        }
        if (geometry.compactCommands) {
            check(panel.findViewById<TextView>(R.id.assistantCommands).text ==
                captions.getString(R.string.assistant_hide_short))
            check(close.width() >= (48 * density).toInt() && help.width() >= (48 * density).toInt())
            check(hint.centerY() in close.top until close.bottom)
            check(activeView(R.id.assistantCommands)?.contentDescription ==
                captions.getString(R.string.assistant_close_commands))
        }
    }
}

internal fun ImeTestSession.commandsWithANumberRowKeepTheSpaceBarReachable() {
    val settled = onMain { trackImeMotion() }
    changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
    type("hi")
    click("toolAssistant")
    click("assistantCommands")
    expectCommandHint(captions.getString(R.string.assistant_local_commands))
    val keys = bounds(R.id.keyboardRows)
    expectCaretAboveKeyboard(settled)
    captureKeyboard("commands-five-rows")
    click("assistantCommandHelp")
    await("expanded command help") { imeView("keyboardRows") == null }
    expectUnclipped(R.id.assistantCommandHelp, R.id.assistantCommands)
    click("assistantCommandHelp")
    expectCommandHint(captions.getString(R.string.assistant_local_commands))
    check(bounds(R.id.keyboardRows) == keys)
    expectCaretAboveKeyboard(settled)
    click("assistantCommands")
    click("toolAssistant")
    expect(screen.first, "hi", 0)
    key(finishTyping)
    key("Space")
    expect(screen.first, "hi ")
}

private fun ImeTestSession.openHandwritingChoices(): TextView {
    type("hi")
    click("toolAssistant")
    click("toolMore")
    click("toolHandwrite")
    await("handwriting open") { imeView("handwriteStatus") != null }
    drawHorizontalStroke()
    val first = settledHandwritingWord(0, "wave")
    val second = onMain {
        val strip = first.parent as LinearLayout
        val viewport = strip.parent as HorizontalScrollView
        val next = strip.getChildAt(1) as TextView
        viewport.scrollTo((next.right - viewport.width).coerceAtLeast(0), 0)
        next
    }
    check(settledHandwritingWord(1, "line") === second)
    return second
}

private fun ImeTestSession.pickSecondHandwritingWord(): TextView {
    click("handwriteCandidateStrip", "line")
    val count = onMain { ownedPanel().findViewById<LinearLayout>(R.id.handwriteCandidateStrip).childCount }
    val chosen = captions.getQuantityString(R.plurals.handwrite_status_ready_count, count, count, "line")
    return settledHandwritingWord(1, "line", chosen)
}

internal fun ImeTestSession.aDifferentHandwritingChoiceNeedsAFreshPressToInsert() {
    openHandwritingChoices()
    val down = SystemClock.uptimeMillis()
    val insert = onMain {
        val button = ownedPanel().findViewById<View>(R.id.handwriteApplyButton)
        button.touch(MotionEvent.ACTION_DOWN, pressTime = down)
        button
    }
    pickSecondHandwritingWord()
    onMain { insert.touch(MotionEvent.ACTION_UP, pressTime = down) }
    instrumentation.waitForIdleSync()
    onMain {
        check(activeView(R.id.handwriteCanvas) != null) { "Release applied a word picked after the press" }
    }
    expectChat(captions.getString(R.string.assistant_compose))
    expect(screen.first, "hi", 0)
    click("handwriteApplyButton")
    expectChat("line")
    expect(screen.first, "hi", 0)
}

internal fun ImeTestSession.anotherStrokeRetiresThePreviouslySelectedHandwritingWord() {
    val second = openHandwritingChoices()
    val normal = onMain { second.currentTextColor }
    val picked = pickSecondHandwritingWord()
    val firstMarked = onMain {
        check(picked.currentTextColor != normal) { "Selected word has no visible emphasis" }
        val lead = (picked.parent as LinearLayout).getChildAt(0) as TextView
        lead.currentTextColor != normal
    }
    expect(screen.first, "hi", 0)
    captureKeyboard("pen-picked")
    drawHorizontalStroke()
    val automatic = settledHandwritingWord(0, "wave", captions.getString(R.string.handwrite_status_auto, "wave"))
    val stillMarked = onMain {
        val next = (automatic.parent as LinearLayout).getChildAt(1) as TextView
        check(automatic.isSelected && !next.isSelected && next.text.toString() == "line")
        next.currentTextColor != normal
    }
    captureKeyboard("pen-again")
    click("handwriteApplyButton")
    expectChat("wave")
    expect(screen.first, "hi", 0)
    check(!stillMarked) { "Second stroke applied wave while line still looked selected" }
    check(!firstMarked) { "First choice stayed emphasized when line was selected" }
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
    drawHorizontalStroke()
    settledHandwritingWord(0, "wave")
    expectChat("a")
    expectUnclipped(R.id.handwriteTitle, R.id.handwriteStatus, R.id.handwriteApplyButton, R.id.handwriteClearButton,
        R.id.handwriteCanvas)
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
    expectUnclipped(R.id.voiceTitle, R.id.voiceStatus, R.id.voiceClearButton,
        R.id.voiceUseTranscriptButton, R.id.voiceListenButton)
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
