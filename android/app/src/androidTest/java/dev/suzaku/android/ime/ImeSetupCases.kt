package dev.suzaku.android.ime

import android.content.Intent
import android.graphics.Rect
import android.os.SystemClock
import android.provider.Settings
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import java.util.concurrent.TimeUnit

// Seeing an accessibility node does not mean the user can read its
// last line. Check the actual first frame before any scroll or grant.
private fun ImeTestSession.checkTypingReview(automatic: Boolean) = onMain {
    val sheet = checkNotNull(activeView(R.id.smartApproval))
    val scroll = sheet.findViewById<View>(R.id.smartApprovalScroll)
    check(scroll.scrollY == 0)
    for (id in listOf(R.id.smartApprovalTitle, R.id.smartApprovalService, R.id.smartApprovalMessage,
        R.id.smartApprovalCancel, R.id.smartApprovalConfirm)) {
        val view = sheet.findViewById<TextView>(id)
        check(unclipped(view)) {
            "Typing review clips ${view.resources.getResourceEntryName(id)} at ${view.bottom}, viewport ${scroll.height}"
        }
    }
    val trigger = if (automatic) R.string.smart_start_auto else R.string.smart_start_manual
    check(sheet.findViewById<TextView>(R.id.smartApprovalMessage).text == captions.getString(trigger))
    val label = if (automatic) R.string.smart_start_confirm_auto else R.string.smart_start_confirm_manual
    check(sheet.findViewById<TextView>(R.id.smartApprovalConfirm).text == captions.getString(label))
    check(sheet.findViewById<TextView>(R.id.smartApprovalTuning).text.isNotBlank())
    check(sheet.findViewById<TextView>(R.id.smartApprovalScope).text == captions.getString(R.string.smart_start_scope))
}

private fun ImeTestSession.withSavedTypingProfile(
    automatic: Boolean = true,
    test: (ModelCredentialStore, java.util.concurrent.ConcurrentLinkedQueue<String>) -> Unit,
) {
    val app = context.applicationContext as ImePreviewApplication
    val store = ModelCredentialStore(app)
    val local = SmartRequests.localSelected(app)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    check(store.entry() == null && AssistantAccess.smart(app).read() == null && AssistantAccess(app).read() == null)
    app.sample = { _, spelling, _, _ ->
        calls.add(spelling)
        arrayOf("ok", "$spelling together.")
    }
    try {
        store.save(ImePreviewApplication.PREVIEW_ENDPOINT, "disposable-fixture".toByteArray(), null)
        val profile = ByokProfile("fixture", "chat-completions", TypingOptions(automatic = automatic))
        ByokDefaults(app, 0).remember(checkNotNull(store.entry()), profile, AssistantAccess.Task.SMART)
        onMain { SmartRequests.selectLocal(app, true) }
        test(store, calls)
    } finally {
        app.sample = null
        val entry = store.entry()
        if (entry?.endpoint == ImePreviewApplication.PREVIEW_ENDPOINT) store.clear(entry)
        onMain { SmartRequests.selectLocal(app, local) }
    }
}

