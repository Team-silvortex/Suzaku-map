package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout

internal fun ImeTestSession.assistantKeyboardSettingsPreserveTheOriginalPageAndUpdateTheKeys() {
    val original = preferences.snapshot()
    val full = bounds(R.id.imePanel)
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
    expectPage(2)
    reviewKeyboard(KeyboardChange.Hand(SuzakuHand.FULL))
    click("assistantDismissTuning")
    click("toolAssistant")
    check(preferences.snapshot() == original)
    reviewKeyboard(KeyboardChange.Hand(SuzakuHand.RIGHT))
    captureKeyboard("lese-hand")
    leaveAction(R.id.assistantApply, true)
    check(imeView("assistantApply") != null)
    check(original == preferences.snapshot())
    click("assistantApply")
    awaitPanel("reviewed right-hand layout") { it.right == full.right && it.left > full.left }
    expectPage(2)
    check(preferences.hand == SuzakuHand.RIGHT)
    for (option in KeyboardChange.Option.entries) {
        val before = preferences.snapshot()
        val change = KeyboardChange.Switch(option, !option.read(before.settings))
        changeKeyboard(change)
        expectPage(2)
        check(preferences.snapshot() == change.preview(before).copy(revision = before.revision + 1))
    }
    await("number row and haptic preference are live") {
        onMain {
            val rows = activeView(R.id.keyboardRows) as? LinearLayout ?: return@onMain false
            rows.childCount == 5 && !softButton("1").isHapticFeedbackEnabled
        }
    }
    captureKeyboard("lese-keys-after")
    expectPage(2)
    key("Backspace")
    expect(screen.first, "n", 0)
}

internal fun ImeTestSession.assistantThemePairIsOneChangeAndKeepsBothChoicesAcrossAFixedTheme() {
    val original = preferences.snapshot()
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
    expectPage(2)
    val pair = KeyboardChange.DayNight(SuzakuSkin.QINGLONG, SuzakuSkin.BAIHU)
    reviewKeyboard(pair)
    captureKeyboard("lese-keyboard-review")
    check(preferences.snapshot() == original)
    click("assistantApply")
    val automatic = pair.preview(original).appearance
    expectSkin(automatic.resolve(context.resources.configuration.uiMode))
    expectPage(2)
    check(preferences.appearance == automatic)
    changeKeyboard(KeyboardChange.Theme(SuzakuSkin.XUANWU))
    expectSkin(SuzakuSkin.XUANWU)
    expectPage(2)
    check(preferences.appearance == automatic.copy(followSystem = false, manual = SuzakuSkin.XUANWU))
    changeKeyboard(KeyboardChange.Theme(null))
    expectSkin(automatic.resolve(context.resources.configuration.uiMode))
    expectPage(2)
    check(preferences.appearance == automatic.copy(manual = SuzakuSkin.XUANWU))
    check(preferences.snapshot().revision == original.revision + 3)
}

internal fun ImeTestSession.keyboardReviewsRetireOnRestoredSettingsAndChangedEditors() {
    type("hi")
    val numbers = KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true)
    reviewKeyboard(numbers)
    val before = preferences.snapshot()
    onMain {
        preferences.hand = SuzakuHand.LEFT
        preferences.hand = before.hand
    }
    click("assistantApply")
    await("restored preferences still retire a review") {
        imeView("assistantResult")?.text == captions.getString(R.string.keyboard_change_stale) &&
            imeView("assistantApply") == null
    }
    expect(screen.first, "hi", 0)
    click("toolAssistant")
    reviewKeyboard(numbers)
    val old = onMain { ownedPanel().findViewById<View>(R.id.assistantApply) }
    focus(screen.second, R.string.candidate_empty)
    click("toolAssistant")
    onMain { old.performClick() }
    check(imeView("assistantApply") == null)
    expect(screen.second, "")
    check(preferences.snapshot() == before.copy(revision = before.revision + 2))
}

