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
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.Drawable
import android.graphics.drawable.LayerDrawable
import android.os.Build
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.provider.Settings
import android.text.Spanned
import android.text.style.ImageSpan
import android.view.ContextThemeWrapper
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.InputMethodManager
import android.view.inspector.WindowInspector
import android.widget.EditText
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.RadioGroup
import android.widget.ScrollView
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assume.assumeTrue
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
    private val initialLanguages = preferences.languages
    private val initialPosition = preferences.bubblePosition
    private val initialHand = preferences.hand
    private val initialAppearance = preferences.appearance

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
        preferences.languages = SuzakuLanguagePair()
        preferences.bubblePosition = null
        preferences.hand = SuzakuHand.FULL
        preferences.appearance = SuzakuAppearance()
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
        preferences.appearance = initialAppearance
        preferences.hand = initialHand
        preferences.languages = initialLanguages
        preferences.bubblePosition = initialPosition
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
        val ownsFocus = onMain { focusedEditor.hasWindowFocus() && focusedEditor.isFocused }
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

    // The accessibility window can still be translating onto the display.
    // Measure the actual laid-out IME under the focused test editor. A strip
    // can be wider than its viewport, so use its full, unclipped dimensions.
    private fun visibleBounds(id: Int): Rect? = onMain {
        if (!screen.hasWindowFocus() || screen.currentFocus !== focusedEditor) return@onMain null
        val view = activeView(id)?.takeUnless { it.isLayoutRequested } ?: return@onMain null
        val position = IntArray(2)
        view.getLocationOnScreen(position)
        Rect(position[0], position[1], position[0] + view.width, position[1] + view.height)
    }

    private fun bounds(id: Int): Rect {
        val name = context.resources.getResourceEntryName(id)
        var measured: Rect? = null
        await("visible, laid-out IME control $name") {
            measured = visibleBounds(id)
            measured != null && imeView(name) != null
        }
        return checkNotNull(measured)
    }

    private fun expectLanguage(label: String) {
        await("language $label") { imeView("inputLanguage")?.text?.toString() == label }
    }

    private fun openLanguages() {
        await("long press to choose the language") {
            imeView("inputLanguage")?.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK) == true
        }
        instrumentation.waitForIdleSync()
        await("three language options") {
            listOf("languageEnglish", "languageChinese", "languageJapanese").all { imeView(it) != null }
        }
    }

    private fun chooseLanguage(id: String) {
        openLanguages()
        click(id)
        await("language bar restored") { imeView("inputLanguage") != null && imeView("languagePicker") == null }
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
                val bounds = visibleBounds(R.id.imePanel) ?: return@await false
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

    private fun activePanel(): View? = activeView(R.id.imePanel)

    private fun activeView(id: Int): View? = WindowInspector.getGlobalWindowViews()
        .mapNotNull { it.findViewById<View>(id) }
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
        // Surface rotation can drop window focus between the layout check
        // and this frame. Verify ownership and draw in one main-thread turn.
        var capture: Bitmap? = null
        await("keyboard under the first editor for $name") {
            capture = onMain {
                if (!screen.hasWindowFocus() || screen.currentFocus !== screen.first) return@onMain null
                val keyboard = activePanel()?.parent as? View ?: return@onMain null
                if (keyboard.isLayoutRequested) return@onMain null
                Bitmap.createBitmap(keyboard.width, keyboard.height, Bitmap.Config.ARGB_8888).also {
                    keyboard.draw(Canvas(it))
                }
            }
            capture != null
        }
        val bitmap = checkNotNull(capture)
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
        val full = bounds(R.id.imePanel)
        click("toolMore")
        click("toolSettings")
        await("settings drawer") { imeView("settingsHapticFeedback") != null }
        click("toolKeyboard")
        awaitPanel("original typing layout after closing tools") { it == full }
        click("toolHand")
        awaitPanel("narrowed keyboard at left") { it.left == full.left && it.right < full.right }
        val left = bounds(R.id.imePanel)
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
            val swap = visibleBounds(R.id.dockSwapHand) ?: return@awaitPanel false
            it.left == full.left && it.right < swap.left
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

    private fun expectSkin(skin: SuzakuSkin) {
        val desired = ContextThemeWrapper(context, skin.style).skinColor(R.attr.skinCanvas)
        await("keyboard drawn with ${skin.code}") {
            onMain {
                val panel = activePanel() ?: return@onMain false
                (panel.background as? ColorDrawable)?.color == desired &&
                    panel.findViewById<TextView>(R.id.composePreview).currentTextColor ==
                    panel.context.skinColor(R.attr.skinInk)
            }
        }
    }

    private fun chooseSkin(rowId: Int, skin: SuzakuSkin) {
        val button = onMain {
            val row = ownedPanel().findViewById<LinearLayout>(rowId)
            val options = row.getChildAt(1) as RadioGroup
            val symbols = SuzakuSkin.entries.map { (options.getChildAt(it.ordinal) as TextView).compoundDrawables[1] }
            check(symbols.all { it != null } && symbols.map { it.constantState }.distinct().size == 4)
            options.getChildAt(skin.ordinal).apply {
                requestRectangleOnScreen(Rect(0, 0, width, height), true)
            }
        }
        await("visible ${skin.code} button") { onMain { button.getGlobalVisibleRect(Rect()) } }
        onMain { check(button.performClick()) }
        instrumentation.waitForIdleSync()
    }

    private fun followSystem() {
        onMain {
            val toggle = ownedPanel().findViewById<View>(R.id.skinFollowSystem)
            toggle.requestRectangleOnScreen(Rect(0, 0, toggle.width, toggle.height), true)
        }
        click("skinFollowSystem")
    }

    @Test
    fun everyGuardianFollowsTheKeyboardAndCollapsedBubble() {
        fun render(drawable: Drawable, pixels: Int): Bitmap {
            // Downscaling a previously drawn vector can reuse a larger cache.
            // Rasterize both copies at least as large as the intrinsic icon.
            val copy = checkNotNull(drawable.constantState).newDrawable(context.resources).mutate()
            return Bitmap.createBitmap(pixels, pixels, Bitmap.Config.ARGB_8888).also {
                copy.setBounds(0, 0, pixels, pixels)
                copy.draw(Canvas(it))
            }
        }
        fun sameIcon(actual: Drawable, expected: Int) {
            val reference = checkNotNull(context.getDrawable(expected))
            check(actual.intrinsicWidth == reference.intrinsicWidth && actual.intrinsicHeight == reference.intrinsicHeight)
            val pixels = maxOf(96, reference.intrinsicWidth, reference.intrinsicHeight)
            val first = render(actual, pixels)
            val second = render(reference, pixels)
            check(first.sameAs(second))
            first.recycle()
            second.recycle()
        }
        for ((skin, full, small) in listOf(
            Triple(SuzakuSkin.SUZAKU, R.drawable.ic_launcher, R.drawable.compact_bubble_suzaku),
            Triple(SuzakuSkin.BAIHU, R.drawable.ic_baihu, R.drawable.compact_bubble_baihu),
            Triple(SuzakuSkin.QINGLONG, R.drawable.ic_qinglong, R.drawable.compact_bubble_qinglong),
            Triple(SuzakuSkin.XUANWU, R.drawable.ic_xuanwu, R.drawable.compact_bubble_xuanwu),
        )) {
            if (skin != SuzakuSkin.SUZAKU) {
                click("toolMore")
                click("toolSettings")
                chooseSkin(R.id.skinManual, skin)
                click("toolKeyboard")
            }
            expectSkin(skin)
            bounds(R.id.toolAssistant)
            onMain {
                val dock = ownedPanel().parent as View
                val button = dock.findViewById<TextView>(R.id.toolAssistant)
                val title = button.text as Spanned
                val badge = title.getSpans(0, 1, ImageSpan::class.java).single().drawable as LayerDrawable
                check(button.layout.getEllipsisCount(0) == 0)
                sameIcon(badge.getDrawable(1), small)
                sameIcon(dock.findViewById<ImageButton>(R.id.compactBubbleButton).drawable, full)
            }
            captureKeyboard("home-${skin.code}")
        }
        click("toolCollapse")
        await("Xuanwu badge expands the keyboard") { imeView("compactBubbleButton") != null }
        click("compactBubbleButton")
        expectSkin(SuzakuSkin.XUANWU)
    }

    @Test
    fun keyboardSkinControlsPreserveTheDraftAndTheOtherTwoChoices() {
        expectSkin(SuzakuSkin.SUZAKU)
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        click("toolMore")
        click("toolSettings")
        chooseSkin(R.id.skinManual, SuzakuSkin.QINGLONG)
        expectSkin(SuzakuSkin.QINGLONG)
        followSystem()
        chooseSkin(R.id.skinLight, SuzakuSkin.BAIHU)
        chooseSkin(R.id.skinDark, SuzakuSkin.XUANWU)
        val auto = SuzakuAppearance(true, SuzakuSkin.QINGLONG, SuzakuSkin.BAIHU, SuzakuSkin.XUANWU)
        check(SuzakuImeSettingsStore(context).appearance == auto)
        expectSkin(auto.resolve(context.resources.configuration.uiMode))
        captureKeyboard("skin-controls")
        followSystem()
        expectSkin(SuzakuSkin.QINGLONG)
        check(preferences.appearance == auto.copy(followSystem = false))
        click("toolKeyboard")
        expectPage(2)
        captureKeyboard("skin-qinglong")
        click("candidateStrip", "你们")
        expect(screen.first, "你们")
    }

    // Opt in only on a disposable emulator. Never change a phone's night mode.
    @Test
    fun systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("toggleNightMode") == "1" &&
            Build.HARDWARE in setOf("goldfish", "ranchu"))
        fun shell(command: String) =
            ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command))
                .bufferedReader().use { it.readText().trim() }
        fun mode() = shell("cmd uimode night").substringAfterLast(' ')
        val initial = mode()
        check(initial in listOf("yes", "no"))
        fun switchTo(wanted: String) {
            if (mode() == wanted) return
            // On API 29 the shell can query night mode but only the system UI
            // is allowed to change it. Use the real tile in this English AVD.
            shell("cmd statusbar expand-settings")
            try {
                await("system Dark theme tile") {
                    automation.windows.asSequence().mapNotNull { it.root }
                        .filter { it.packageName == "com.android.systemui" }
                        .flatMap { it.findAccessibilityNodeInfosByText("Dark theme") }
                        .filter { it.isVisibleToUser && it.text?.toString() == "Dark theme" }
                        .any { label ->
                            val tile = generateSequence(label) { it.parent }
                                .firstOrNull { it.isClickable && it.isEnabled }
                            tile?.performAction(AccessibilityNodeInfo.ACTION_CLICK) == true
                        }
                }
                await("Android changed night mode") { mode() == wanted }
            } finally {
                shell("cmd statusbar collapse")
            }
            await("test activity regained focus") { onMain { screen.hasWindowFocus() } }
        }
        val full = bounds(R.id.imePanel)
        click("toolHand")
        awaitPanel("left before mode change") { it.left == full.left && it.width() < full.width() }
        click("toolMore")
        click("toolSettings")
        followSystem()
        chooseSkin(R.id.skinLight, SuzakuSkin.BAIHU)
        click("toolKeyboard")
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        try {
            for ((setting, skin) in listOf("no" to SuzakuSkin.BAIHU, "yes" to SuzakuSkin.XUANWU,
                "no" to SuzakuSkin.BAIHU)) {
                switchTo(setting)
                expectSkin(skin)
                expectLanguage("中")
                awaitPanel("left after ${skin.code}") { it.left == full.left && it.width() < full.width() }
                expectPage(2)
                captureKeyboard("skin-${skin.code}")
            }
            click("candidateStrip", "你们")
            expect(screen.first, "你们")
        } finally {
            switchTo(initial)
        }
    }

    private fun openWheel(expectedCount: Int) {
        onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val wheel = (0 until strip.childCount).mapNotNull { strip.getChildAt(it) as? TextView }
                .single { it.compoundDrawablesRelative[0] != null }
            check(!wheel.contentDescription.isNullOrEmpty())
            (strip.parent as SuzakuCandidateScrollView).scrollTo(wheel.left, 0)
            check(wheel.performClick())
        }
        await("current continuation wheel with $expectedCount choices") {
            onMain {
                val arc = activePanel()?.findViewById<ViewGroup>(R.id.fanArc)
                arc != null && arc.isShown && arc.isLaidOut && arc.childCount == expectedCount + 1
            }
        }
    }

    private fun scrub(from: Int, to: Int, cancel: Boolean = false) = onMain {
        val arc = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
        val time = SystemClock.uptimeMillis()
        fun touch(action: Int, index: Int) {
            val chip = arc.getChildAt(index)
            val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action,
                chip.x + chip.width / 2f, chip.y + chip.height / 2f, 0)
            try {
                check(arc.dispatchTouchEvent(event))
            } finally {
                event.recycle()
            }
        }
        touch(MotionEvent.ACTION_DOWN, from)
        touch(MotionEvent.ACTION_MOVE, to)
        check(arc.getChildAt(to).isSelected)
        touch(if (cancel) MotionEvent.ACTION_CANCEL else MotionEvent.ACTION_UP, to)
        check(arc.getChildAt(if (cancel) from else to).isSelected)
    }

    @Test
    fun wheelPreviewsTheWholeReplacementAndOnlyApplyCommits() {
        click("inputLanguage")
        type("mingtianxiawu")
        expect(screen.first, "mingtianxiawu", 0)
        val keys = bounds(R.id.keyboardRows)
        val originalHeight = onMain { screen.first.rootView.height }
        openWheel(2)
        check(bounds(R.id.keyboardRows) == keys)
        check(bounds(R.id.fanArc).bottom <= bounds(R.id.composeBar).top)
        scrub(0, 1, cancel = true)
        check(onMain { ownedPanel().findViewById<TextView>(R.id.fanPreview).text.toString() } == "明天下午可以安排。")
        scrub(0, 1)
        await("second complete sentence in the hub") {
            imeView("fanPreview")?.text?.toString() == "明天下午我会提前到。"
        }
        captureKeyboard("continuations-zh")
        check(onMain { screen.first.rootView.height == originalHeight && screen.password.height > 0 })
        expect(screen.first, "mingtianxiawu", 0)
        click("fanExpand")
        expect(screen.first, "mingtianxiawu", 0)
        click("fanExpand")
        click("fanApply")
        expect(screen.first, "明天下午我会提前到。")
        await("wheel dismissed after adopting one candidate") { imeView("fanArc") == null }
    }

    @Test
    fun longWheelSelectionReadsOnceAndPausesForManualReview() {
        // This phrase fits without scrolling on a wide, full-size phone.
        // Exercise genuine overflow in the narrower one-handed layout.
        val full = bounds(R.id.imePanel)
        click("toolHand")
        awaitPanel("one-handed keyboard for long endings") { it.width() < full.width() }
        click("inputLanguage")
        type("qingwenxianzai")
        click("candidateNext")
        openWheel(4)
        scrub(0, 1)
        val hub = onMain { ownedPanel().findViewById<TextView>(R.id.fanPreview).parent as ScrollView }
        val ring = onMain { ownedPanel().findViewById<ViewGroup>(R.id.fanArc) }
        await("only the selected ending and center move") { onMain {
            hub.scrollY > 0 && ring.getChildAt(1).scrollY > 0 && ring.getChildAt(0).scrollY == 0
        } }
        val paused = onMain {
            val end = hub.getChildAt(0).height - hub.height
            check(hub.scrollY in 1 until end)
            hub.touch(MotionEvent.ACTION_DOWN)
            hub.touch(MotionEvent.ACTION_UP)
            hub.scrollY
        }
        val cuePause = onMain { ring.getChildAt(1).scrollY }
        captureKeyboard("continuations-zh-long")
        SystemClock.sleep(950)
        check(onMain { hub.scrollY == paused && ring.getChildAt(1).scrollY == cuePause })
        scrub(1, 3)
        check(onMain { ring.getChildAt(1).scrollY == 0 })
        await("new ending reaches its final line") {
            onMain { hub.scrollY > 0 && hub.scrollY + hub.height == hub.getChildAt(0).height }
        }
        expect(screen.first, "qingwenxianzai", 0)
        click("fanExpand")
        check(onMain { hub.scrollY == 0 })
        click("fanApply")
        expect(screen.first, "请问现在能上车吗？不能的话就再等一会儿。")
    }

    @Test
    fun aClosedOrStaleWheelNeverWritesToAnEditor() {
        chooseLanguage("languageJapanese")
        type("nihongo")
        expect(screen.first, "nihongo", 0)
        openWheel(2)
        val stale = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
        click("fanCancel")
        expect(screen.first, "nihongo", 0)
        openWheel(2)
        key("x")
        key("Backspace")
        expect(screen.first, "nihongo", 0)
        check(imeView("fanArc") == null)
        openWheel(2)
        onMain {
            check(!stale.isAttachedToWindow)
            stale.performClick()
        }
        expect(screen.first, "nihongo", 0)
        click("inputLanguage")
        expectLanguage("EN")
        check(imeView("fanArc") == null)
        click("inputLanguage")
        expectLanguage("日")
        openWheel(2)
        val previous = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
        focus(screen.password, R.string.candidate_secure_input)
        onMain {
            check(!previous.isAttachedToWindow)
            previous.performClick()
        }
        expect(screen.password, "")
        check(imeView("fanArc") == null)
    }

    @Test
    fun theSecondPageWheelFollowsTheHandAndRestoresAfterRotation() {
        val initial = bounds(R.id.imePanel)
        click("toolHand")
        awaitPanel("one-handed keyboard at left") { it.left == initial.left && it.width() < initial.width() }
        type("please send")
        expect(screen.first, "please send", 0)
        click("candidateNext")
        openWheel(3)
        scrub(0, 2)
        captureKeyboard("continuations-en-left")
        expect(screen.first, "please send", 0)
        click("candidatePrevious")
        check(imeView("fanArc") == null)
        click("candidateNext")
        openWheel(3)
        val previous = onMain {
            val button = ownedPanel().findViewById<View>(R.id.fanApply)
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
            button
        }
        awaitPanel("new landscape dock with no stale preview") {
            screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE &&
                !previous.isAttachedToWindow && it.height() < initial.height()
        }
        onMain { previous.performClick() }
        expect(screen.first, "please send", 0)
        check(imeView("fanArc") == null)
        openWheel(3)
        check(imeView("keyboardRows") == null)
        check(bounds(R.id.fanApply).right <= bounds(R.id.fanArc).left)
        captureKeyboard("continuations-en-landscape")
        click("fanCancel")
        await("keyboard restored after cancel") { imeView("keyboardRows") != null }
        openWheel(3)
        scrub(0, 2)
        click("fanApply")
        expect(screen.first, "please send me your number.")
    }

    private fun expectChat(text: String) = await("assistant composer") {
        imeView("assistantPanel") != null && imeView("composePreview")?.text?.toString() == text
    }

    @Test
    fun assistantPracticeIsSeparateFromTheProtectedTypingField() {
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
            expectChat(context.getString(R.string.assistant_compose))
            type("bye")
            expectChat("bye")
            expect(practice, "go", 0)
            onMain { check(toggle.performClick()) }
            await("cleared practice") { onMain { !practice.isShown && practice.text.isEmpty() } }
            focus(regular, R.string.candidate_empty)
            check(imeView("toolAssistant") == null && imeView("assistantPanel") == null)
            check(onMain { regular.text.toString() == "hi" })
        } finally {
            onMain { setup.finish() }
        }
    }

    @Test
    fun keyboardHomeChatKeepsOriginalDraftAndLanguageUntilExplicitApply() {
        captureKeyboard("assistant-home")
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        click("toolAssistant")
        expectChat(context.getString(R.string.assistant_compose))
        check(imeView("assistantSend") == null)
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
        expectChat(context.getString(R.string.assistant_compose))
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

    @Test
    fun assistantCommandsAndHandwritingAreReviewedBeforeInsertion() {
        type("hi")
        click("toolAssistant")
        click("assistantCommands")
        captureKeyboard("assistant-commands")
        click("assistantChoices", "/input ja")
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
        expectChat(context.getString(R.string.assistant_compose))
        click("toolAssistant")
        expect(screen.first, "hi", 0)
    }

    @Test
    fun staleChatActionsCannotReachOtherOrPrivateEditors() {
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
        expectChat(context.getString(R.string.assistant_compose))
        onMain { stale.performClick() }
        expect(screen.second, "")
        click("toolAssistant")
        key("x")
        expect(screen.second, "x", 0)
    }

    @Test
    fun assistantUsesLocalWheelWithoutWritingToTheApp() {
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

    @Test
    fun languageChangesKeepTheDraftAndCancelThePreviousThumb() {
        type("niha")
        expect(screen.first, "niha", 0)
        onMain {
            val language = ownedPanel().findViewById<TextView>(R.id.inputLanguage)
            for (held in listOf("o", "Backspace")) {
                val oldKey = softButton(held)
                oldKey.touch(MotionEvent.ACTION_DOWN)
                check(oldKey.isPressed)
                check(language.performClick())
                check(!oldKey.isPressed)
                oldKey.touch(MotionEvent.ACTION_UP)
            }
            check(language.text.toString() == "EN")
            repeat(15) {
                for (expected in listOf("中", "EN")) {
                    check(language.performClick())
                    check(language.text.toString() == expected)
                }
            }
            check(language.performClick())
        }
        expectLanguage("中")
        chooseLanguage("languageJapanese")
        expectLanguage("日")
        click("inputLanguage")
        expectLanguage("中")
        chooseLanguage("languageChinese")
        check(preferences.languages.previous == SuzakuInputLanguage.JAPANESE)
        expect(screen.first, "niha", 0)
        key("Backspace")
        expect(screen.first, "nih", 0)
        type("ao")
        click("candidateStrip", "你好")
        expect(screen.first, "你好")
        focus(screen.second, R.string.candidate_empty)
        expectLanguage("中")
        expect(screen.second, "")
        expect(screen.first, "你好")
    }

    @Test
    fun choosingLanguagesNeverMovesTheAssistantOrTheDraft() {
        val assistant = bounds(R.id.toolAssistant)
        val typing = bounds(R.id.keyboardRows)
        captureKeyboard("stable-before")
        click("inputLanguage")
        type("ni")
        expectPage(1)
        click("candidateNext")
        expectPage(2)
        check(assistant == bounds(R.id.toolAssistant))
        captureKeyboard("stable-edit")
        openLanguages()
        check(typing == bounds(R.id.keyboardRows))
        captureKeyboard("language-choice")
        click("languageCancel")
        expectPage(2)
        check(assistant == bounds(R.id.toolAssistant))
        chooseLanguage("languageChinese")
        expectPage(2)
        click("inputLanguage")
        expectLanguage("EN")
        click("inputLanguage")
        expectLanguage("中")
        repeat(2) { key("Backspace") }
        expect(screen.first, "")
        check(typing == bounds(R.id.keyboardRows))
        check(assistant == bounds(R.id.toolAssistant))
        openLanguages()
        val stale = onMain { ownedPanel().findViewById<View>(R.id.languageJapanese) }
        focus(screen.second, R.string.candidate_empty)
        onMain {
            check(!stale.isAttachedToWindow)
            stale.performClick()
        }
        expectLanguage("中")
        expect(screen.second, "")
        check(preferences.languages == SuzakuLanguagePair(SuzakuInputLanguage.CHINESE))
        focus(screen.password, R.string.candidate_secure_input)
        check(imeView("inputLanguage") == null && imeView("languagePicker") == null)
    }

    @Test
    fun changingFieldsWhileFoldedOpensAFreshKeyboard() {
        type("hi")
        expect(screen.first, "hi", 0)
        click("toolCollapse")
        await("folded before field switch") {
            imeView("compactBubbleButton") != null && imeView("keyboardRows") == null
        }
        focus(screen.second, R.string.candidate_empty)
        await("new editor opens expanded") {
            imeView("compactBubbleButton") == null && imeView("keyboardRows") != null
        }
        expect(screen.second, "")
        key("b")
        expect(screen.second, "b", 0)
        check(onMain { screen.first.text.toString() == "hi" })
    }

    @Test
    fun rotationCannotAdoptIdenticalTextFromAnotherField() {
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        onMain {
            screen.second.setText("ni")
            screen.second.setSelection(2)
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
            check(screen.second.requestFocus())
        }
        focus(screen.second, R.string.candidate_empty)
        awaitPanel("new field in landscape") {
            screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
        }
        expect(screen.second, "ni")
        check(imeView("candidatePage") == null)
        key("a")
        expect(screen.second, "nia", 2)
        check(onMain { screen.first.text.toString() == "ni" })
    }

    @Test
    fun repeatedTurnsKeepTheJapaneseDraftEditable() {
        chooseLanguage("languageJapanese")
        type("daijoubu")
        expect(screen.first, "daijoubu", 0)
        val portrait = bounds(R.id.imePanel)
        repeat(2) {
            onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
            awaitPanel("landscape Japanese keyboard") {
                screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE &&
                    it.height() < portrait.height()
            }
            expect(screen.first, "daijoubu", 0)
            key("Backspace")
            expect(screen.first, "daijoub", 0)
            onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
            awaitPanel("portrait Japanese keyboard") { it == portrait }
            expect(screen.first, "daijoub", 0)
            key("u")
            expect(screen.first, "daijoubu", 0)
        }
        check(onMain { screen.first.selectionStart == 8 && screen.first.selectionEnd == 8 })
    }

    @Test
    fun rotationCanContinueAnExistingSpellingWithoutDuplicatingThePrefix() {
        onMain {
            screen.first.setText("一 ")
            screen.first.setSelection(2)
        }
        type("hi")
        expect(screen.first, "一 hi", 2)
        val initial = bounds(R.id.imePanel)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape with a prefix") {
            screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE &&
                it.height() < initial.height()
        }
        expect(screen.first, "一 hi", 2)
        key("t")
        expect(screen.first, "一 hit", 2)
        key("Backspace")
        expect(screen.first, "一 hi", 2)
        onMain { screen.first.setSelection(3) }
        expect(screen.first, "一 hi")
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
        awaitPanel("portrait after moving the caret") { it == initial }
        expect(screen.first, "一 hi")
        check(onMain { screen.first.selectionStart == 3 && screen.first.selectionEnd == 3 })
    }

    @Test
    fun foldingHandsTheLayoutToTheBubbleBeforeItsFirstFrame() {
        type("ni")
        expect(screen.first, "ni", 0)
        val panel = onMain { ownedPanel() }
        val shell = onMain { (panel.parent as View).findViewById<View>(R.id.compactBubbleShell) }
        // Check during the click. Waiting for idle would miss a jump at the end of the fade.
        onMain {
            check(panel.findViewById<View>(R.id.toolCollapse).performClick())
            check(panel.visibility == View.GONE && shell.visibility == View.VISIBLE)
        }
        await("folded before reopening") { imeView("compactBubbleButton") != null }
        onMain {
            check(shell.findViewById<View>(R.id.compactBubbleButton).performClick())
            check(shell.visibility == View.GONE && panel.visibility == View.VISIBLE)
        }
        await("keyboard restored after folding") { imeView("keyboardRows") != null }
        expect(screen.first, "ni", 0)
        key("Backspace")
        expect(screen.first, "n", 0)
    }

    @Test
    fun collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft() {
        type("hi")
        expect(screen.first, "hi", 0)
        val button = onMain { (ownedPanel().parent as View).findViewById<View>(R.id.compactBubbleButton) }
        click("toolCollapse")
        await("ready for a two-dimensional drag") {
            onMain { button.isShown && !button.isLayoutRequested && activePanel() == null }
        }
        val origin = bounds(R.id.compactBubbleButton)
        onMain {
            fun touch(action: Int, x: Float, y: Float) {
                val time = SystemClock.uptimeMillis()
                val event = MotionEvent.obtain(time, time, action, x, y, 0)
                try { check(button.dispatchTouchEvent(event)) } finally { event.recycle() }
            }
            touch(MotionEvent.ACTION_DOWN, 30f, 30f)
            touch(MotionEvent.ACTION_MOVE, -210f, -245f)
            touch(MotionEvent.ACTION_UP, -240f, -270f)
        }
        await("dropped bubble, keyboard still folded") {
            val drop = visibleBounds(R.id.compactBubbleButton) ?: return@await false
            drop.left < origin.left - 100 && drop.top < origin.top - 100 && imeView("keyboardRows") == null
        }
        val dropped = bounds(R.id.compactBubbleButton)
        expect(screen.first, "hi", 0)
        click("compactBubbleButton")
        await("tap after the drag restores keyboard") { imeView("keyboardRows") != null }
        expect(screen.first, "hi", 0)
        click("toolCollapse")
        await("second collapse remembers the last position") {
            visibleBounds(R.id.compactBubbleButton) == dropped && imeView("compactBubbleButton") != null
        }
        click("compactBubbleButton")
        key("Backspace")
        expect(screen.first, "h", 0)
        click("toolCollapse")
        await("folded before landscape") { imeView("compactBubbleButton") != null }
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        await("a single folded keyboard in landscape") {
            onMain { !button.isAttachedToWindow &&
                screen.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE } &&
                imeView("compactBubbleButton") != null && imeView("keyboardRows") == null
        }
        check(onMain { screen.first.text.toString() == "h" && screen.first.selectionStart == 1 })
        click("compactBubbleButton")
        await("tap restores landscape keyboard") { imeView("keyboardRows") != null }
        check(onMain { screen.first.text.toString() == "h" })
    }

    @Test
    fun softKeysReplaceCompositionAndRespectEditorBoundaries() {
        expectLanguage("EN")
        val restingStrip = bounds(R.id.candidateStrip)
        val restingKeys = bounds(R.id.keyboardRows)
        if (Build.VERSION.SDK_INT >= 30) onMain {
            val panel = ownedPanel()
            val bars = panel.rootWindowInsets.getInsets(WindowInsets.Type.navigationBars())
            val rows = panel.findViewById<View>(R.id.keyboardRows)
            val location = IntArray(2)
            rows.getLocationInWindow(location)
            check(location[1] + rows.height <= panel.rootView.height - bars.bottom)
        }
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
        check(bounds(R.id.candidateStrip).height() == restingStrip.height())
        check(bounds(R.id.keyboardRows) == restingKeys)
        click("candidateStrip", "你好")
        expect(screen.second, "你好")
        chooseLanguage("languageJapanese")
        expectLanguage("日")
        type("arigatou")
        expect(screen.second, "你好arigatou", 2)
        click("candidateStrip", "ありがとう")
        expect(screen.second, "你好ありがとう")
        click("inputLanguage")
        expectLanguage("中")
        chooseLanguage("languageEnglish")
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
