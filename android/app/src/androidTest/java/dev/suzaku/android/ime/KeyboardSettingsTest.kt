package dev.suzaku.android.ime

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.widget.CompoundButton
import android.widget.EditText
import android.widget.RadioGroup
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import org.junit.After
import org.junit.Before
import org.junit.Test

/** Launcher settings on a disposable debug installation. Only Typing and
 * Theme can be captured, never an editor, credential screen or provider. */
class KeyboardSettingsTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val app = instrumentation.targetContext
    private val store = SuzakuImeSettingsStore(app)
    private val previous = store.snapshot()
    private val pair = store.languages
    private val bubble = store.bubblePosition

    private fun <T> ui(block: () -> T): T = instrumentation.testUi(block)

    private fun current() = ActivityLifecycleMonitorRegistry.getInstance()
        .getActivitiesInStage(Stage.RESUMED).filterIsInstance<SuzakuPanelActivity>().singleOrNull()

    @Before
    fun open() {
        ui {
            store.appearance = SuzakuAppearance()
            store.resetTyping()
        }
        instrumentation.startActivitySync(
            Intent(app, SuzakuPanelActivity::class.java).setAction(Intent.ACTION_APPLICATION_PREFERENCES)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
        waitFor(R.id.typingOptions)
    }

    @After
    fun close() {
        try {
            instrumentation.finishTestWindows(ui { current() })
        } finally {
            ui {
                store.appearance = previous.appearance
                store.hand = previous.hand
                store.save(previous.settings)
                store.languages = pair
                store.bubblePosition = bubble
            }
        }
    }

    // A new active skin recreates the Activity. Resolve every control on
    // the current instance, including the first click after recreation.
    private fun waitFor(id: Int, old: SuzakuPanelActivity? = null): View {
        val end = SystemClock.uptimeMillis() + 10_000
        do {
            val result = ui {
                val screen = current() ?: return@ui null
                if (screen === old || !screen.hasWindowFocus()) return@ui null
                screen.findViewById<View>(id)?.takeIf { it.isShown && it.isLaidOut && !it.isLayoutRequested }
            }
            if (result != null) return result
            SystemClock.sleep(32)
        } while (SystemClock.uptimeMillis() < end)
        error("Missing ${app.resources.getResourceEntryName(id)}")
    }

    private fun readable(label: TextView) {
        val layout = checkNotNull(label.layout)
        val available = label.width - label.compoundPaddingLeft - label.compoundPaddingRight
        check(layout.lineCount > 0 && layout.getLineEnd(layout.lineCount - 1) == label.text.length &&
            layout.height <= label.height - label.compoundPaddingTop - label.compoundPaddingBottom &&
            (0 until layout.lineCount).all { layout.getEllipsisCount(it) == 0 && layout.getLineMax(it) <= available + 1 }
        ) {
            "Clipped ${label.text} in ${label.width}×${label.height}, " +
                "available ${available}×${label.height - label.compoundPaddingTop - label.compoundPaddingBottom}, " +
                "layout ${layout.width}×${layout.height} at ${label.textSize}px, " +
                (0 until layout.lineCount).joinToString { "${layout.getLineMax(it)}/${layout.getLineEnd(it)}" }
        }
    }

    private fun click(id: Int, select: (View) -> View = { it }) {
        val parent = waitFor(id)
        val control = ui {
            select(parent).also {
                check(it.isShown && it.isEnabled)
                if (it is TextView) readable(it)
                it.requestRectangleOnScreen(Rect(0, 0, it.width, it.height), true)
            }
        }
        instrumentation.waitForIdleSync()
        ui {
            val rect = Rect()
            check(control.getGlobalVisibleRect(rect) && rect.width() == control.width && rect.height() == control.height) {
                "Partial control $id ${rect.width()}×${rect.height()} of ${control.width}×${control.height}"
            }
            // A switch with only a checked-change listener can return false
            // from performClick. Check the actual state transition.
            if (control is CompoundButton) {
                val original = control.isChecked
                control.performClick()
                check(control.isChecked != original)
            } else check(control.performClick())
        }
        instrumentation.waitForIdleSync()
    }

    private fun capture(name: String) {
        if (InstrumentationRegistry.getArguments().getString("capture") != "1") return
        val bitmap = ui {
            val screen = checkNotNull(current())
            check(listOf(R.id.typingScroll, R.id.themeScroll).any { screen.findViewById<View>(it).isShown })
            val root = screen.findViewById<View>(R.id.panelTabs).parent as View
            Bitmap.createBitmap(root.width, root.height, Bitmap.Config.ARGB_8888).also {
                it.eraseColor(screen.skinColor(R.attr.skinSurface))
                root.draw(Canvas(it))
            }
        }
        app.openFileOutput("$name.png", Context.MODE_PRIVATE).use {
            check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, it))
        }
        bitmap.recycle()
    }

    private fun withChat(direct: Boolean = false, run: (ImePreviewApplication, SyntheticSpeech) -> Unit) {
        val fake = app.applicationContext as ImePreviewApplication
        val services = ModelCredentialStore(fake, 1)
        val chat = AssistantAccess(fake)
        val voice = SyntheticSpeech()
        check(services.entry() == null && chat.read() == null)
        try {
            services.save(ImePreviewApplication.CHAT_ENDPOINT, "settings-fixture".toByteArray(), null)
            chat.enable(checkNotNull(services.entry()), "test-model", "chat-completions-medium", null)
            if (direct) chat.setDirectVoice(checkNotNull(chat.read()), true)
            fake.speech = voice
            val original = ui { checkNotNull(current()).also { it.recreate() } }
            waitFor(R.id.typingOptions, original)
            click(R.id.typingExamples)
            waitFor(R.id.keyboardSpeak)
            run(fake, voice)
        } finally {
            fake.speech = null
            fake.chat = null
            services.entry()?.takeIf { it.endpoint == ImePreviewApplication.CHAT_ENDPOINT }?.let { services.clear(it) }
        }
    }

    @Test
    fun speakThenCorrectByTextAndReviewTheWholePlanOnce() = withChat { fake, speech ->
        val first = "右手、开数字行、关振动"
        val next = "改成左手，其他照旧"
        val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
        fake.chat = { turns ->
            calls.add(turns.toList())
            arrayOf("ok", "Already applied", "settings", "hand", if (turns.last() == first) "right" else "left",
                "numbers", "on", "haptics", "off")
        }
        val before = store.snapshot()
        val field = waitFor(R.id.keyboardQuestion) as EditText
        fun verifyPlan(view: TextView, hand: SuzakuHand) {
            readable(view)
            val requested = checkNotNull(KeyboardChange.Batch.parse(arrayOf("settings", "hand", hand.code,
                "numbers", "on", "haptics", "off")))
            // The app locale can differ from the instrumentation context.
            check(view.text == view.context.keyboardReview(before, requested)) {
                "Expected a ${hand.code} plan on the active screen"
            }
        }
        ui {
            check(!field.isSaveEnabled && field.text.isEmpty() && !field.hasFocus())
            check(field.inputType and android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS != 0)
            check(field.imeOptions and android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0)
        }
        capture("lese-ask-home")
        click(R.id.keyboardSpeak)
        ui { speech.partial("右手") }
        check(calls.isEmpty())
        ui { speech.finishWith(first) }
        waitFor(R.id.keyboardAsk)
        check(ui { field.text.toString() } == first && calls.isEmpty())
        click(R.id.keyboardAsk)
        val earlier = waitFor(R.id.exampleApply)
        val firstCard = waitFor(R.id.exampleReview) as TextView
        ui {
            verifyPlan(firstCard, SuzakuHand.RIGHT)
            check(firstCard.text.lines().size == 3 && !firstCard.text.contains("Already applied"))
            check(field.text.isEmpty())
        }
        check(store.snapshot() == before)
        capture("lese-ask-plan")
        ui {
            field.setText(next)
            earlier.performClick()
            check(!earlier.isAttachedToWindow)
        }
        click(R.id.keyboardAsk)
        waitFor(R.id.exampleApply)
        val secondCard = waitFor(R.id.exampleReview) as TextView
        ui {
            check(secondCard !== firstCard)
            verifyPlan(secondCard, SuzakuHand.LEFT)
            earlier.performClick()
        }
        check(store.snapshot() == before && calls.size == 2)
        check(calls.first() == listOf(first))
        check(calls.last() == listOf(first, "Proposed settings awaiting review: hand right, numbers on, haptics off", next))
        capture("lese-ask-revised")
        click(R.id.exampleApply)
        waitFor(R.id.typingOptions)
        check(store.snapshot() == before.copy(hand = SuzakuHand.LEFT, revision = before.revision + 1,
            settings = before.settings.copy(numberRow = true, hapticFeedback = false)))
        check(ui { current()!!.findViewById<View>(R.id.panelHandLeft).isSelected })
    }

    @Test
    fun askOnFinishCanClarifyWithoutApplyingAndAcceptATypedReply() = withChat(direct = true) { fake, speech ->
        val first = "单手模式"
        val clarify = "要使用左手还是右手单手模式？"
        val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
        fake.chat = { turns ->
            calls.add(turns.toList())
            if (turns.size == 1) arrayOf("ok", clarify)
            else arrayOf("ok", "Already applied", "hand", "right")
        }
        val before = store.snapshot()
        click(R.id.keyboardSpeak)
        ui { speech.partial("单手") }
        check(calls.isEmpty())
        ui { speech.finishWith(first) }
        waitFor(R.id.keyboardAsk)
        val field = waitFor(R.id.keyboardQuestion) as EditText
        ui {
            val screen = checkNotNull(current())
            val title = screen.findViewById<TextView>(R.id.examplePrompt)
            check(title.text == screen.getString(R.string.keyboard_question_reply))
            readable(title)
            check(screen.findViewById<TextView>(R.id.exampleHint).text == clarify)
            check(screen.findViewById<View>(R.id.exampleApply) == null)
            check(field.text.isEmpty())
        }
        check(calls.single() == listOf(first) && store.snapshot() == before)
        capture("lese-ask-clarify")
        ui { field.setText("用右手。") }
        click(R.id.keyboardAsk)
        waitFor(R.id.exampleApply)
        check(calls.last() == listOf(first, clarify, "用右手。") && calls.size == 2)
        check(store.snapshot() == before)
        click(R.id.exampleKeep)
        check(store.snapshot() == before)
    }

    @Test
    fun aMissedUtteranceRetiresTheOldDecisionButLetsMeCorrectItByTyping() = withChat { fake, speech ->
        val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
        fake.chat = { turns ->
            calls.add(turns.toList())
            arrayOf("ok", "Review", "settings", "hand", if (turns.size == 1) "right" else "left", "numbers", "on")
        }
        val before = store.snapshot()
        val field = waitFor(R.id.keyboardQuestion) as EditText
        ui { field.setText("right and numbers") }
        click(R.id.keyboardAsk)
        val previous = waitFor(R.id.exampleApply)
        click(R.id.keyboardSpeak)
        ui { speech.listener.onError(android.speech.SpeechRecognizer.ERROR_NO_MATCH) }
        waitFor(R.id.keyboardSpeak)
        ui {
            val screen = checkNotNull(current())
            check(screen.findViewById<TextView>(R.id.exampleHint).text == screen.getString(R.string.voice_no_match))
            check(screen.findViewById<View>(R.id.exampleApply) == null)
            previous.performClick()
            check(field.text.isEmpty() && !previous.isAttachedToWindow)
            field.setText("left instead")
        }
        check(calls.size == 1 && store.snapshot() == before)
        click(R.id.keyboardAsk)
        waitFor(R.id.exampleApply)
        check(calls.last() == listOf("right and numbers",
            "Proposed settings awaiting review: hand right, numbers on", "left instead"))
        click(R.id.exampleApply)
        waitFor(R.id.typingOptions)
        check(store.snapshot() == before.copy(hand = SuzakuHand.LEFT, revision = before.revision + 1,
            settings = before.settings.copy(numberRow = true)))
    }

    @Test
    fun aTransientOverlayCancelsListeningWithoutClosingTheQuestion() = withChat { fake, speech ->
        fake.chat = { error("An interrupted utterance cannot be sent") }
        val field = waitFor(R.id.keyboardQuestion) as EditText
        ui { field.setText("Right hand") }
        click(R.id.keyboardSpeak)
        ui { speech.partial("haptics") }
        val overlay = ui {
            android.app.Dialog(checkNotNull(current())).apply {
                setContentView(TextView(context).apply { text = "Overlay" })
                show()
            }
        }
        try {
            val end = SystemClock.uptimeMillis() + 5_000
            while (ui { speech.cancelled == 0 } && SystemClock.uptimeMillis() < end) SystemClock.sleep(32)
            check(ui { speech.cancelled == 1 })
        } finally {
            ui { overlay.dismiss() }
        }
        waitFor(R.id.keyboardSpeak)
        ui {
            speech.finishWith("late speech")
            check(field === current()!!.findViewById<EditText>(R.id.keyboardQuestion))
            check(field.text.toString() == "Right hand")
        }
    }

    @Test
    fun recreatingSettingsRetiresAPendingSpokenCorrection() = withChat(direct = true) { fake, speech ->
        val held = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val returned = java.util.concurrent.CountDownLatch(1)
        val calls = java.util.concurrent.ConcurrentLinkedQueue<List<String>>()
        fake.chat = { turns ->
            calls.add(turns.toList())
            if (turns.size > 1) {
                held.countDown()
                check(release.await(10, java.util.concurrent.TimeUnit.SECONDS))
                returned.countDown()
            }
            arrayOf("ok", "Review", "settings", "hand", if (turns.size > 1) "left" else "right", "numbers", "on")
        }
        val before = store.snapshot()
        click(R.id.keyboardSpeak)
        ui { speech.finishWith("right and numbers") }
        val old = waitFor(R.id.exampleApply)
        try {
            click(R.id.keyboardSpeak)
            ui { speech.finishWith("left instead") }
            check(held.await(3, java.util.concurrent.TimeUnit.SECONDS))
            val previous = ui { checkNotNull(current()).also { it.recreate() } }
            waitFor(R.id.typingOptions, previous)
            // The keyboard uses its own handle to the same preference store.
            ui {
                check(store.snapshot() == before)
                SuzakuImeSettingsStore(app).hand = SuzakuHand.RIGHT
                check(!old.isAttachedToWindow)
                old.performClick()
            }
            click(R.id.typingExamples)
            waitFor(R.id.keyboardQuestion)
        } finally {
            release.countDown()
        }
        check(returned.await(3, java.util.concurrent.TimeUnit.SECONDS))
        instrumentation.waitForIdleSync()
        ui {
            val screen = checkNotNull(current())
            check(screen.findViewById<View>(R.id.exampleApply) == null)
            check(screen.findViewById<EditText>(R.id.keyboardQuestion).text.isEmpty())
            old.performClick()
        }
        check(calls.size == 2 && calls.last().last() == "left instead")
        check(store.snapshot() == before.copy(hand = SuzakuHand.RIGHT, revision = before.revision + 1))
    }

    @Test
    fun aClosedSettingsTabCannotReceiveSpeechOrALatePlan() = withChat { fake, speech ->
        val started = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val returned = java.util.concurrent.CountDownLatch(1)
        val calls = java.util.concurrent.atomic.AtomicInteger()
        fake.chat = {
            calls.incrementAndGet()
            started.countDown()
            check(release.await(10, java.util.concurrent.TimeUnit.SECONDS))
            returned.countDown()
            arrayOf("ok", "Apply", "settings", "haptics", "off", "hand", "right")
        }
        val before = store.snapshot()
        click(R.id.keyboardSpeak)
        click(R.id.panelTabTheme)
        ui { speech.finishWith("late speech") }
        check(speech.cancelled == 1 && calls.get() == 0)
        click(R.id.themeExamples)
        val question = waitFor(R.id.keyboardQuestion) as EditText
        ui { question.setText("Right hand, no vibration") }
        try {
            click(R.id.keyboardAsk)
            check(started.await(5, java.util.concurrent.TimeUnit.SECONDS))
            click(R.id.panelTabTyping)
            click(R.id.typingExamples)
            waitFor(R.id.keyboardQuestion)
        } finally { release.countDown() }
        check(returned.await(5, java.util.concurrent.TimeUnit.SECONDS))
        instrumentation.waitForIdleSync()
        ui {
            val view = checkNotNull(current())
            check(view.findViewById<View>(R.id.exampleApply) == null)
            check(view.findViewById<EditText>(R.id.keyboardQuestion).text.isEmpty())
        }
        check(store.snapshot() == before && calls.get() == 1)
    }

    @Test
    fun directControlsAndResetInvalidateAnOlderReview() {
        val languages = SuzakuLanguagePair(SuzakuInputLanguage.JAPANESE, SuzakuInputLanguage.CHINESE)
        val position = BubblePosition(0.2f, 0.8f)
        ui {
            store.appearance = store.appearance.copy(light = SuzakuSkin.QINGLONG)
            store.languages = languages
            store.bubblePosition = position
        }
        val original = store.snapshot()
        capture("lese-app-typing")
        for (id in listOf(R.id.panelHandLeft, R.id.panelHandFull, R.id.panelHandRight)) {
            click(id)
            check(ui { current()!!.findViewById<View>(id).isSelected })
        }
        click(R.id.panelSettingsNumberRow)
        click(R.id.panelSettingsHapticFeedback)
        click(R.id.panelSettingsAutoCapitalization)
        check(store.hand == SuzakuHand.RIGHT && store.load() == SuzakuImeSettings(false, true, false))
        click(R.id.panelTabTheme)
        click(R.id.panelTabTyping)
        check(ui { current()!!.findViewById<View>(R.id.panelHandRight).isSelected })
        click(R.id.panelSettingsResetButton)
        check(store.snapshot() == original.copy(revision = original.revision + 7))
        check(store.languages == languages && store.bubblePosition == position)
        check(!ui { store.applyReviewed(original, KeyboardChange.Hand(SuzakuHand.LEFT)) })
    }

    private fun preview(index: Int, change: KeyboardChange): View {
        val before = store.snapshot()
        click(R.id.exampleChoices) { (it as ViewGroup).getChildAt(index) }
        val review = waitFor(R.id.exampleReview) as TextView
        val hint = waitFor(R.id.exampleHint) as TextView
        val apply = waitFor(R.id.exampleApply)
        ui {
            readable(review)
            readable(hint)
            check(review.text == review.context.keyboardReview(before, change))
            check(hint.text.contains(change.command()))
            check(apply.isEnabled == (before != change.preview(before)))
        }
        check(store.snapshot() == before)
        return apply
    }

    @Test
    fun examplesRequireTheVisibleReviewAndAnUnchangedSnapshot() {
        val before = store.snapshot()
        val change = KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true)
        click(R.id.typingExamples)
        waitFor(R.id.exampleChoices)
        capture("lese-app-lessons")
        val dismissed = preview(1, change)
        click(R.id.exampleKeep)
        preview(1, change)
        ui { dismissed.performClick() }
        check(store.snapshot() == before)
        ui {
            store.hand = SuzakuHand.RIGHT
            store.hand = SuzakuHand.FULL
        }
        click(R.id.exampleApply)
        val prompt = waitFor(R.id.examplePrompt) as TextView
        check(ui { prompt.text == prompt.context.getString(R.string.keyboard_examples_changed) })
        check(store.snapshot() == before.copy(revision = before.revision + 2))
        val stale = preview(1, change)
        click(R.id.panelTabTheme)
        ui { stale.performClick() }
        click(R.id.panelTabTyping)
        check(!store.load().numberRow)
        click(R.id.typingExamples)
        preview(1, change)
        click(R.id.exampleApply)
        val numbers = waitFor(R.id.panelSettingsNumberRow) as CompoundButton
        check(ui { numbers.isChecked } && store.snapshot() == change.preview(before).copy(revision = before.revision + 3))
    }

    @Test
    fun paletteAndExampleShareAllThreeColorsAcrossRecreation() {
        fun checkRow(row: Int, selection: SuzakuSkin) {
            val group = waitFor(row) as ViewGroup
            ui {
                val heading = group.rootView.findViewById<TextView>(R.id.themeHeading)
                val label = group.getChildAt(0) as TextView
                readable(heading)
                readable(label)
                check(heading.text == group.context.getString(R.string.skin_heading))
                check(heading.text != group.context.getString(R.string.skin_manual))
                val expected = when (row) {
                    R.id.skinManual -> R.string.skin_manual
                    R.id.skinLight -> R.string.skin_light
                    R.id.skinDark -> R.string.skin_dark
                    else -> error("Unexpected palette row")
                }
                check(label.text == group.context.getString(expected))
                val buttons = group.getChildAt(1) as RadioGroup
                val minimum = (48 * group.resources.displayMetrics.density + .5f).toInt()
                for (skin in SuzakuSkin.entries) {
                    val swatch = buttons.getChildAt(skin.ordinal) as CompoundButton
                    readable(swatch)
                    check(swatch.width >= minimum && swatch.height == buttons.height && swatch.height >= minimum)
                    check(swatch.text == swatch.context.getString(skin.label))
                    check((swatch.foreground != null) == swatch.isChecked)
                    check(swatch.isChecked == (skin == selection))
                }
            }
        }
        fun choose(row: Int, skin: SuzakuSkin) {
            click(row) {
                val buttons = (it as ViewGroup).getChildAt(1) as RadioGroup
                val symbols = SuzakuSkin.entries.map { (buttons.getChildAt(it.ordinal) as TextView).compoundDrawables[1] }
                check(symbols.all { it != null } && symbols.map { it.constantState }.distinct().size == 4)
                buttons.getChildAt(skin.ordinal)
            }
        }
        click(R.id.panelTabTheme)
        val initial = ui { current() }
        choose(R.id.skinManual, SuzakuSkin.QINGLONG)
        waitFor(R.id.skinManual, initial)
        checkRow(R.id.skinManual, SuzakuSkin.QINGLONG)
        check(store.appearance.manual == SuzakuSkin.QINGLONG)
        click(R.id.themeExamples)
        val before = store.snapshot()
        val change = KeyboardChange.DayNight(SuzakuSkin.BAIHU, SuzakuSkin.XUANWU)
        preview(1, change)
        capture("lese-app-preview")
        val old = ui { current() }
        click(R.id.exampleApply)
        waitFor(R.id.skinLight, old)
        check(store.snapshot() == change.preview(before).copy(revision = before.revision + 1))
        capture("lese-app-theme")
        checkRow(R.id.skinLight, SuzakuSkin.BAIHU)
        checkRow(R.id.skinDark, SuzakuSkin.XUANWU)
        click(R.id.themeExamples)
        preview(2, KeyboardChange.Theme(null))
        click(R.id.themeExamples)
        choose(R.id.skinLight, SuzakuSkin.SUZAKU)
        choose(R.id.skinDark, SuzakuSkin.BAIHU)
        click(R.id.skinFollowSystem)
        waitFor(R.id.skinManual)
        check(store.appearance == SuzakuAppearance(false, SuzakuSkin.QINGLONG, SuzakuSkin.SUZAKU, SuzakuSkin.BAIHU))
    }
}