internal fun ImeTestSession.modelKeyboardChangeNeedsARealConfirmationAndLocalChoicesStayLocal() {
    val app = context.applicationContext as ImePreviewApplication
    val second = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    check(second.entry() == null && chat.read() == null)
    val original = preferences.snapshot()
    try {
        second.save(ImePreviewApplication.CHAT_ENDPOINT, "disposable-chat".toByteArray(), null)
        chat.enable(checkNotNull(second.entry()), "chat", "chat-completions-high", null)
        val recipient = checkNotNull(chat.read())
        app.chat = { turns ->
            calls.add(turns.toList())
            arrayOf("ok", "Already changed!", "numbers", "on")
        }
        type("hi")
        val change = KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true)
        reviewKeyboard(change)
        click("assistantDismissTuning")
        check(calls.isEmpty())
        for (apply in listOf(false, true)) {
            click("assistantClear")
            type("show numbers")
            click("assistantSend")
            val summary = onMain { ownedPanel().context.keyboardReview(original, change) }
            await("a claim of success never replaces a review") {
                imeView("assistantApply")?.isEnabled == true && imeView("assistantResult")?.text == summary
            }
            check(preferences.snapshot() == original)
            expect(screen.first, "hi", 0)
            if (apply) {
                captureKeyboard("lese-model-approval")
                click("assistantApply")
            } else {
                click("assistantDismissTuning")
                await("keep current wins over a claim of success") {
                    imeView("assistantResult")?.text == captions.getString(R.string.keyboard_change_kept) &&
                        imeView("assistantApply") == null && imeView("assistantReview") == null
                }
            }
        }
        await("the user approved a single change") {
            imeView("assistantPanel") == null && preferences.load().numberRow
        }
        expect(screen.first, "hi", 0)
        check(calls.toList() == listOf(listOf("show numbers"), listOf("show numbers")))
        check(preferences.snapshot() == change.preview(original).copy(revision = original.revision + 1))
        check(chat.read() == recipient)
    } finally {
        app.chat = null
        second.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { second.clear(it) }
    }
}

internal fun ImeTestSession.voiceCanRefineOneSettingsCardWithoutMovingTheOriginalComposition() =
    refineSettings(changeElsewhere = false)

internal fun ImeTestSession.aRestoredPreferenceRetiresBothSpokenCardsWithoutLosingThePage() =
    refineSettings(changeElsewhere = true)

private fun ImeTestSession.refineSettings(changeElsewhere: Boolean) {
    val app = context.applicationContext as ImePreviewApplication
    val service = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val speech = SyntheticSpeech()
    val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
    val first = "右手、开数字行、关振动"
    val again = "改成左手，其他照旧"
    check(service.entry() == null && chat.read() == null)
    try {
        service.save(ImePreviewApplication.CHAT_ENDPOINT, "keyboard-fixture".toByteArray(), null)
        chat.enable(checkNotNull(service.entry()), "test-model", "chat-completions-medium", null)
        chat.setDirectVoice(checkNotNull(chat.read()), true)
        app.speech = speech
        app.chat = { turns ->
            calls.add(turns.toList())
            arrayOf("ok", "Already applied", "settings", "hand", if (turns.last() == first) "right" else "left",
                "numbers", "on", "haptics", "off")
        }
        click("inputLanguage")
        type("ni")
        turnCandidatePage(forward = true)
        expectPage(2)
        var before = preferences.snapshot()
        click("toolAssistant")
        fun ask(question: String, hand: SuzakuHand): View {
            await("voice available for a correction") { imeView("assistantMic")?.isEnabled == true }
            click("assistantMic")
            await("one active utterance") { imeView("assistantVoiceCancel") != null }
            onMain {
                speech.partial("还没说完")
                check(activeView(R.id.assistantApply) == null)
                speech.finishWith(question)
            }
            val expected = onMain {
                val proposal = checkNotNull(KeyboardChange.Batch.parse(arrayOf(
                    "settings", "hand", hand.code, "numbers", "on", "haptics", "off")))
                ownedPanel().context.keyboardReview(before, proposal)
            }
            await("one three-row plan with the requested hand") {
                imeView("assistantResult")?.text == expected && imeView("assistantApply")?.isEnabled == true
            }
            expectUnclipped(R.id.assistantResult, R.id.assistantApply, R.id.assistantDismissTuning, R.id.assistantMic)
            expect(screen.first, "ni", 0)
            check(preferences.snapshot() == before)
            return onMain { checkNotNull(activeView(R.id.assistantApply)) }
        }
        val scene = if (changeElsewhere) "lese-voice-reset" else "lese-voice"
        val initial = ask(first, SuzakuHand.RIGHT)
        captureKeyboard("$scene-card")
        val last = ask(again, SuzakuHand.LEFT)
        onMain {
            check(initial !== last && !initial.isAttachedToWindow)
            initial.performClick()
        }
        check(preferences.snapshot() == before && calls.size == 2)
        check(calls.first() == listOf(first))
        check(calls.last().first() == first && calls.last().last() == again && calls.last().size == 3)
        check(speech.languages == listOf("zh-CN", "zh-CN"))
        captureKeyboard("$scene-revised")
        if (changeElsewhere) {
            onMain {
                preferences.hand = SuzakuHand.RIGHT
                preferences.hand = before.hand
            }
            val restored = preferences.snapshot()
            check(restored == before.copy(revision = before.revision + 2))
            onMain {
                initial.performClick()
                last.performClick()
            }
            await("both decisions retired even with the original values") {
                imeView("assistantResult")?.text == captions.getString(R.string.keyboard_change_stale) &&
                    imeView("assistantApply") == null
            }
            check(preferences.snapshot() == restored && calls.size == 2)
            before = restored
            click("toolAssistant")
            expectPage(2)
            click("toolAssistant")
            val fresh = ask("左手、开数字行、关振动", SuzakuHand.LEFT)
            check(fresh !== last && calls.size == 3)
            onMain { last.performClick() }
            check(preferences.snapshot() == before)
        }
        click("assistantApply")
        expectPage(2)
        expect(screen.first, "ni", 0)
        check(preferences.snapshot() == before.copy(hand = SuzakuHand.LEFT, revision = before.revision + 1,
            settings = before.settings.copy(numberRow = true, hapticFeedback = false)))
        await("five rows on the left with key vibration off") {
            onMain {
                val rows = activeView(R.id.keyboardRows) as? ViewGroup ?: return@onMain false
                rows.childCount == 5 && !softButton("1").isHapticFeedbackEnabled &&
                    !checkNotNull(activeView(R.id.inputLanguage)).isHapticFeedbackEnabled
            }
        }
    } finally {
        app.chat = null
        app.speech = null
        service.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { service.clear(it) }
    }
}