internal fun ImeTestSession.visibleAiKeyEnablesTypingInPlaceWithoutSendingTheLocalSpelling() {
    withSavedTypingProfile { _, calls ->
        val keys = bounds(R.id.keyboardRows)
        val control = bounds(R.id.smartPause)
        expectUnclipped(R.id.smartPause, R.id.toolPanel, R.id.toolAssistant)
        check(imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_start))
        check(imeView("smartAction") == null)
        type("we ca")
        expect(screen.first, "we ca", 0)
        check(bounds(R.id.smartPause) == control)
        captureKeyboard("ai-start")
        click("smartPause")
        await("review in the same keyboard") {
            imeView("smartApprovalService")?.text?.let {
                it.contains(ImePreviewApplication.PREVIEW_ENDPOINT) && it.contains("fixture") &&
                    !it.contains("disposable-fixture")
            } == true
        }
        expectUnclipped(R.id.smartApprovalCancel, R.id.smartApprovalConfirm)
        captureKeyboard("ai-approval")
        checkTypingReview(automatic = true)
        click("smartApprovalCancel")
        check(AssistantAccess.smart(context).read() == null && SmartRequests.localSelected(context))
        check(bounds(R.id.keyboardRows) == keys && calls.isEmpty())
        expect(screen.first, "we ca", 0)
        click("smartPause")
        click("smartApprovalConfirm")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(!SmartRequests.localSelected(context) && AssistantAccess(context).read() == null)
        check(AssistantAccess.smart(context).read()?.model == "fixture")
        check(bounds(R.id.smartPause) == control && bounds(R.id.keyboardRows) == keys)
        key("n")
        expect(screen.first, "we can", 0)
        SystemClock.sleep(950)
        check(calls.isEmpty())
        captureKeyboard("ai-manual")
        click("smartAction")
        await("only a tap sent the existing draft") {
            imeView("smartAction")?.contentDescription?.contains("we can together") == true
        }
        check(calls.toList() == listOf("we can"))
        expect(screen.first, "we can", 0)
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        click("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(calls.size == 1 && bounds(R.id.keyboardRows) == keys)
    }
}

internal fun ImeTestSession.backDismissesOnlyTheOfferAndNewTypingAfterApprovalCanRunAutomatically() {
    withSavedTypingProfile { _, calls ->
        val keys = bounds(R.id.keyboardRows)
        click("smartPause")
        awaitApproval()
        check(imeView("smartApprovalTitle")?.text == captions.getString(R.string.smart_start_title))
        check(imeView("keyboardRows") == null && imeView("toolAssistant") == null)
        instrumentation.sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
        await("back returned to typing only") {
            imeView("smartApproval") == null && imeView("smartPause") != null
        }
        check(AssistantAccess.smart(context).read() == null && calls.isEmpty())
        check(bounds(R.id.keyboardRows) == keys)
        click("smartPause")
        click("smartApprovalConfirm")
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        check(calls.isEmpty() && !SmartRequests.localSelected(context))
        type("team")
        await("a fresh spelling runs after a pause") {
            imeView("smartAction")?.contentDescription?.contains("team together") == true
        }
        check(calls.toList() == listOf("team") && AssistantAccess(context).read() == null)
        expect(screen.first, "team", 0)
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        check(SmartRequests.localSelected(context) && bounds(R.id.keyboardRows) == keys)
        expect(screen.first, "team", 0)
    }
}

internal fun ImeTestSession.firstAiKeyWithOneSavedServiceProposesItsPresetWithoutAuthorizingChat() {
    val store = ModelCredentialStore(context)
    check(ByokServices.read(context).slots.isEmpty())
    val local = SmartRequests.localSelected(context)
    try {
        // No model request or editor text. Exercise the fresh-save path
        // without a pre-existing grant, remembered model or chat history.
        store.save(ByokExamples.OPENAI, "disposable-fixture".toByteArray(), null)
        val keys = bounds(R.id.keyboardRows)
        captureKeyboard("ai-blank")
        click("smartPause")
        awaitApproval()
        val label = checkNotNull(imeView("smartApprovalService")?.text)
        check(label.contains(ByokExamples.OPENAI) && label.contains(ByokTemplate.OPENAI.initial.model))
        captureKeyboard("ai-config")
        checkTypingReview(automatic = true)
        click("smartApprovalConfirm")
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        val granted = checkNotNull(AssistantAccess.smart(context).read())
        check(ByokProfile.from(granted) == ByokTemplate.OPENAI.initial && granted.matches(store.entry()))
        check(AssistantAccess(context).read() == null)
        expect(screen.first, "")
        check(bounds(R.id.keyboardRows) == keys)
        captureKeyboard("ai-ready")
    } finally {
        val entry = store.entry()
        if (entry?.endpoint == ByokExamples.OPENAI) store.clear(entry)
        onMain { SmartRequests.selectLocal(context, local) }
    }
}

