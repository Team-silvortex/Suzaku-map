package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.os.Build
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import java.util.concurrent.TimeUnit

internal fun ImeTestSession.aNumberInALiveSpellingDoesNotPromiseAPrivateWord() {
    changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
    val requests = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        requests.add(spelling)
        arrayOf("ok", "1book club")
    }) {
        key("1")
        expect(screen.first, "1", 0)
        expectMode(R.string.keyboard_auto, R.string.tune_balanced)
        val local = checkNotNull(imeView("smartPause"))
        check(local.isEnabled && local.isClickable && !local.isLongClickable)
        check(local.text == captions.getString(R.string.smart_switch_local))
        check(local.contentDescription == captions.getString(R.string.smart_pause))
        check(imeView("candidateStrip") != null && imeView("smartAction") == null)
        expectUnclipped(R.id.smartPause)
        captureKeyboard("digit-first")
        type("book")
        expect(screen.first, "1book", 0)
        await("typing letters makes the same spelling eligible") { requests.toList() == listOf("1book") }
    }
}

internal fun ImeTestSession.hybridKeepsItsModeAndSourceKeyWhileWaitingForLetters() {
    changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
    val requests = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withHybrid({ _, spelling ->
        requests.add(spelling)
        arrayOf("ok", "1book club")
    }) {
        chooseLanguage("languageEnglish")
        expectMode(R.string.hybrid_auto)
        val keys = bounds(R.id.keyboardRows)
        val source = bounds(R.id.smartPause)
        key("1")
        expect(screen.first, "1", 0)
        expectMode(R.string.hybrid_auto)
        check(bounds(R.id.smartPause) == source && bounds(R.id.keyboardRows) == keys)
        check(imeView("smartPause")?.isClickable == true)
        check(imeView("smartAction") == null && imeView("candidateStrip") != null)
        check(requests.isEmpty())
        type("book")
        waitForHybrid("club")
        check(imeView("candidateStrip") != null && requests.toList() == listOf("1book"))
        check(bounds(R.id.smartPause) == source && bounds(R.id.keyboardRows) == keys)
        captureKeyboard("digit-hybrid")
        click("smartAction")
        await("the full English continuation") { imeView("fanPreview")?.text?.toString() == "1book club" }
        expect(screen.first, "1book", 0)
    }
}

internal fun ImeTestSession.pausingWithADigitKeepsTheSameWordManualWhenLettersArrive() {
    changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
    val requests = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        requests.add(spelling)
        arrayOf("ok", "1book club")
    }) {
        key("1")
        expect(screen.first, "1", 0)
        check(imeView("smartPause")?.isClickable == true) { "Cannot choose Local before typing letters" }
        click("smartPause")
        expectMode(R.string.keyboard_pause)
        check(SmartRequests.localSelected(context))
        expect(screen.first, "1", 0)
        click("smartPause")
        check(!SmartRequests.localSelected(context))
        type("book")
        expect(screen.first, "1book", 0)
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        await("same word needs an explicit request") { imeView("smartAction")?.isClickable == true }
        check(requests.isEmpty())
        click("smartAction")
        await("only this word was requested") { requests.toList() == listOf("1book") }
        expect(screen.first, "1book", 0)
    }
}

