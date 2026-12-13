package dev.suzaku.android.ime

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import android.os.SystemClock
import android.provider.Settings
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.InputMethodManager
import android.view.inspector.WindowInspector
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Before
import org.junit.Test
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit

/** Requires a dedicated phone emulator with Suzaku selected. */
class SuzakuImeTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val automation = instrumentation.uiAutomation
    private lateinit var screen: ImeTestActivity
    private lateinit var focusedEditor: EditText
    private var minEditorHeight = Int.MAX_VALUE
    private var editorReadyMs = 0L
    private val preferences = SuzakuImeSettingsStore(context)
    private val initialLanguage = preferences.language
    private val initialHand = preferences.hand

    @Before
    fun openEditors() {
        val selected = Settings.Secure.getString(
            context.contentResolver,
            Settings.Secure.DEFAULT_INPUT_METHOD,
        )
        check(selected?.let(ComponentName::unflattenFromString) ==
            ComponentName(context, SuzakuInputMethodService::class.java)) {
            "Select Suzaku on the test emulator first"
        }
        automation.serviceInfo = checkNotNull(automation.serviceInfo).apply {
            flags = flags or AccessibilityServiceInfo.FLAG_RETRIEVE_INTERACTIVE_WINDOWS or
                AccessibilityServiceInfo.FLAG_REPORT_VIEW_IDS or
                AccessibilityServiceInfo.FLAG_INCLUDE_NOT_IMPORTANT_VIEWS
        }
        preferences.language = SuzakuInputLanguage.ENGLISH
        preferences.hand = SuzakuHand.FULL
        val start = SystemClock.uptimeMillis()
        screen = instrumentation.startActivitySync(
            Intent(context, ImeTestActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        ) as ImeTestActivity
        focus(screen.first, R.string.candidate_empty)
        editorReadyMs = SystemClock.uptimeMillis() - start
    }

    @After
    fun closeEditors() {
        if (::screen.isInitialized) onMain { screen.finish() }
        preferences.hand = initialHand
        preferences.language = initialLanguage
    }

    // Propagate failed assertions to JUnit instead of crashing the IME's main thread.
    private fun <T> onMain(block: () -> T): T {
        val task = FutureTask<T> { block() }
        instrumentation.runOnMainSync(task)
        return task.get()
    }

    private fun await(description: String, ready: () -> Boolean) {
        val deadline = SystemClock.uptimeMillis() + 15_000
        do {
            if (ready()) return
            SystemClock.sleep(60)
        } while (SystemClock.uptimeMillis() < deadline)
        error("Timed out waiting for $description")
    }

    private fun focus(field: EditText, expectedStrip: Int) {
        focusedEditor = field
        onMain {
            check(field.requestFocus())
            screen.getSystemService(InputMethodManager::class.java)?.showSoftInput(field, 0)
        }
        val message = context.getString(expectedStrip)
        await("fresh candidate strip for focused field") {
            val strip = imeView("candidateStrip") ?: return@await false
            strip.findAccessibilityNodeInfosByText(message).any {
                it.isVisibleToUser && it.text?.toString() == message
            }
        }
    }

    private fun expect(field: EditText, value: String, composingStart: Int = -1) {
        await("editor length ${value.length}, composing start $composingStart") {
            onMain {
                val text = checkNotNull(field.text)
                val start = BaseInputConnection.getComposingSpanStart(text)
                val end = BaseInputConnection.getComposingSpanEnd(text)
                text.toString() == value && start == composingStart &&
                    end == (if (composingStart < 0) -1 else value.length)
            }
        }
    }

    private fun imeView(id: String): AccessibilityNodeInfo? {
        val ownsFocus = onMain { screen.hasWindowFocus() && screen.currentFocus === focusedEditor }
        if (!ownsFocus) return null
        for (window in automation.windows) {
            if (window.type != AccessibilityWindowInfo.TYPE_INPUT_METHOD) continue
            val root = window.root ?: continue
            if (root.packageName != context.packageName) continue
            val nodes = root.findAccessibilityNodeInfosByViewId("${context.packageName}:id/$id")
            nodes.firstOrNull { it.isVisibleToUser && it.packageName == context.packageName }?.let { return it }
        }
        return null
    }

    private fun click(id: String, label: String? = null) {
        await("Suzaku IME control $id") {
            val container = imeView(id) ?: return@await false
            val target = if (label == null) container else {
                container.findAccessibilityNodeInfosByText(label).firstOrNull {
                    it.isVisibleToUser && (it.contentDescription?.toString() == label ||
                        it.text?.toString()?.substringAfter(' ') == label)
                } ?: return@await false
            }
            target.packageName == context.packageName && target.isVisibleToUser &&
                target.isEnabled && target.performAction(AccessibilityNodeInfo.ACTION_CLICK)
        }
        instrumentation.waitForIdleSync()
    }

    private fun key(label: String) = click("keyboardRows", label)

    private fun bounds(id: String): Rect =
        Rect().also { checkNotNull(imeView(id)).getBoundsInScreen(it) }

    private fun expectLanguage(label: String) {
        await("language $label") { imeView("inputLanguage")?.text?.toString() == label }
    }

    private fun type(text: String) {
        text.forEach { key(if (it == ' ') "Space" else it.toString()) }
    }

    private fun expectPage(number: Int) {
        await("candidate page $number of 2") {
            imeView("candidatePage")?.text?.toString() == "$number/2" &&
                imeView("candidatePrevious")?.isEnabled == (number == 2) &&
                imeView("candidateNext")?.isEnabled == (number == 1)
        }
        expect(screen.first, "ni", 0)
    }

    private fun awaitPanel(description: String, matches: (Rect) -> Boolean) {
        var lastBounds: Rect? = null
        try {
            await(description) {
                // The accessibility tree can lag behind a recreated IME. Get
                // the exact, unclipped panel bounds from the process window.
                val bounds = onMain {
                    if (!screen.hasWindowFocus() || screen.currentFocus !== focusedEditor) return@onMain null
                    val panel = activePanel() ?: return@onMain null
                    val position = IntArray(2)
                    panel.getLocationOnScreen(position)
                    Rect(position[0], position[1], position[0] + panel.width, position[1] + panel.height)
                } ?: return@await false
                lastBounds = bounds
                matches(bounds)
            }
        } catch (failure: IllegalStateException) {
            val status = onMain {
                val config = screen.resources.configuration
                "orientation=${config.orientation}, focus=${screen.currentFocus === focusedEditor}, " +
                    "window=${screen.hasWindowFocus()}, visible=${activePanel() != null}, " +
                    "smallest editor height=$minEditorHeight"
            }
            throw IllegalStateException("$description, bounds=$lastBounds, $status", failure)
        }
    }

    private fun activePanel(): View? = WindowInspector.getGlobalWindowViews()
        .mapNotNull { it.findViewById<View>(R.id.imePanel) }
        .singleOrNull { it.isShown && it.isLaidOut && it.getGlobalVisibleRect(Rect()) }

    // Draw only our process's keyboard. Never capture the display or a host editor.
    private fun ownedPanel(): View = checkNotNull(activePanel())

    private fun softButton(label: String): View = ArrayList<View>().also {
        ownedPanel().findViewById<View>(R.id.keyboardRows)
            .findViewsWithText(it, label, View.FIND_VIEWS_WITH_CONTENT_DESCRIPTION)
    }.single { it.contentDescription == label }

    // Run this method alone in a fresh instrumentation process for first-use timings.
    // Wall time on a software emulator is diagnostic only, never a pass criterion.
    @Test
    fun keyboardStartupAndBurst() {
        fun viewCount(v: View): Int = 1 + if (v is ViewGroup) {
            (0 until v.childCount).sumOf { viewCount(v.getChildAt(it)) }
        } else 0
        val count = onMain { viewCount(ownedPanel()) }
        fun measure(keys: List<String>, expected: String): String = onMain {
            val buttons = keys.map(::softButton)
            val preview = ownedPanel().findViewById<TextView>(R.id.composePreview)
            val start = SystemClock.uptimeMillis()
            val cpu = SystemClock.currentThreadTimeMillis()
            for (button in buttons) check(button.performClick())
            val result = FutureTask {
                check(preview.text.toString() == expected)
                "${SystemClock.uptimeMillis() - start}/${SystemClock.currentThreadTimeMillis() - cpu}"
            }
            if (keys.size == 1) {
                result.run()
            } else {
                // No frame could have drawn the intermediate labels in this batch.
                // Include the final queued binding in the timing and verify it ran.
                check(preview.text.toString() in listOf("h", "he"))
                check(preview.post(result))
            }
            result
        }.get(15, TimeUnit.SECONDS)
        val first = measure(listOf("h"), "h")
        expect(screen.first, "h", 0)
        val burst = measure(
            listOf("e", "l", "l", "o", "Space", "w", "o", "r", "Backspace", "Backspace"),
            "hello w",
        )
        expect(screen.first, "hello w", 0)
        instrumentation.sendStatus(0, android.os.Bundle().apply {
            putString("stream", "editorReadyMs=$editorReadyMs views=$count wall/cpuMs first=$first burst=$burst\n")
        })
    }

    private fun captureKeyboard(name: String) {
        if (InstrumentationRegistry.getArguments().getString("capture") != "1") return
        val bitmap = onMain {
            check(screen.hasWindowFocus() && screen.currentFocus === screen.first)
            val keyboard = ownedPanel().parent as View
            Bitmap.createBitmap(keyboard.width, keyboard.height, Bitmap.Config.ARGB_8888).also {
                keyboard.draw(Canvas(it))
            }
        }
        context.openFileOutput("$name.png", Context.MODE_PRIVATE).use {
            check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, it))
        }
        bitmap.recycle()
    }

    private fun swipeFromEdge(forward: Boolean) {
        onMain {
            val scroll = ownedPanel().findViewById<View>(R.id.candidateStrip).parent as SuzakuCandidateScrollView
            scroll.scrollTo(if (forward) scroll.getChildAt(0).width else 0, 0)
            val time = SystemClock.uptimeMillis()
            fun dispatch(action: Int, fraction: Float, elapsed: Long) {
                val x = scroll.width * if (forward) 1f - fraction else fraction
                val event = MotionEvent.obtain(time, time + elapsed, action, x, scroll.height / 2f, 0)
                try {
                    check(scroll.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
            }
            dispatch(MotionEvent.ACTION_DOWN, 0.2f, 0)
            dispatch(MotionEvent.ACTION_MOVE, 0.5f, 50)
            dispatch(MotionEvent.ACTION_UP, 0.8f, 100)
        }
    }

    private fun View.touch(action: Int, x: Float = width / 2f) {
        val time = SystemClock.uptimeMillis()
        val event = MotionEvent.obtain(time, time, action, x, height / 2f, 0)
        try {
            check(dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }

    private fun cancelBackspacePress() {
        onMain {
            val key = softButton("Backspace")
            key.touch(MotionEvent.ACTION_DOWN)
            try {
                check(key.isPressed && key.background.isStateful)
            } finally {
                key.touch(MotionEvent.ACTION_CANCEL)
            }
            check(!key.isPressed)
        }
    }

    @Test
    fun overlappingThumbsAndAnImmediateBackspaceFollowReleaseOrder() {
        onMain {
            fun tap(label: String) = softButton(label).run {
                touch(MotionEvent.ACTION_DOWN)
                touch(MotionEvent.ACTION_UP)
            }
            tap("Shift")
            val h = softButton("H")
            val e = softButton("E")
            h.touch(MotionEvent.ACTION_DOWN)
            e.touch(MotionEvent.ACTION_DOWN)
            h.touch(MotionEvent.ACTION_UP)
            check(!h.isPressed && e.isPressed && e.contentDescription == "e")
            e.touch(MotionEvent.ACTION_UP)
            tap("x")
            tap("Backspace")
            tap("l")
            val backspace = softButton("Backspace")
            backspace.touch(MotionEvent.ACTION_DOWN)
            backspace.touch(MotionEvent.ACTION_MOVE, -backspace.width.toFloat())
            check(!backspace.isPressed)
            backspace.touch(MotionEvent.ACTION_UP)
        }
        expect(screen.first, "Hel", 0)
        val oldPress = onMain { softButton("z").apply { touch(MotionEvent.ACTION_DOWN) } }
        focus(screen.second, R.string.candidate_empty)
        onMain {
            check(!oldPress.isPressed)
            oldPress.touch(MotionEvent.ACTION_UP)
        }
        key("b")
        expect(screen.second, "b", 0)
    }

    @Test
    fun cancelledStrokeAndClearedRecognitionKeepTheTypedDraft() {
        type("hi")
        click("toolMore")
        click("toolHandwrite")
        await("handwriting drawer") { imeView("handwriteStatus") != null }
        onMain {
            val root = ownedPanel()
            val canvas = root.findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
            canvas.touch(MotionEvent.ACTION_DOWN, 2f)
            canvas.touch(MotionEvent.ACTION_MOVE)
            canvas.touch(MotionEvent.ACTION_CANCEL)
            check(canvas.strokeGroups().isEmpty())
            canvas.touch(MotionEvent.ACTION_DOWN, 2f)
            canvas.touch(MotionEvent.ACTION_UP)
            check(canvas.strokeGroups().size == 1)
            check(root.findViewById<View>(R.id.handwriteClearButton).performClick())
            canvas.touch(MotionEvent.ACTION_DOWN, 2f)
            canvas.touch(MotionEvent.ACTION_UP)
            check(root.findViewById<View>(R.id.toolKeyboard).performClick())
            check(root.findViewById<View>(R.id.toolMore).performClick())
            check(root.findViewById<View>(R.id.toolHandwrite).performClick())
            val status = root.findViewById<TextView>(R.id.handwriteStatus)
            check(status.text == context.getString(R.string.handwrite_status_idle))
        }
        instrumentation.waitForIdleSync()
        click("toolKeyboard")
        key("t")
        expect(screen.first, "hit", 0)
    }

    @Test
    fun removedHandwritingChipsCannotReplaceANewDraft() {
        click("toolMore")
        click("toolHandwrite")
        await("handwriting drawer") { imeView("handwriteStatus") != null }
        onMain {
            val canvas = ownedPanel().findViewById<SuzakuHandwriteCanvasView>(R.id.handwriteCanvas)
            canvas.touch(MotionEvent.ACTION_DOWN, 2f)
            canvas.touch(MotionEvent.ACTION_UP)
        }
        expect(screen.first, "wave", 0)
        val old = onMain {
            val root = ownedPanel()
            val strip = root.findViewById<LinearLayout>(R.id.handwriteCandidateStrip)
            val chip = checkNotNull(strip.getChildAt(1))
            check(root.findViewById<View>(R.id.handwriteClearButton).performClick())
            check(chip.performClick())
            check(strip.childCount == 0)
            chip
        }
        focus(screen.second, R.string.candidate_empty)
        key("x")
        expect(screen.second, "x", 0)
        click("toolMore")
        click("toolHandwrite")
        onMain { check(old.performClick()) }
        click("toolKeyboard")
        key("y")
        expect(screen.second, "xy", 0)
    }

    @Test
    fun pagingAndRotationKeepTheSpellingUntilTheSecondPageChoice() {
        val full = bounds("imePanel")
        click("toolMore")
        click("toolSettings")
        await("settings drawer") { imeView("settingsHapticFeedback") != null }
        click("toolKeyboard")
        awaitPanel("original typing layout after closing tools") { it == full }
        click("toolHand")
        awaitPanel("narrowed keyboard at left") { it.left == full.left && it.right < full.right }
        val left = bounds("imePanel")
        click("inputLanguage")
        expectLanguage("中")
        type("ni")
        expectPage(1)
        click("candidateNext")
        expectPage(2)
        cancelBackspacePress()
        expectPage(2)
        captureKeyboard("portrait-left")
        swipeFromEdge(forward = false)
        expectPage(1)
        swipeFromEdge(forward = true)
        expectPage(2)
        click("candidatePrevious")
        expectPage(1)
        click("candidateNext")
        expectPage(2)
        key("Backspace")
        expect(screen.first, "n", 0)
        await("single candidate hides paging controls") {
            imeView("candidatePage") == null && imeView("candidateNext") == null &&
                imeView("candidatePrevious") == null
        }
        key("i")
        expectPage(1)
        click("candidateNext")
        expectPage(2)
        click("toolHand")
        awaitPanel("narrowed keyboard at right") {
            it.right == full.right && it.width() == left.width()
        }
        val (oldPrevious, oldSwipe) = onMain {
            val panel = ownedPanel()
            val previous = panel.findViewById<View>(R.id.candidatePrevious)
            val scroll = panel.findViewById<View>(R.id.candidateStrip).parent as SuzakuCandidateScrollView
            check(previous.isEnabled)
            previous to checkNotNull(scroll.onPage)
        }
        val oldPress = onMain {
            val pressed = softButton("x").apply { touch(MotionEvent.ACTION_DOWN) }
            screen.first.addOnLayoutChangeListener { _, _, top, _, bottom, _, _, _, _ ->
                minEditorHeight = minOf(minEditorHeight, bottom - top)
            }
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
            pressed
        }
        awaitPanel("shorter right-hand keyboard after rotation") {
            screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE &&
                it.left > full.left && it.right > full.right && it.height() < full.height()
        }
        onMain {
            check(!oldPress.isPressed && !oldPress.isAttachedToWindow)
            oldPress.touch(MotionEvent.ACTION_UP)
            // Both requests would be legal on page two of the new dock.
            // Neither detached control owns the new presentation.
            check(!oldPrevious.isAttachedToWindow)
            check(oldPrevious.performClick())
            oldSwipe(-1)
            check(SuzakuNativeBridge.nativeRenderPage()[2] == "1")
            check(ownedPanel().findViewById<View>(R.id.auxiliaryDrawers) == null)
        }
        expect(screen.first, "ni", 0)
        captureKeyboard("landscape-right")
        expectPage(2)
        click("dockSwapHand")
        awaitPanel("left-hand keyboard after a single side tap") {
            it.left == full.left && it.right < bounds("dockSwapHand").left
        }
        expectPage(2)
        click("candidateStrip", "你们")
        expect(screen.first, "你们")
        click("dockFullWidth")
        awaitPanel("full-width landscape keyboard") { it.left == full.left && it.right > full.right }
        onMain {
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
        }
        awaitPanel("original full-width keyboard") { it == full }
        expect(screen.first, "你们")
    }

    @Test
    fun correctionsAndContinuationsRequireAChoiceInThisEditor() {
        type("hlelo")
        expect(screen.first, "hlelo", 0)
        click("candidateStrip", "hello")
        expect(screen.first, "hello")
        key("Space")
        key("w")
        expect(screen.first, "hello w", 6)
        check(onMain { SuzakuNativeBridge.nativeCandidateLabel(1) == "world" }) {
            "Missing contextual word after corrected spelling and Space"
        }
        click("candidateStrip", "world")
        expect(screen.first, "hello world")
        key("Space")
        type("teh")
        key("Done")
        expect(screen.first, "hello world teh")
        key("Space")
        type("hel")
        click("candidateStrip", "hello")
        key("Space")
        focus(screen.second, R.string.candidate_empty)
        key("w")
        click("candidateStrip", "with")
        expect(screen.second, "with")
    }

    @Test
    fun scrollingAndTypingKeepsAnUnchangedSentenceWithinReach() {
        type("he")
        expect(screen.first, "he", 0)
        val label = "hello, how are you?"
        fun sentenceOffset(scrollToSentence: Boolean): Int = onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            val chip = (0 until strip.childCount).mapNotNull { strip.getChildAt(it) as? TextView }
                .single { it.text.toString().substringAfter(' ') == label }
            if (scrollToSentence) scroll.scrollTo(chip.left, 0)
            check(scroll.scrollX > 0)
            chip.left - scroll.scrollX
        }
        val offset = sentenceOffset(true)
        key("l")
        expect(screen.first, "hel", 0)
        check(sentenceOffset(false) == offset)
        click("candidateStrip", label)
        expect(screen.first, label)
    }

    @Test
    fun anOldPressCannotCommitTheNewLabelInTheSameSlot() {
        type("he")
        expect(screen.first, "he", 0)
        val time = SystemClock.uptimeMillis()
        fun touch(action: Int) = onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            val chip = strip.getChildAt(2) as TextView
            val x = chip.left + chip.width / 2f - scroll.scrollX
            check(x > 0 && x < scroll.width)
            val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action, x, scroll.height / 2f, 0)
            try {
                check(scroll.dispatchTouchEvent(event))
                if (action == MotionEvent.ACTION_DOWN) check(chip.isPressed)
            } finally {
                event.recycle()
            }
        }
        touch(MotionEvent.ACTION_DOWN)
        onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            strip.requestLayout()
            // Type and erase before the deferred strip render. Every visible
            // label survives, but the press from the earlier edit must not.
            for (label in listOf("x", "Backspace")) {
                val button = softButton(label)
                button.touch(MotionEvent.ACTION_DOWN)
                button.touch(MotionEvent.ACTION_UP)
            }
            check(!strip.getChildAt(2).isPressed)
        }
        instrumentation.waitForIdleSync()
        touch(MotionEvent.ACTION_UP)
        instrumentation.waitForIdleSync()
        expect(screen.first, "he", 0)
        touch(MotionEvent.ACTION_DOWN)
        key("l")
        touch(MotionEvent.ACTION_UP)
        instrumentation.waitForIdleSync()
        expect(screen.first, "hel", 0)
        click("candidateStrip", "hello")
        expect(screen.first, "hello")
    }

    @Test
    fun softKeysReplaceCompositionAndRespectEditorBoundaries() {
        expectLanguage("EN")
        val restingStrip = bounds("candidateStrip")
        val restingKeys = bounds("keyboardRows")
        key("a")
        expect(screen.first, "a", 0)
        key("Backspace")
        expect(screen.first, "")
        type("hello w")
        expect(screen.first, "hello w", 0)
        key("Done")
        expect(screen.first, "hello w")
        key("Space")
        type("hel")
        expect(screen.first, "hello w hel", 8)
        click("candidateStrip", "hello")
        expect(screen.first, "hello w hello")

        focus(screen.second, R.string.candidate_empty)
        type("nihao")
        expect(screen.second, "nihao", 0)
        click("inputLanguage")
        expectLanguage("中")
        expect(screen.second, "nihao", 0)
        check(bounds("candidateStrip").height() == restingStrip.height())
        check(bounds("keyboardRows") == restingKeys)
        click("candidateStrip", "你好")
        expect(screen.second, "你好")
        click("inputLanguage")
        expectLanguage("日")
        type("arigatou")
        expect(screen.second, "你好arigatou", 2)
        click("candidateStrip", "ありがとう")
        expect(screen.second, "你好ありがとう")
        click("inputLanguage")
        expectLanguage("EN")

        key("x")
        expect(screen.second, "你好ありがとうx", "你好ありがとう".length)
        focus(screen.password, R.string.candidate_secure_input)
        key("p")
        expect(screen.password, "p")
        focus(screen.number, R.string.candidate_direct_input)
        key("7")
        expect(screen.number, "7")
    }
}