internal fun ImeTestSession.fullKeyboardSettingsCardKeepsTheKeysAndAppliesOneRevision() {
    val app = context.applicationContext as ImePreviewApplication
    val service = ModelCredentialStore(app, 1)
    val chat = AssistantAccess(app)
    val original = preferences.snapshot()
    val payload = arrayOf("settings", "hand", "right", "numbers", "on", "haptics", "off",
        "autocap", "off", "themes", "baihu xuanwu")
    val group = checkNotNull(KeyboardChange.Batch.parse(payload))
    check(service.entry() == null && chat.read() == null)
    try {
        service.save(ImePreviewApplication.CHAT_ENDPOINT, "group-test".toByteArray(), null)
        chat.enable(checkNotNull(service.entry()), "test-model", "chat-completions-medium", null)
        app.chat = { arrayOf("ok", "Ready to review", *payload) }
        type("hi")
        click("toolAssistant")
        type("setup")
        expectChat("setup")
        click("assistantSend")
        val summary = onMain { ownedPanel().context.keyboardReview(original, group) }
        await("five preferences on a single review") {
            imeView("assistantResult")?.text == summary && imeView("assistantApply")?.isEnabled == true
        }
        captureKeyboard("lese-five")
        expectUnclipped(R.id.assistantResult, R.id.assistantApply, R.id.assistantDismissTuning, R.id.assistantMic)
        expectLastRow()
        check(preferences.snapshot() == original)
        click("assistantApply")
        val expected = original.copy(
            settings = SuzakuImeSettings(autoCapitalization = false, numberRow = true, hapticFeedback = false),
            hand = SuzakuHand.RIGHT,
            appearance = original.appearance.copy(followSystem = true, light = SuzakuSkin.BAIHU, dark = SuzakuSkin.XUANWU),
            revision = original.revision + 1,
        )
        expectSkin(expected.appearance.resolve(context.resources.configuration.uiMode))
        expectLastRow()
        expect(screen.first, "hi", 0)
        check(preferences.snapshot() == expected)
        check(onMain { !softButton("1").isHapticFeedbackEnabled })
    } finally {
        app.chat = null
        service.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { service.clear(it) }
    }
}

internal fun ImeTestSession.keyboardReviewInLandscapeKeepsItsControlsVisibleAndLeavesNoStaleApply() {
    val portrait = bounds(R.id.imePanel)
    val landscape = landscapeFrom(portrait)
    val original = preferences.snapshot()
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
    expectPage(2)
    reviewKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
    val old = onMain { ownedPanel().findViewById<View>(R.id.assistantApply) }
    onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
    awaitPanel("return to the draft in landscape", landscape)
    expectPage(2)
    onMain { old.performClick() }
    check(preferences.snapshot() == original && imeView("assistantPanel") == null)
    reviewKeyboard(KeyboardChange.DayNight(SuzakuSkin.QINGLONG, SuzakuSkin.BAIHU))
    captureKeyboard("lese-keyboard-wide-review")
    click("assistantApply")
    expectPage(2)
    check(preferences.appearance == SuzakuAppearance(true, SuzakuSkin.SUZAKU,
        SuzakuSkin.QINGLONG, SuzakuSkin.BAIHU))
}