internal fun ImeTestSession.changingChatWhileTypingWaitsNeverReroutesOrResubmitsTheDraft() {
    val app = context.applicationContext as ImePreviewApplication
    val chatSlot = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val typing = AssistantAccess.smart(app)
    val waiting = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val questions = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    val completions = java.util.concurrent.ConcurrentLinkedQueue<String>()
    check(chatSlot.entry() == null && chat.read() == null)
    withSmartModel({ _, spelling ->
        completions.add(spelling)
        waiting.countDown()
        check(release.await(10, TimeUnit.SECONDS))
        arrayOf("ok", "你好", "你号")
    }) {
        try {
            val approved = checkNotNull(typing.read())
            chatSlot.save(ImePreviewApplication.CHAT_ENDPOINT, "disposable-chat".toByteArray(), null)
            val entry = checkNotNull(chatSlot.entry())
            chat.enable(entry, "original", "chat-completions", null)
            app.chat = { turns ->
                questions.add(turns.toList())
                arrayOf("ok", "A separate answer.")
            }
            chooseLanguage("languageChinese")
            type("nihao")
            check(waiting.await(3, TimeUnit.SECONDS))
            chat.enable(entry, "updated", "chat-completions", checkNotNull(chat.read()))
            drainTyping(release)
            await("the original approved typing reply") { imeView("smartSecond")?.text?.toString() == "你号" }
            check(typing.read() == approved && questions.isEmpty())
            expect(screen.first, "nihao", 0)
            click("toolAssistant")
            await("only the chat profile changed") {
                imeView("assistantResult")?.text == captions.getString(R.string.assistant_ready, "updated")
            }
            type("hi")
            leaveAction(R.id.assistantSend, true)
            check(questions.isEmpty())
            click("assistantSend")
            await("a fresh chat question") { imeView("assistantResult")?.text == "A separate answer." }
            click("toolAssistant")
            await("return to the already displayed typing choices") { imeView("smartSecond")?.text?.toString() == "你号" }
            check(questions.toList() == listOf(listOf("hi")))
            check(completions.toList() == listOf("nihao"))
            expect(screen.first, "nihao", 0)
            expect(screen.second, "")
        } finally {
            release.countDown()
            app.chat = null
            chatSlot.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let(chatSlot::clear)
        }
    }
}

internal fun ImeTestSession.replacingTypingWhileChatWaitsKeepsTheReplyAndProtectsTheOldDraft() {
    val app = context.applicationContext as ImePreviewApplication
    val second = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val typing = AssistantAccess.smart(app)
    val pending = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val questions = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    val completions = java.util.concurrent.ConcurrentLinkedQueue<String>()
    check(second.entry() == null && chat.read() == null)
    withSmartModel({ _, spelling ->
        completions.add(spelling)
        arrayOf("ok", "$spelling can meet")
    }) {
        try {
            second.save(ImePreviewApplication.CHAT_ENDPOINT, "disposable-chat".toByteArray(), null)
            chat.enable(checkNotNull(second.entry()), "chat", "chat-completions", null)
            val recipient = checkNotNull(chat.read())
            app.chat = { turns ->
                questions.add(turns.toList())
                pending.countDown()
                check(release.await(10, TimeUnit.SECONDS))
                arrayOf("ok", "Try a shorter greeting.")
            }
            type("hi")
            expect(screen.first, "hi", 0)
            click("toolAssistant")
            await("independent chat profile") {
                imeView("assistantResult")?.text == captions.getString(R.string.assistant_ready, "chat")
            }
            type("shorter")
            click("assistantSend")
            check(pending.await(3, TimeUnit.SECONDS))
            val previous = checkNotNull(typing.read())
            typing.enable(checkNotNull(ModelCredentialStore(app).entry()), "new-typing", "chat-completions",
                previous, TypingOptions(5_000, 3, false))
            check(typing.read()?.model == "new-typing" && chat.read() == recipient)
            release.countDown()
            await("only the explicitly asked question reaches chat") {
                imeView("assistantResult")?.text == "Try a shorter greeting."
            }
            click("toolAssistant")
            expect(screen.first, "hi", 0)
            await("the old text stays in this editor") {
                imeView("candidateStrip") != null && imeView("smartAction") == null &&
                    imeView("smartPause")?.contentDescription == captions.getString(R.string.smart_start_protected)
            }
            check(completions.isEmpty())
            repeat(2) { key("Backspace") }
            expect(screen.first, "")
            type("we")
            click("smartAction")
            await("only the next draft uses the new typing profile") {
                imeView("smartAction")?.contentDescription?.contains("we can meet") == true
            }
            expect(screen.first, "we", 0)
            check(completions.toList() == listOf("we") && questions.toList() == listOf(listOf("shorter")))
        } finally {
            release.countDown()
            app.chat = null
            second.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let(second::clear)
        }
    }
}