internal fun ImeTestSession.aNewModelOrMultipleServicesRequireAnExplicitSetupChoice() {
    val first = ModelCredentialStore(context)
    val second = ModelCredentialStore(context, 1)
    check(ByokServices.read(context).slots.isEmpty())
    try {
        first.save(ImePreviewApplication.PREVIEW_ENDPOINT, "disposable-fixture".toByteArray(), null)
        for (reason in listOf(R.string.smart_start_model, R.string.smart_start_choose)) {
            if (reason == R.string.smart_start_choose) {
                second.save(ByokExamples.DEEPSEEK, "second-fixture".toByteArray(), null)
            }
            click("smartPause")
            await("open setup without an automatic provider selection") {
                imeView("smartApprovalMessage")?.text == captions.getString(reason)
            }
            val action = if (reason == R.string.smart_start_choose) R.string.smart_start_select else R.string.smart_start_setup
            check(imeView("smartApprovalConfirm")?.text == captions.getString(action))
            click("smartApprovalCancel")
            check(AssistantAccess.smart(context).read() == null)
            check(AssistantAccess(context).read() == null)
        }
    } finally {
        if (second.entry()?.endpoint == ByokExamples.DEEPSEEK) second.clear(second.entry())
        if (first.entry()?.endpoint == ImePreviewApplication.PREVIEW_ENDPOINT) first.clear(first.entry())
    }
}

internal fun ImeTestSession.choosingTheFirstOfSeveralServicesLeadsToTypingWithoutGrantingIt() {
    withSavedTypingProfile { _, calls ->
        val second = ModelCredentialStore(context, 1)
        try {
            second.save(ByokExamples.DEEPSEEK, "second-fixture".toByteArray(), null)
            click("smartPause")
            await("choose one service") {
                imeView("smartApprovalConfirm")?.text == captions.getString(R.string.smart_start_select)
            }
            followTypingSetup { form ->
                await("secure setup lists both choices") {
                    onMain {
                        val list = activeView(R.id.serviceChoices) as? android.widget.ListView ?: return@onMain false
                        if (list.childCount == 0) return@onMain false
                        check(list.count == 2 && list.getItemAtPosition(0).toString()
                            .contains(ImePreviewApplication.PREVIEW_ENDPOINT))
                        list.performItemClick(list.getChildAt(0), 0, list.getItemIdAtPosition(0))
                    }
                }
                await("selected service awaits a separate typing decision") {
                    onMain {
                        form.hasWindowFocus() && form.findViewById<View>(R.id.tabTyping).isSelected &&
                            form.findViewById<View>(R.id.smartEnable).isShown &&
                            form.findViewById<TextView>(R.id.assistantModel).text.toString() == "fixture"
                    }
                }
                check(calls.isEmpty() && AssistantAccess.smart(context).read() == null)
                check(AssistantAccess(context).read() == null)
            }
        } finally {
            if (second.entry()?.endpoint == ByokExamples.DEEPSEEK) second.clear(second.entry())
        }
    }
}

internal fun ImeTestSession.customServiceWithoutAModelGoesStraightToTheModelPage() {
    val store = ModelCredentialStore(context)
    check(ByokServices.read(context).slots.isEmpty())
    try {
        store.save(ImePreviewApplication.PREVIEW_ENDPOINT, "disposable-fixture".toByteArray(), null)
        click("smartPause")
        followTypingSetup { form ->
            await("model choice required") {
                onMain {
                    form.hasWindowFocus() && form.findViewById<View>(R.id.tabModel).isSelected &&
                        form.findViewById<TextView>(R.id.assistantModel).let { it.isShown && it.text.isEmpty() }
                }
            }
            check(AssistantAccess.smart(context).read() == null && AssistantAccess(context).read() == null)
        }
    } finally {
        if (store.entry()?.endpoint == ImePreviewApplication.PREVIEW_ENDPOINT) store.clear(store.entry())
    }
}