// A sample returning on the worker thread does not yet free the slot.
// Observe the actual main-thread handoff before testing the next tap.
internal fun ImeTestSession.drainTyping(release: java.util.concurrent.CountDownLatch) {
    val worker = java.util.concurrent.CountDownLatch(1)
    val observer = onMain { checkNotNull(SmartRequests.onWorkerReturned) }
    val observe: () -> Unit = {
        observer()
        worker.countDown()
    }
    onMain { SmartRequests.onWorkerReturned = observe }
    try {
        release.countDown()
        check(worker.await(3, TimeUnit.SECONDS))
        instrumentation.waitForIdleSync()
    } finally {
        onMain { if (SmartRequests.onWorkerReturned === observe) SmartRequests.onWorkerReturned = observer }
    }
}

internal fun ImeTestSession.replacingTypingDuringARequestKeepsChatAndTheLiteralSpelling() {
    val app = context.applicationContext as ImePreviewApplication
    val typing = ModelCredentialStore(app)
    val other = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val held = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val calls = java.util.concurrent.atomic.AtomicInteger()
    check(other.entry() == null && chat.read() == null)
    try {
        other.save(ImePreviewApplication.CHAT_ENDPOINT, "disposable-chat".toByteArray(), null)
        chat.enable(checkNotNull(other.entry()), "chat", "chat-completions", null)
        val recipient = checkNotNull(chat.read())
        withSmartModel({ _, _ ->
            calls.incrementAndGet()
            held.countDown()
            check(release.await(10, TimeUnit.SECONDS))
            arrayOf("ok", "过期", "迟到")
        }) {
            chooseLanguage("languageChinese")
            try {
                type("nihao")
                check(held.await(3, TimeUnit.SECONDS))
                val previous = checkNotNull(typing.entry())
                typing.save(previous.endpoint, "disposable-new".toByteArray(), previous)
                check(checkNotNull(typing.entry()) != previous && AssistantAccess.smart(app).read() == null)
                drainTyping(release)
                await("the existing spelling is back in Local without a stale answer") {
                    imeView("smartAction") == null && imeView("candidateStrip") != null
                }
                expect(screen.first, "nihao", 0)
                check(imeView("smartSecond") == null && imeView("fanArc") == null)
                check(chat.read() == recipient)
                key(finishTyping)
                expect(screen.first, "nihao")
                check(calls.get() == 1)
            } finally {
                release.countDown()
            }
        }
    } finally {
        release.countDown()
        other.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let(other::clear)
    }
}

internal fun ImeTestSession.aTypingGrantNeverOverridesPrivateOrConversionOnlyEditors() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ -> calls.incrementAndGet(); arrayOf("empty") }) {
        onMain {
            screen.second.inputType = 0x000ac001
            screen.second.imeOptions = 0x40000006
        }
        focus(screen.second, R.string.candidate_switch_to_convert)
        check(imeView("smartAction") == null && imeView("smartPause") == null)
        click("inputLanguage")
        type("nihao")
        SystemClock.sleep(850)
        check(imeView("smartAction") == null && calls.get() == 0)
        click("candidateStrip", "你好")
        expect(screen.second, "你好")
        onMain { screen.first.imeOptions = EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING }
        focus(screen.first, R.string.candidate_empty)
        check(imeView("smartPause") == null)
        type("nihao")
        expect(screen.first, "nihao", 0)
        SystemClock.sleep(850)
        check(imeView("smartAction") == null && calls.get() == 0)
        focus(screen.password, R.string.candidate_secure_input)
        check(imeView("smartAction") == null && calls.get() == 0)
    }
}

internal fun ImeTestSession.unusableRepliesRetainTheSpellingAndNeverTriggerAnotherCallOrLocalSelection() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        when (calls.size) {
            1 -> arrayOf("invalid") // Truncated or malformed response.
            2 -> arrayOf("ok", "", spelling, "broken\nlabel")
            else -> arrayOf("ok", "你好", "你好", "你好")
        }
    }) {
        chooseLanguage("languageChinese")
        val keys = bounds(R.id.keyboardRows)
        type("nihao")
        fun expectRetry(label: Int, count: Int) {
            await("request $count left an actionable retry") {
                imeView("smartAction")?.let {
                    it.isClickable && it.contentDescription == captions.getString(label)
                } == true
            }
            expect(screen.first, "nihao", 0)
            check(imeView("smartPause")?.isEnabled == true && imeView("candidateStrip") == null)
            check(imeView("smartSecond") == null && imeView("smartCount") == null)
            check(bounds(R.id.keyboardRows) == keys)
            SystemClock.sleep(850)
            check(calls.size == count)
        }
        expectRetry(R.string.smart_retry_invalid, 1)
        click("smartAction")
        expectRetry(R.string.smart_retry_empty, 2)
        captureKeyboard("smart-no-match")
        click("smartAction")
        await("one unique conversion") { imeView("smartAction")?.contentDescription?.contains("你好") == true }
        check(imeView("smartSecond") == null && imeView("smartCount") == null)
        expect(screen.first, "nihao", 0)
        click("smartAction")
        expect(screen.first, "你好")
        check(calls.toList() == List(3) { "nihao" })
    }
}

internal fun ImeTestSession.emptySmartReplyOffersPinyinRepairOnlyAfterSwitchingToLocal() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("empty")
    }) {
        chooseLanguage("languageChinese")
        val keys = bounds(R.id.keyboardRows)
        type("nihoa")
        await("the model did not return a conversion") {
            imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_retry_empty)
        }
        expect(screen.first, "nihoa", 0)
        check(imeView("candidateStrip") == null)
        click("smartPause")
        expect(screen.first, "nihoa", 0)
        check(imeView("smartAction") == null && bounds(R.id.keyboardRows) == keys)
        click("candidateStrip", "你好")
        expect(screen.first, "你好")

        type("xieixe")
        expect(screen.first, "你好xieixe", 2)
        check(onMain { SuzakuNativeBridge.nativeCandidateLabel(1) } == "谢谢")
        key(finishTyping)
        expect(screen.first, "你好xieixe")
        check(calls.toList() == listOf("nihoa"))
    }
}

internal fun ImeTestSession.smartDeadlineKeepsLocalCandidatesAndNeverReplaysOrAppliesTheLateReply() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, text ->
        calls.incrementAndGet()
        release.await(10, TimeUnit.SECONDS)
        returned.countDown()
        arrayOf("ok", "$text stale text.")
    }) {
        try {
            chooseLanguage("languageChinese")
            type("nihao")
            await("request in flight") { calls.get() == 1 }
            val keys = bounds(R.id.keyboardRows)
            await("five second mobile budget exceeded") {
                imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_timeout)
            }
            expect(screen.first, "nihao", 0)
            check(bounds(R.id.keyboardRows) == keys)
            check(imeView("candidateStrip") == null && imeView("smartAction")?.isClickable == true)
            captureKeyboard("smart-timeout")
            click("smartPause")
            check(imeView("smartAction") == null && bounds(R.id.keyboardRows) == keys)
            expect(screen.first, "nihao", 0)
            click("candidateStrip", "你好")
            expect(screen.first, "你好")
            click("smartPause")
        } finally {
            release.countDown()
        }
        check(returned.await(3, TimeUnit.SECONDS))
        instrumentation.waitForIdleSync()
        check(calls.get() == 1 && imeView("fanArc") == null)
        check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_idle))
        expect(screen.first, "你好")
    }
}

internal fun ImeTestSession.slowSmartCallCannotFollowEditsOrMoveToANewField() {
    val wait = java.util.concurrent.CountDownLatch(1)
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, text ->
        calls.incrementAndGet()
        wait.await(6, TimeUnit.SECONDS)
        arrayOf("ok", "$text late result.")
    }) {
        try {
            type("hello")
            await("delayed model call") { calls.get() == 1 }
            expectMode(R.string.keyboard_request, R.string.tune_balanced)
            key("w")
            key("Backspace")
            expect(screen.first, "hello", 0)
            focus(screen.second, R.string.smart_idle)
            click("smartPause")
            type("hello")
            expect(screen.second, "hello", 0)
        } finally {
            wait.countDown()
        }
        SystemClock.sleep(900)
        check(calls.get() == 1)
        check(imeView("smartAction") == null && imeView("candidateStrip") != null)
        check(imeView("fanArc") == null)
        expect(screen.second, "hello", 0)
        click("smartPause")
        focus(screen.password, R.string.candidate_secure_input)
        check(imeView("smartAction") == null)
        expectMode(R.string.keyboard_local)
        expect(screen.password, "")
    }
}