internal fun ImeTestSession.firstAiActivationStaysManualForATapOnlyProfile() {
    withSavedTypingProfile(automatic = false) { _, calls ->
        click("smartPause")
        await("manual permission copy") {
            imeView("smartApprovalMessage")?.text?.contains(captions.getString(R.string.smart_start_manual)) == true
        }
        awaitApproval()
        checkTypingReview(automatic = false)
        click("smartApprovalConfirm")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(AssistantAccess.smart(context).read()?.typing?.automatic == false)
        type("hello")
        SystemClock.sleep(950)
        check(calls.isEmpty())
        click("smartAction")
        await("one tap-only request") { calls.size == 1 }
    }
}

internal fun ImeTestSession.aLongServiceReviewKeepsItsFullAddressAndBothActionsWithoutSending() {
    val app = context.applicationContext as ImePreviewApplication
    val store = ModelCredentialStore(app)
    val endpoint = "https://smart.example.invalid:8443/" + "route/".repeat(12) + "v1/chat/completions"
    val profile = ByokProfile("trial-" + "model-".repeat(12) + "end")
    val previous = SmartRequests.localSelected(app)
    check(store.entry() == null && AssistantAccess.smart(app).read() == null)
    try {
        store.save(endpoint, "disposable-fixture".toByteArray(), null)
        ByokDefaults(app, 0).remember(checkNotNull(store.entry()), profile, AssistantAccess.Task.SMART)
        onMain { SmartRequests.selectLocal(app, true) }
        type("we")
        expect(screen.first, "we", 0)
        val before = bounds(R.id.keyboardRows)
        click("smartPause")
        awaitApproval()
        val buttons = listOf(R.id.smartApprovalCancel, R.id.smartApprovalConfirm)
        val actions = buttons.map(::bounds)
        val footer = onMain {
            val panel = checkNotNull(activeView(R.id.smartApproval))
            val service = panel.findViewById<TextView>(R.id.smartApprovalService)
            val scroll = panel.findViewById<android.widget.ScrollView>(R.id.smartApprovalScroll)
            check(service.text.toString() == "$endpoint\n${profile.model}")
            check((0 until service.lineCount).all { service.layout.getEllipsisCount(it) == 0 })
            check(service.layout.getLineEnd(service.lineCount - 1) == service.length())
            val scope = panel.findViewById<TextView>(R.id.smartApprovalScope)
            check(scope.text == captions.getString(R.string.smart_start_scope))
            // The IME can use the app language while the process default still follows the OS.
            check(panel.context.resources.configuration.locales[0] == captions.configuration.locales[0])
            check(panel.findViewById<TextView>(R.id.smartApprovalTuning).text == panel.context.describeTyping(profile))
            scroll.scrollTo(0, scroll.getChildAt(0).height)
            scope
        }
        await("end of the review can be read above its actions") {
            onMain {
                val rect = Rect()
                footer.getLocalVisibleRect(rect) && rect.bottom == footer.height
            }
        }
        expectUnclipped(*buttons.toIntArray())
        check(buttons.map(::bounds) == actions)
        leaveAction(R.id.smartApprovalConfirm, false)
        check(imeView("smartApprovalConfirm") != null && AssistantAccess.smart(app).read() == null)
        click("smartApprovalCancel")
        check(bounds(R.id.keyboardRows) == before)
        expect(screen.first, "we", 0)
        check(AssistantAccess.smart(app).read() == null && AssistantAccess(app).read() == null)
    } finally {
        store.entry()?.takeIf { it.endpoint == endpoint }?.let { store.clear(it) }
        onMain { SmartRequests.selectLocal(app, previous) }
    }
}

internal fun ImeTestSession.slidingOffTheModeKeyDoesNotOpenAnOfferOrSwitchSources() {
    withSavedTypingProfile { _, calls ->
        type("we")
        for (back in listOf(false, true)) {
            leaveAction(R.id.smartPause, back)
            check(imeView("smartApproval") == null && imeView("smartPause") != null) {
                "Sliding off the AI key opened the review"
            }
        }
        click("smartPause")
        awaitApproval()
        click("smartApprovalConfirm")
        await("manual action for the current draft") { imeView("smartAction") != null }
        leaveAction(R.id.smartPause, true)
        check(imeView("smartAction") != null && !SmartRequests.localSelected(context))
        click("smartPause")
        expectMode(R.string.keyboard_local)
        leaveAction(R.id.smartPause, false)
        check(imeView("smartAction") == null && SmartRequests.localSelected(context))
        expect(screen.first, "we", 0)
        check(calls.isEmpty())
    }
}

internal fun ImeTestSession.changingTheTriggerUnderAHeldApprovalNeverEnablesTheNewProfile() {
    withSavedTypingProfile(automatic = false) { store, calls ->
        type("we")
        click("smartPause")
        val button = awaitApproval()
        check(imeView("smartApprovalConfirm")?.text == captions.getString(R.string.smart_start_confirm_manual))
        val time = SystemClock.uptimeMillis()
        onMain { button.touch(MotionEvent.ACTION_DOWN, pressTime = time) }
        val changed = ByokProfile("fixture-next", "chat-completions", TypingOptions(automatic = true))
        ByokDefaults(context, 0).remember(checkNotNull(store.entry()), changed, AssistantAccess.Task.SMART)
        onMain { button.touch(MotionEvent.ACTION_UP, pressTime = time) }
        instrumentation.waitForIdleSync()
        byokWorker.submit {}.get(5, TimeUnit.SECONDS)
        await("the stale approval is gone") { imeView("smartApprovalConfirm") == null }
        if (imeView("smartApprovalCancel") != null) click("smartApprovalCancel")
        check(calls.isEmpty() && AssistantAccess.smart(context).read() == null)
        expect(screen.first, "we", 0)
        click("smartPause")
        awaitApproval()
        check(imeView("smartApprovalConfirm")?.text == captions.getString(R.string.smart_start_confirm_auto))
        check(imeView("smartApprovalService")?.text?.contains("fixture-next") == true)
        click("smartApprovalCancel")
        check(calls.isEmpty() && AssistantAccess.smart(context).read() == null)
    }
}

internal fun ImeTestSession.replacingTheServiceAndTriggerUnderAPressedConfirmationLeavesBothTasksOff() {
    withSavedTypingProfile(automatic = false) { first, calls ->
        val second = ModelCredentialStore(context, 1)
        val endpoint = "https://second.example.invalid/v1/chat/completions"
        check(!second.occupied())
        try {
            type("we")
            click("smartPause")
            val oldButton = awaitApproval()
            checkTypingReview(automatic = false)
            val down = SystemClock.uptimeMillis()
            onMain { oldButton.touch(MotionEvent.ACTION_DOWN, pressTime = down) }
            second.save(endpoint, "second-fixture".toByteArray(), null)
            val changed = ByokProfile("another", "chat-completions", TypingOptions(automatic = true))
            ByokDefaults(context, 1).remember(checkNotNull(second.entry()), changed, AssistantAccess.Task.SMART)
            first.clear(checkNotNull(first.entry()))
            onMain { oldButton.touch(MotionEvent.ACTION_UP, pressTime = down) }
            instrumentation.waitForIdleSync()
            byokWorker.submit {}.get(5, TimeUnit.SECONDS)
            await("retired service cannot be approved") { imeView("smartApprovalConfirm") == null }
            if (imeView("smartApprovalCancel") != null) click("smartApprovalCancel")
            check(AssistantAccess.smart(context).read() == null && SmartRequests.localSelected(context))
            click("smartPause")
            awaitApproval()
            checkTypingReview(automatic = true)
            check(imeView("smartApprovalService")?.text?.contains(endpoint) == true)
            onMain { oldButton.performClick() }
            byokWorker.submit {}.get(5, TimeUnit.SECONDS)
            check(imeView("smartApprovalConfirm") != null)
            click("smartApprovalCancel")
            check(calls.isEmpty() && AssistantAccess.smart(context).read() == null)
            check(AssistantAccess(context).read() == null && SmartRequests.localSelected(context))
            expect(screen.first, "we", 0)
        } finally {
            val entry = second.entry()
            if (entry?.endpoint == endpoint) second.clear(entry)
        }
    }
}