// Rotate the actual activity and let the system rebuild the input view.
// Release the old pointer only after the new dock and span are live.
internal fun ImeTestSession.turnWithDraft(spelling: String, oldKey: String) {
    expect(screen.first, spelling, 0)
    val portrait = bounds(R.id.imePanel)
    val landscape = landscapeFrom(portrait)
    val describe = rotationStatus
    val original = onMain { inputService().currentInputConnection }
    rotationStatus = {
        val field = screen.first
        "${describe?.invoke()} changed=${original !== inputService().currentInputConnection} " +
            "length=${field.length()} caret=${field.selectionStart} span=${BaseInputConnection.getComposingSpanStart(field.text)}"
    }
    val held = onMain {
        val key = softButton(oldKey)
        key.touch(MotionEvent.ACTION_DOWN)
        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        key
    }
    awaitPanel("landscape with the original spelling") {
        landscape(it) && onMain {
            !held.isAttachedToWindow && screen.first.hasFocus() &&
                BaseInputConnection.getComposingSpanStart(screen.first.text) == 0
        }
    }
    onMain { held.touch(MotionEvent.ACTION_UP) }
    expect(screen.first, spelling, 0)
}

internal fun ImeTestSession.restartingKeepsAnAnswerOnlyWithAVerifiedSpellingAndTheCurrentProfile() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    withSmartModel({ _, _ ->
        calls.incrementAndGet()
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("two choices before restarting") { imeView("smartSecond")?.text?.toString() == "你号" }
        val old = onMain { ownedPanel().findViewById<View>(R.id.smartSecond) }
        restartFirstEditor()
        if (Build.VERSION.SDK_INT < 30) {
            // There is no initial suffix to verify with a replacement connection.
            expect(screen.first, "nihao")
            check(imeView("smartSecond") == null && calls.get() == 1)
            return@withSmartModel
        }
        expect(screen.first, "nihao", 0)
        await("verified answer after restart") { imeView("smartSecond")?.text?.toString() == "你号" }
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(calls.get() == 1)
        val access = AssistantAccess.smart(context)
        val profile = checkNotNull(access.read())
        access.enable(checkNotNull(ModelCredentialStore(context).entry()), "different", profile.protocol, profile)
        await("retire the answer on profile change") { imeView("smartSecond") == null }
        restartFirstEditor()
        expect(screen.first, "nihao", 0)
        check(imeView("smartSecond") == null && calls.get() == 1)
        focus(screen.second, R.string.smart_idle)
        onMain { old.performClick() }
        expect(screen.first, "nihao")
        expect(screen.second, "")
        check(calls.get() == 1)
    }
}

internal fun ImeTestSession.rotatingRetainsVisibleChoicesWithoutPayingAgainOrAdoptingTheOldPress() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        arrayOf("ok", "你好", "你号")
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("first converted choice") { imeView("smartSecond")?.text?.toString() == "你号" }
        val portrait = bounds(R.id.imePanel)
        repeat(3) { cycle ->
            for (wide in listOf(true, false)) {
                val original = onMain { inputService().currentInputConnection }
                if (wide) {
                    turnWithDraft("nihao", finishTyping)
                } else {
                    val old = onMain {
                        val panel = ownedPanel()
                        screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
                        panel
                    }
                    awaitPanel("return from landscape $cycle") {
                        it.width() == portrait.width() && !old.isAttachedToWindow
                    }
                }
                expect(screen.first, "nihao", 0)
                await("same two choices after turn $cycle, wide=$wide", {
                    val replaced = onMain { original !== inputService().currentInputConnection }
                    "local=${imeView("candidateStrip") != null} calls=${calls.size} connectionChanged=$replaced"
                }) { imeView("smartSecond")?.text?.toString() == "你号" }
                expectMode(R.string.keyboard_tap, R.string.tune_balanced)
                check(imeView("candidateStrip") == null && calls.size == 1)
            }
        }
        key(finishTyping)
        expect(screen.first, "你好")
        expect(screen.second, "")
        check(calls.toList() == listOf("nihao"))
    }
}