internal fun ImeTestSession.aStaleTypingReviewCannotAuthorizeAReplacementOrFollowTheEditor() {
    withSavedTypingProfile { store, calls ->
        click("smartPause")
        val stale = awaitApproval()
        val old = checkNotNull(store.entry())
        store.save(old.endpoint, "changed-fixture".toByteArray(), old)
        onMain { stale.performClick() }
        await("old approval rejected") { imeView("smartApprovalConfirm") == null }
        check(AssistantAccess.smart(context).read() == null)
        if (imeView("smartApprovalCancel") != null) click("smartApprovalCancel")
        click("smartPause")
        val previous = awaitApproval()
        focus(screen.second, R.string.candidate_empty)
        onMain { previous.performClick() }
        byokWorker.submit {}.get(5, TimeUnit.SECONDS)
        check(imeView("smartApproval") == null && calls.isEmpty())
        check(AssistantAccess.smart(context).read() == null)
        expect(screen.second, "")
    }
}

private fun ImeTestSession.awaitApproval(): View {
    bounds(R.id.smartApprovalConfirm)
    return onMain { checkNotNull(activeView(R.id.smartApprovalConfirm)) }
}

internal fun ImeTestSession.aiKeyWithoutAServiceKeepsTheEditorUntilSetupIsRequested() {
    check(ByokServices.read(context).slots.isEmpty())
    type("hello")
    click("smartPause")
    await("missing service guidance") {
        imeView("smartApprovalMessage")?.text == captions.getString(R.string.smart_start_key)
    }
    expect(screen.first, "hello", 0)
    expectUnclipped(R.id.smartApprovalConfirm, R.id.smartApprovalCancel)
    followTypingSetup { setup ->
        await("setup opened") { onMain { setup.hasWindowFocus() } }
        onMain { check(screen.first.text.toString() == "hello") }
    }
}

private fun ImeTestSession.followTypingSetup(test: (ModelCredentialActivity) -> Unit) {
    val monitor = instrumentation.addMonitor(ModelCredentialActivity::class.java.name, null, false)
    try {
        click("smartApprovalConfirm")
        val setup = instrumentation.waitForMonitorWithTimeout(monitor, 10_000) as ModelCredentialActivity
        try {
            onMain {
                check(setup.intent.action == ModelCredentialActivity.SET_UP_TYPING)
                check(setup.intent.extras == null && setup.intent.data == null)
            }
            test(setup)
        } finally {
            instrumentation.finishTestWindows(setup)
        }
    } finally {
        instrumentation.removeMonitor(monitor)
    }
}

// A user can stay in settings past the launch animation. Closing the
// panel too early races the editor's stop and can mask a lost field.
private fun ImeTestSession.awaitPanelOverEditor(home: SuzakuPanelActivity, typing: Boolean = false) {
    await("control panel over a stopped editor") {
        onMain {
            val stage = ActivityLifecycleMonitorRegistry.getInstance().getLifecycleStageOf(screen)
            check(!screen.isFinishing && !screen.isDestroyed) {
                "Settings discarded the original editor at $stage"
            }
            home.hasWindowFocus() && (!typing || home.findViewById<View>(R.id.typingScroll).isShown) &&
                stage == Stage.STOPPED
        }
    }
}

internal fun ImeTestSession.localModeOpensTheControlPanelDirectlyWithoutPassingTheDraft() {
    expectMode(R.string.keyboard_local)
    val button = bounds(R.id.toolPanel)
    type("hello")
    expect(screen.first, "hello", 0)
    check(bounds(R.id.toolPanel) == button)
    val monitor = instrumentation.addMonitor(SuzakuPanelActivity::class.java.name, null, false)
    try {
        click("toolPanel")
        val home = instrumentation.waitForMonitorWithTimeout(monitor, 10_000) as SuzakuPanelActivity
        try {
            awaitPanelOverEditor(home)
            onMain {
                check(home.intent.data == null && home.intent.extras == null && home.intent.clipData == null)
                check(screen.first.text.toString() == "hello")
            }
            instrumentation.sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
            await("one Back returns to the original editor and caret") {
                onMain {
                    screen.hasWindowFocus() && screen.currentFocus === screen.first &&
                        screen.first.selectionStart == 5 && screen.first.selectionEnd == 5
                }
            }
            expect(screen.first, "hello")
            expect(screen.second, "")
        } finally {
            instrumentation.finishTestWindows(home)
        }
    } finally {
        instrumentation.removeMonitor(monitor)
    }
}