internal fun ImeTestSession.rotationHideAndTwoSourceChangesRetireThePendingAnswerButKeepRetry() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val release = java.util.concurrent.CountDownLatch(1)
    val done = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        if (calls.size == 1) {
            release.await(10, TimeUnit.SECONDS)
            done.countDown()
            arrayOf("ok", "迟到", "过期")
        } else arrayOf("ok", "你好", "你号")
    }) {
        try {
            chooseLanguage("languageChinese")
            type("nihao")
            await("pending completion before rotation") { calls.size == 1 }
            turnWithDraft("nihao", "a")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            hideAndTapEditor { onKeys("j", "s") }
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            check(done.count == 1L)
            drainTyping(release)
            check(done.await(3, TimeUnit.SECONDS))
            await("the new dock is ready for a new tap") {
                imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual)
            }
            check(imeView("smartSecond") == null && calls.size == 1)
            expect(screen.first, "nihao", 0)
            click("smartAction")
            await("the new explicit request wins") { imeView("smartSecond")?.text?.toString() == "你号" }
            key(finishTyping)
            expect(screen.first, "你好")
            check(calls.toList() == listOf("nihao", "nihao"))
        } finally {
            release.countDown()
        }
    }
}

internal fun ImeTestSession.hidingCannotReplayARequestOrReplaceTheVisibleAnswerWithALateReply() {
    val calls = java.util.concurrent.atomic.AtomicInteger()
    val sending = java.util.concurrent.CountDownLatch(1)
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, spelling ->
        calls.incrementAndGet()
        if (spelling == "nihao") {
            arrayOf("ok", "你好", "你号")
        } else {
            sending.countDown()
            release.await(4, TimeUnit.SECONDS)
            returned.countDown()
            arrayOf("ok", "明天", "名田")
        }
    }) {
        chooseLanguage("languageChinese")
        type("nihao")
        await("a displayed conversion") { imeView("smartSecond") != null }
        hideAndTapEditor { onKeys("j", "s") }
        await("the verified same conversion") { imeView("smartSecond") != null }
        check(calls.get() == 1)
        key(finishTyping)
        expect(screen.first, "你好")
        type("mingtian")
        check(sending.await(3, TimeUnit.SECONDS))
        hideAndTapEditor(whileHidden = { release.countDown() }) { click("toolCollapse") }
        check(returned.await(3, TimeUnit.SECONDS))
        expect(screen.first, "你好mingtian", 2)
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        check(imeView("smartSecond") == null && imeView("candidateStrip") == null)
        key(finishTyping)
        expect(screen.first, "你好mingtian")
        check(calls.get() == 2)
    }
}

internal fun ImeTestSession.stoppingThenSwitchingSourcesNeverReplaysAndRetryBecomesReady() {
    val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
    val release = java.util.concurrent.CountDownLatch(1)
    val returned = java.util.concurrent.CountDownLatch(1)
    withSmartModel({ _, spelling ->
        calls.add(spelling)
        if (calls.size == 1) {
            release.await(10, TimeUnit.SECONDS)
            returned.countDown()
            arrayOf("ok", "过期", "迟到")
        } else arrayOf("ok", "你好", "你号")
    }) {
        try {
            chooseLanguage("languageChinese")
            type("nihao")
            await("the first request is blocked") { calls.size == 1 }
            val keys = bounds(R.id.keyboardRows)
            click("smartAction")
            key("Backspace")
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            key("o")
            expect(screen.first, "nihao", 0)
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            click("smartAction")
            await("the previous request still holds its slot") {
                imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_busy)
            }
            check(calls.toList() == listOf("nihao") && bounds(R.id.keyboardRows) == keys)
            release.countDown()
            check(returned.await(3, TimeUnit.SECONDS))
            await("the retry action becomes ready when the old call finally exits") {
                imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual)
            }
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            SystemClock.sleep(850)
            check(calls.size == 1 && imeView("smartSecond") == null && imeView("fanArc") == null)
            expect(screen.first, "nihao", 0)
            click("smartAction")
            await("only a fresh explicit request can return answers") {
                imeView("smartSecond")?.text?.toString() == "你号"
            }
            check(calls.toList() == listOf("nihao", "nihao") && bounds(R.id.keyboardRows) == keys)
            key(finishTyping)
            expect(screen.first, "你好")
        } finally {
            release.countDown()
        }
    }
}