internal fun ImeTestSession.typingGearOpensOnlyTheAppTypingTabAndReadsItBackOnReturn() {
    val original = bounds(R.id.imePanel)
    type("hi")
    expect(screen.first, "hi", 0)
    showTool(R.id.toolSettings)
    val monitor = instrumentation.addMonitor(SuzakuPanelActivity::class.java.name, null, false)
    try {
        click("toolSettings")
        val home = instrumentation.waitForMonitorWithTimeout(monitor, 10_000) as SuzakuPanelActivity
        try {
            awaitPanelOverEditor(home, typing = true)
            onMain {
                check(home.intent.action == Intent.ACTION_APPLICATION_PREFERENCES)
                check(home.intent.data == null && home.intent.extras == null && home.intent.clipData == null)
                check(screen.first.text.toString() == "hi")
                for (id in listOf(R.id.panelHandRight, R.id.panelSettingsNumberRow, R.id.panelSettingsHapticFeedback)) {
                    val control = home.findViewById<View>(id)
                    check(control.isShown && control.isEnabled)
                    control.performClick()
                }
            }
        } finally {
            onMain { home.finish() }
        }
    } finally {
        instrumentation.removeMonitor(monitor)
    }
    focus(screen.second, R.string.candidate_empty)
    onMain {
        check(screen.first.text.toString() == "hi")
        check(screen.first.selectionStart == 2 && screen.first.selectionEnd == 2)
    }
    awaitPanel("right hand set in the launcher") { it.left > original.left && it.right == original.right }
    await("launcher number row and haptics") {
        onMain {
            val rows = activeView(R.id.keyboardRows) as? LinearLayout ?: return@onMain false
            rows.childCount == 5 && !softButton("1").isHapticFeedbackEnabled
        }
    }
    key("1")
    expect(screen.second, "1", 0)
    fun action() = onMain {
        val rows = ownedPanel().findViewById<ViewGroup>(R.id.keyboardRows)
        val row = rows.getChildAt(rows.childCount - 1) as ViewGroup
        row.getChildAt(row.childCount - 1).contentDescription.toString()
    }
    check(action() == finishTyping)
    key(finishTyping)
    expect(screen.second, "1")
    // Android can supply Next instead of Enter on the middle editor.
    check(action() in listOf("Enter", "Next", "Done").map(::keyCaption))
    check(onMain { screen.second.hasFocus() })
}

internal fun ImeTestSession.hybridApprovalDismissalKeepsTheCurrentLocalWordsAndGridUsable() {
    withSavedTypingProfile { _, calls ->
        chooseLanguage("languageChinese")
        val spelling = "mingtianxiawuqu"
        type(spelling)
        expect(screen.first, spelling, 0)
        expandCandidates()
        chooseGridWord("明天")
        expect(screen.first, "明天xiawuqu", 0)
        await("local words before setup") {
            onMain { (activeView(R.id.candidateArea) as? SuzakuCandidateViewport)?.onPull != null }
        }
        click("smartPause")
        awaitApproval()
        click("smartApprovalCancel")
        await("returned to local typing") { imeView("smartApproval") == null && imeView("keyboardRows") != null }
        check(onMain { (activeView(R.id.candidateArea) as? SuzakuCandidateViewport)?.onPull != null }) {
            "Declining setup orphaned the local strip"
        }
        expect(screen.first, "明天xiawuqu", 0)
        key("Backspace")
        expect(screen.first, spelling, 0)
        expandCandidates()
        chooseGridWord("明天下午去")
        expect(screen.first, "明天下午去")
        check(calls.isEmpty() && SmartRequests.localSelected(context) && AssistantAccess.smart(context).read() == null)
    }
}
