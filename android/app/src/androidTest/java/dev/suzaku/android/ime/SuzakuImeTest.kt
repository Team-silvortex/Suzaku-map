package dev.suzaku.android.ime

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.ComponentName
import android.content.Context
import android.content.ContextWrapper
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
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.view.inspector.WindowInspector
import android.widget.EditText
import android.widget.ImageButton
import android.widget.LinearLayout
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
    private companion object {
        // Instrumentation force-stops the package that also owns this IME.
        // Only the very first synthetic editor may need a fresh system bind.
        var initialBinding = true
    }

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val context = instrumentation.targetContext
    private val automation = instrumentation.uiAutomation
    private lateinit var screen: ImeTestActivity
    private lateinit var focusedEditor: EditText
    private var minEditorHeight = Int.MAX_VALUE
    private var rotationStatus: (() -> String)? = null
    private var editorReadyMs = 0L
    private val preferences = SuzakuImeSettingsStore(context)
    private val initialLanguages = preferences.languages
    private val initialPosition = preferences.bubblePosition
    private val initialHand = preferences.hand
    private val initialAppearance = preferences.appearance
    private val initialSettings = preferences.load()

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
        preferences.save(SuzakuImeSettings())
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
        preferences.save(initialSettings)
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
        onMain { check(field.requestFocus()) }
        var requested = false
        var bindingNotice = false
        val started = SystemClock.uptimeMillis()
        val message = captions.getString(expectedStrip)
        await("fresh candidate strip for focused field (${captions.configuration.locales})") {
            val connected = onMain {
                if (!field.isShown || !field.isFocused || !field.hasWindowFocus()) return@onMain false
                val keyboard = checkNotNull(field.context.getSystemService(InputMethodManager::class.java))
                if (!requested) {
                    if (Build.VERSION.SDK_INT >= 30) {
                        val controller = field.windowInsetsController ?: return@onMain false
                        controller.show(WindowInsets.Type.ime())
                    } else {
                        if (!keyboard.isActive(field)) return@onMain false
                        val accepted = keyboard.showSoftInput(field, 0)
                        // On Q, the editor can be active before Android has
                        // rebound the IME process killed by am instrument.
                        // Require an accepted show within the original deadline,
                        // only waiting on the first blank fixture. A rejected
                        // request during a real editor transition still fails.
                        if (!accepted && initialBinding && field === screen.first && field.text.isEmpty()) {
                            if (!bindingNotice) {
                                bindingNotice = true
                                instrumentation.sendStatus(0, android.os.Bundle().apply {
                                    putString("stream", "Waiting for first blank Android 10 IME binding\n")
                                })
                            }
                            return@onMain false
                        }
                        check(accepted) { "Android rejected the keyboard for the focused editor" }
                    }
                    requested = true
                }
                // The old field can have exactly the same empty-strip hint.
                // Require the IME and the editor to agree on this connection
                // before delivering even the first synthetic key.
                val panel = activePanel()
                if (panel == null) {
                    // On Android 15 the former service can remain selected but
                    // unbound after "am instrument". Never restart a real test
                    // transition or an editor with text, or extend the deadline.
                    if (initialBinding && field === screen.first && field.text.isEmpty() &&
                        SystemClock.uptimeMillis() - started >= 3_500 && keyboard.isActive(field)
                    ) {
                        initialBinding = false
                        keyboard.restartInput(field)
                        requested = false
                        instrumentation.sendStatus(0, android.os.Bundle().apply {
                            putString("stream", "Rebinding first blank instrumentation editor\n")
                        })
                    }
                    return@onMain false
                }
                initialBinding = false
                val service = generateSequence(panel.context) { (it as? ContextWrapper)?.baseContext }
                    .filterIsInstance<SuzakuInputMethodService>().firstOrNull() ?: return@onMain false
                val info = service.currentInputEditorInfo ?: return@onMain false
                service.isInputViewShown && service.currentInputConnection != null && keyboard.isActive(field) &&
                    info.packageName == context.packageName && info.fieldId == field.id
            }
            if (!connected) return@await false
            if (expectedStrip == R.string.smart_idle) {
                return@await imeView("smartAction")?.contentDescription == message && imeView("candidateStrip") == null
            }
            val strip = imeView("candidateStrip") ?: return@await false
            strip.findAccessibilityNodeInfosByText(message).any {
                it.isVisibleToUser && it.text?.toString() == message
            }
        }
        if (!appLanguages.isEmpty) {
            val keyboards = onMain { ownedPanel().resources.configuration.locales }
            check(keyboards[0] == appLanguages[0]) {
                "Expected app languages $appLanguages, keyboard $keyboards"
            }
        }
    }

    // The instrumentation context may use the runner's system language.
    // Resolve expected labels independently from the requested app locales.
    private val appLanguages by lazy {
        if (Build.VERSION.SDK_INT >= 33) checkNotNull(context.getSystemService(android.app.LocaleManager::class.java)).applicationLocales
        else android.os.LocaleList.getEmptyLocaleList()
    }
    private val captions by lazy {
        if (appLanguages.isEmpty) context.resources
        else context.createConfigurationContext(Configuration().apply { setLocales(appLanguages) }).resources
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
                    it.isVisibleToUser && (it.contentDescription?.toString() == label || it.text?.toString() == label ||
                        it.text?.toString()?.substringAfter(' ') == label)
                } ?: return@await false
            }
            target.packageName == context.packageName && target.isVisibleToUser &&
                target.isEnabled && target.performAction(AccessibilityNodeInfo.ACTION_CLICK)
        }
        instrumentation.waitForIdleSync()
    }

    private fun key(label: String) = click("keyboardRows", label)

    private fun holdChoice(id: String) {
        await("long press on $id") {
            imeView(id)?.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK) == true
        }
        instrumentation.waitForIdleSync()
    }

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

    // An accessibility click can succeed even if most of the target has
    // scrolled out of the drawer. Check the actual rendered bounds and labels.
    private fun unclipped(view: View): Boolean {
        val rect = Rect()
        if (view.isLayoutRequested || !view.getGlobalVisibleRect(rect) ||
            rect.width() < view.width || rect.height() < view.height) return false
        if (view !is TextView) return true
        val lines = view.layout ?: return false
        val space = view.height - view.compoundPaddingTop - view.compoundPaddingBottom
        return lines.lineCount in 1..view.maxLines && lines.height <= space + 1 &&
            lines.getLineEnd(lines.lineCount - 1) == view.length() &&
            (0 until lines.lineCount).all {
                lines.getEllipsisCount(it) == 0 && lines.getLineMax(it) <= lines.width + 1
            }
    }

    private fun expectUnclipped(vararg ids: Int) {
        for (id in ids) await("fully visible ${context.resources.getResourceEntryName(id)}") {
            onMain { activeView(id)?.let(::unclipped) == true }
        }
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
        require(number in 1..2)
        val active = if (number == 1) R.id.candidateNext else R.id.candidatePrevious
        val inactive = if (number == 1) R.id.candidatePrevious else R.id.candidateNext
        await("candidate page $number of 2") {
            if (imeView("candidatePage")?.text?.toString() != "$number/2") return@await false
            val action = imeView(context.resources.getResourceEntryName(active)) ?: return@await false
            if (!action.isEnabled || !action.isClickable) return@await false
            val other = imeView(context.resources.getResourceEntryName(inactive))
            onMain {
                val panel = activePanel() ?: return@onMain false
                val pager = panel.findViewById<View>(R.id.candidatePager)
                val button = panel.findViewById<View>(active)
                val disabled = panel.findViewById<View>(inactive)
                if (!button.isEnabled || !unclipped(button) || disabled.isEnabled) return@onMain false
                // A single square combines the counter and the only legal arrow.
                // The other button must be disabled even when absent from accessibility.
                if (pager.width == button.width) {
                    other == null && disabled.visibility == View.GONE && button.width >= pager.height
                } else {
                    other?.isEnabled == false && disabled.isShown && unclipped(disabled)
                }
            }
        }
        expect(screen.first, "ni", 0)
    }

    // The new dock may draw before Android attaches the replacement editor.
    // Observe every drawn page, including frames where a tap is not legal.
    private fun withSecondPageVisible(turn: () -> Unit) {
        val root = onMain { ownedPanel().rootView }
        var frames = 0
        var missing = 0
        val observer = ViewTreeObserver.OnDrawListener {
            val panel = root.findViewById<View>(R.id.imePanel) ?: return@OnDrawListener
            if (!panel.isShown || !panel.isLaidOut) return@OnDrawListener
            frames++
            val page = panel.findViewById<TextView>(R.id.candidatePage)
            if (!page.isShown || page.text.toString() != "2/2" ||
                panel.findViewById<TextView>(R.id.composePreview).text.toString() != "ni"
            ) missing++
        }
        onMain { root.viewTreeObserver.addOnDrawListener(observer) }
        try {
            turn()
        } finally {
            onMain { root.viewTreeObserver.removeOnDrawListener(observer) }
        }
        check(frames > 0 && missing == 0) { "Missing spelling or second page on $missing of $frames frames" }
    }

    private fun checkShortChoicesFit(strip: LinearLayout) {
        val viewport = strip.parent as SuzakuCandidateScrollView
        val start = viewport.scrollX
        val second = strip.getChildAt(2)
        val end = second.right
        check(strip.getChildAt(0).left >= start && end <= start + viewport.width) {
            "Both short choices must fit before scrolling. End=$end, width=${viewport.width}, offset=$start"
        }
        if (viewport.canScrollHorizontally(1)) {
            check(end - second.paddingRight <= start + viewport.width - viewport.horizontalFadingEdgeLength) {
                "The second word overlaps the scroll fade"
            }
        }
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
                    "smallest editor height=$minEditorHeight, ${rotationStatus?.invoke().orEmpty()}"
            }
            throw IllegalStateException("$description, bounds=$lastBounds, $status", failure)
        }
    }

    private fun activePanel(): View? = activeView(R.id.imePanel)

    // A 320 dp phone already uses the minimum 30 dp keys and 3 dp gap in
    // portrait. Check the new dock and actual rows rather than waiting for
    // smaller keys than the keyboard permits.
    private fun landscapeFrom(portrait: Rect): (Rect) -> Boolean {
        val previous = onMain { ownedPanel() }
        val minimumRow = (33 * context.resources.displayMetrics.density).toInt()
        val atMinimum = onMain {
            previous.findViewById<ViewGroup>(R.id.keyboardRows).getChildAt(0).height == minimumRow
        }
        fun sections(panel: View?): String {
            if (panel == null) return "absent"
            val groups = listOf(R.id.composeBar, R.id.candidateBar, R.id.drawerContainer, R.id.keyboardRows)
            val rows = panel.findViewById<ViewGroup>(R.id.keyboardRows)
            val heights = groups.map { panel.findViewById<View>(it).height }
            return "sections=$heights rows=${(0 until rows.childCount).map { rows.getChildAt(it).height }}"
        }
        val before = onMain { sections(previous) }
        onMain {
            val rows = previous.findViewById<ViewGroup>(R.id.keyboardRows)
            check(rows.childCount >= 4 && (0 until rows.childCount).all {
                val row = rows.getChildAt(it)
                val visible = Rect()
                row.height >= minimumRow && row.getGlobalVisibleRect(visible) && visible.height() == row.height
            }) { "clipped portrait keyboard before rotation: $before" }
        }
        rotationStatus = {
            val panel = activePanel()
            val form = focusedEditor.parent?.parent as? View
            "portrait=$portrait $before minimum=$minimumRow atMinimum=$atMinimum " +
                "old=${previous.isAttachedToWindow} compact=${(panel?.parent as? SuzakuKeyboardDock)?.geometry?.compact} " +
                "editor=${focusedEditor.getGlobalVisibleRect(Rect())} top=${focusedEditor.top} " +
                "viewport=${form?.height} scroll=${form?.scrollY} ${sections(panel)}"
        }
        return { current ->
            onMain {
                val panel = activePanel() ?: return@onMain false
                val dock = panel.parent as SuzakuKeyboardDock
                if (screen.resources.configuration.orientation != Configuration.ORIENTATION_LANDSCAPE ||
                    previous.isAttachedToWindow || !dock.geometry.compact ||
                    !focusedEditor.getGlobalVisibleRect(Rect())
                ) return@onMain false
                if (!atMinimum) return@onMain current.height() < portrait.height()
                val rows = panel.findViewById<ViewGroup>(R.id.keyboardRows)
                current.height() == portrait.height() && rows.childCount == 4 &&
                    (0 until rows.childCount).all { rows.getChildAt(it).height == minimumRow }
            }
        }
    }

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

    private fun captureKeyboard(name: String, expectedField: EditText = screen.first) {
        if (InstrumentationRegistry.getArguments().getString("capture") != "1") return
        // Surface rotation can drop window focus between the layout check
        // and this frame. Verify ownership and draw in one main-thread turn.
        var capture: Bitmap? = null
        await("keyboard under the expected editor for $name") {
            capture = onMain {
                if (!screen.hasWindowFocus() || screen.currentFocus !== expectedField) return@onMain null
                val content = activePanel() ?: activeView(R.id.smartApproval) ?: return@onMain null
                val keyboard = content.parent as? SuzakuKeyboardDock ?: return@onMain null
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
    fun aDetachedAssistantBackspaceCannotDisarmTheEditorsPress() {
        type("hi")
        expect(screen.first, "hi", 0)
        click("toolAssistant")
        expectChat(captions.getString(R.string.assistant_compose))
        val stale = onMain { softButton("Backspace") }
        click("toolAssistant")
        await("assistant closed") { imeView("assistantPanel") == null }
        onMain {
            val current = softButton("Backspace")
            check(current !== stale && !stale.isAttachedToWindow)
            current.touch(MotionEvent.ACTION_DOWN)
            try {
                // Replay a queued event from the previous view, then release
                // the real key in the same turn, before auto-repeat can run.
                stale.touch(MotionEvent.ACTION_DOWN)
                stale.touch(MotionEvent.ACTION_CANCEL)
                check(current.isPressed && !stale.isPressed) {
                    "Detached Backspace interrupted the active key"
                }
                current.touch(MotionEvent.ACTION_UP)
            } finally {
                current.touch(MotionEvent.ACTION_CANCEL)
            }
        }
        expect(screen.first, "h", 0)
        expect(screen.second, "")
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
            check(status.text == captions.getString(R.string.handwrite_status_idle))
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
        val landscape = landscapeFrom(full)
        click("toolMore")
        expectUnclipped(R.id.toolSettings)
        click("toolMore")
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
        onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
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
        awaitPanel("compact right-hand keyboard after rotation") {
            it.left > full.left && it.right > full.right && landscape(it) && onMain {
                // Geometry alone says nothing about ownership of the composing
                // span. Send the detached gestures in the same turn as checking
                // that span, before inspecting or waiting for any page number.
                val text = screen.first.text
                if (BaseInputConnection.getComposingSpanStart(text) != 0 ||
                    BaseInputConnection.getComposingSpanEnd(text) != 2
                ) return@onMain false
                val pageBeforeDetachedInput = SuzakuNativeBridge.nativeRenderPage()[2]
                check(!oldPress.isPressed && !oldPress.isAttachedToWindow)
                oldPress.touch(MotionEvent.ACTION_UP)
                // Both requests would be legal on page two of the new dock.
                // Neither detached control owns the new presentation.
                check(!oldPrevious.isAttachedToWindow)
                check(oldPrevious.performClick())
                oldSwipe(-1)
                val pageAfterDetachedInput = SuzakuNativeBridge.nativeRenderPage()[2]
                check(pageBeforeDetachedInput == "1" && pageAfterDetachedInput == "1") {
                    "Rotation page before/after stale input $pageBeforeDetachedInput/$pageAfterDetachedInput, " +
                        rotationStatus?.invoke()
                }
                check(ownedPanel().findViewById<View>(R.id.auxiliaryDrawers) == null)
                true
            }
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
        expect(screen.second, "w", 0)
        expect(screen.first, "hello world teh hello ")
        click("candidateStrip", "with")
        expect(screen.second, "with")
        expect(screen.first, "hello world teh hello ")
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
        captureKeyboard("candidate-touch")
        onMain {
            val numbers = softButton("Show numbers") as TextView
            val space = numbers.width - numbers.layout.getLineWidth(0)
            // The key cap is inset by 3 dp in total. Allow the same amount
            // again for the label, even at the narrowest supported size.
            check(numbers.lineCount == 1 && numbers.layout.getLineEnd(0) == numbers.length() &&
                numbers.layout.getEllipsisCount(0) == 0 &&
                space >= (6 * numbers.resources.displayMetrics.density).toInt()) {
                "Numbers label leaves $space px in a ${numbers.width} px target"
            }
        }
        val time = SystemClock.uptimeMillis()
        fun touch(action: Int) = onMain {
            val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
            val scroll = strip.parent as SuzakuCandidateScrollView
            val chip = strip.getChildAt(2) as TextView
            val x = chip.left + chip.width / 2f - scroll.scrollX
            if (action == MotionEvent.ACTION_DOWN) checkShortChoicesFit(strip)
            check(x > 0 && x < scroll.width) {
                "Second candidate x=$x, bounds=${chip.left}..${chip.right}, " +
                    "viewport=${scroll.width}, offset=${scroll.scrollX}"
            }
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
                changeKeyboard(KeyboardChange.Theme(skin))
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
        changeKeyboard(KeyboardChange.Theme(SuzakuSkin.QINGLONG))
        expectSkin(SuzakuSkin.QINGLONG)
        changeKeyboard(KeyboardChange.DayNight(SuzakuSkin.BAIHU, SuzakuSkin.XUANWU))
        val auto = SuzakuAppearance(true, SuzakuSkin.QINGLONG, SuzakuSkin.BAIHU, SuzakuSkin.XUANWU)
        check(SuzakuImeSettingsStore(context).appearance == auto)
        expectSkin(auto.resolve(context.resources.configuration.uiMode))
        changeKeyboard(KeyboardChange.Theme(preferences.appearance.manual))
        expectSkin(SuzakuSkin.QINGLONG)
        check(preferences.appearance == auto.copy(followSystem = false))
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
        changeKeyboard(KeyboardChange.DayNight(SuzakuSkin.BAIHU, SuzakuSkin.XUANWU))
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

    private fun withSmartModel(
        reply: (String, String) -> Array<String>,
        observe: (String, String, String, Boolean) -> Unit = { _, _, _, _ -> },
        test: () -> Unit,
    ) {
        val app = context.applicationContext as ImePreviewApplication
        val store = ModelCredentialStore(app)
        check(store.entry() == null)
        val local = SmartRequests.localSelected(app)
        onMain { SmartRequests.selectLocal(app, false) }
        app.sample = { language, spelling, before, full ->
            observe(language, spelling, before, full)
            reply(language, spelling)
        }
        try {
            store.save(ImePreviewApplication.PREVIEW_ENDPOINT, "disposable-fixture".toByteArray(), null)
            AssistantAccess.smart(app).enable(checkNotNull(store.entry()), "fixture", "chat-completions", null)
            await("explicitly authorized smart completion bar") { imeView("smartAction") != null }
            check(imeView("candidateStrip") == null)
            test()
        } finally {
            app.sample = null
            val entry = store.entry()
            if (entry?.endpoint == ImePreviewApplication.PREVIEW_ENDPOINT) store.clear(entry)
            onMain { SmartRequests.selectLocal(app, local) }
        }
    }

    private fun expectWriting(value: String) = await("workspace preview of length ${value.length}") {
        onMain { activeView(R.id.writingText)?.let { (it as TextView).text.toString() == value } == true }
    }

    private fun expectShortDraftFits() {
        bounds(R.id.writingText)
        onMain {
            val reader = ownedPanel().findViewById<ScrollView>(R.id.writingScroll)
            val body = reader.getChildAt(0) as TextView
            check(body.lineCount == 1 && reader.scrollY == 0 &&
                !reader.canScrollVertically(1) && !reader.canScrollVertically(-1)) {
                "One-line preview has ${body.lineCount} lines, content=${body.height}, " +
                    "viewport=${reader.height}, offset=${reader.scrollY}"
            }
        }
    }

    @Test
    fun everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor() {
        // Exercise real controls. Optional tools may already be unfolded on
        // a wider dock. Never record audio, request a grant or send text.
        fun route(target: String, gestures: Int, vararg actions: String) {
            check(actions.size <= gestures) { "Too many gestures to $target" }
            actions.forEach { click(it) }
            await("reach $target with at most $gestures gestures") { imeView(target) != null }
            expect(screen.first, "hi", 0)
        }
        type("hi")
        route("assistantMic", 1, "toolAssistant")
        route("assistantChoices", 1, "assistantCommands")
        route("assistantCommandHelp", 0)
        click("toolAssistant")
        route("writingInsert", 1, "composePreview")
        route("writingClear", 1, "writingExpand")
        route("keyboardRows", 1, "writingExpand")
        route("toolAssistant", 1, "writingShort")
        for ((tool, visible) in listOf(
            "toolVoice" to "voiceDrawer", "toolHandwrite" to "handwriteCanvas",
            "toolStickers" to "stickerGrid",
        )) {
            val path = if (imeView(tool) != null) arrayOf(tool) else arrayOf("toolMore", tool)
            route(visible, 2, *path)
            if (tool == "toolStickers") route("stickerGrid", 1, "stickerEmoji")
            route("keyboardRows", 1, "toolKeyboard")
        }
        val gear = if (imeView("toolSettings") != null) emptyArray() else arrayOf("toolMore")
        route("toolSettings", 1, *gear)
        check(imeView("toolSettings")?.isClickable == true)
        check(imeView("toolPanel")?.isClickable == true)
        expect(screen.first, "hi", 0)
    }

    @Test
    fun writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping() {
        chooseLanguage("languageChinese")
        type("ni")
        expect(screen.first, "ni", 0)
        click("composePreview")
        expectWriting("ni")
        check(imeView("toolAssistant") == null && imeView("toolMore") == null)
        type("hao")
        click("candidateStrip", "你好")
        expectWriting("你好")
        expect(screen.first, "ni", 0)
        chooseLanguage("languageEnglish")
        expectLanguage("EN")
        type("abc")
        expectWriting("你好abc")
        click("writingUndo")
        expectWriting("你好")
        click("writingExpand")
        await("expanded draft") { imeView("keyboardRows") == null }
        click("writingExpand")
        await("typing again") { imeView("keyboardRows") != null }
        click("writingShort")
        expect(screen.first, "ni", 0)
        expectLanguage("中")
        check(imeView("writingWorkspace") == null)
        click("composePreview")
        expectLanguage("EN")
        expectWriting("你好")
        click("writingExpand")
        click("writingClear")
        expectWriting("")
        click("writingUndo")
        expectWriting("你好")
        click("writingShort")
        expectLanguage("中")
        expect(screen.first, "ni", 0)
        check(imeView("writingWorkspace") == null)
        type("hao")
        click("candidateStrip", "你好")
        expect(screen.first, "你好")
    }

    @Test
    fun writingRunsOnlyOnTapAndAdoptsEachRoundLocallyUntilExplicitInsert() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            when (text) {
                "nihoa" -> arrayOf("ok", "你好", "你好吗")
                "你好" -> arrayOf("ok", "不应改写", "你好，很高兴认识你。")
                else -> error("Unexpected task")
            }
        }) {
            chooseLanguage("languageChinese")
            expectMode(R.string.keyboard_auto, R.string.tune_balanced)
            expectUnclipped(R.id.composePreview, R.id.smartText)
            captureKeyboard("quick-start")
            type("ni")
            expect(screen.first, "ni", 0)
            click("composePreview")
            expectWriting("ni")
            type("hoa")
            expectWriting("nihoa")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            expectUnclipped(R.id.writingShort, R.id.writingUndo, R.id.writingInsert, R.id.writingTitle)
            SystemClock.sleep(850)
            check(calls.isEmpty())
            expect(screen.first, "ni", 0)
            fun adopt(value: String, review: Boolean) {
                click("smartAction")
                await("suggested text in the smart rail") {
                    imeView("smartAction")?.contentDescription?.contains(value) == true
                }
                click("smartAction")
                if (review) {
                    await("the writing wheel") { imeView("fanPreview")?.text?.toString() == value }
                    click("fanApply")
                } else check(imeView("fanArc") == null)
                expectWriting(value)
                expect(screen.first, "ni", 0)
            }
            val keys = bounds(R.id.keyboardRows)
            adopt("你好", review = false)
            check(bounds(R.id.keyboardRows) == keys)
            captureKeyboard("writing-first")
            expectShortDraftFits()
            adopt("你好，很高兴认识你。", review = true)
            captureKeyboard("writing-adopted")
            click("writingShort")
            expect(screen.first, "ni", 0)
            click("composePreview")
            expectWriting("你好，很高兴认识你。")
            check(calls.toList() == listOf("zh/nihoa", "zh/你好"))
            click("writingUndo")
            expectWriting("你好")
            expect(screen.first, "ni", 0)
            click("writingInsert")
            expect(screen.first, "你好")
            await("quick typing restored") { imeView("writingWorkspace") == null && imeView("toolAssistant") != null }
            expectMode(R.string.keyboard_auto, R.string.tune_balanced)
            check(calls.size == 2)
        }
    }

    @Test
    fun writingSwitchRestoresBothRankedListsWithoutAnotherRequest() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ _, text ->
            calls.add(text)
            arrayOf("ok", text + " together", text + " tonight")
        }) {
            type("we can")
            expect(screen.first, "we can", 0)
            fun ready(prefix: String) = await("retained $prefix choices") {
                imeView("smartAction")?.contentDescription?.contains(prefix + " together") == true
            }
            ready("we can")
            click("composePreview")
            type(" go")
            expectWriting("we can go")
            click("smartAction")
            ready("we can go")
            click("writingShort")
            expect(screen.first, "we can", 0)
            ready("we can")
            click("composePreview")
            ready("we can go")
            click("smartAction")
            click("fanApply")
            expectWriting("we can go together")
            click("writingShort")
            ready("we can")
            focus(screen.second, R.string.smart_idle)
            click("composePreview")
            expectWriting("")
            check(calls.toList() == listOf("we can", "we can go"))
        }
    }

    @Test
    fun writingLimitKeepsEveryAdoptedRoundAndExplainsOversizedSuggestions() {
        val start = "明天的读书会，欢迎大家带上自己喜欢的书。".repeat(5).take(95)
        val more = "我们会一起分享最喜欢的一段，再聊聊各自的感受。".repeat(8).take(160)
        val almost = start + more.repeat(25)
        check(almost.length == 4095)
        val calls = java.util.concurrent.atomic.AtomicInteger()
        withSmartModel({ _, spelling ->
            when (calls.incrementAndGet()) {
                1 -> arrayOf("ok", start)
                in 2..26 -> arrayOf("ok", spelling + more)
                27 -> arrayOf("ok", spelling + "到时见。")
                28 -> arrayOf("ok", spelling + "到时见。", spelling + "好")
                else -> error("Unexpected request at the draft limit")
            }
        }) {
            chooseLanguage("languageChinese")
            click("composePreview")
            type("mingtian")
            val keys = bounds(R.id.keyboardRows)
            click("smartAction")
            await("first writing choice") { imeView("smartAction")?.contentDescription?.contains("读书会") == true }
            click("smartAction")
            fun expectRound(text: String) = await("continuation of length ${text.length}") {
                onMain { (activeView(R.id.fanPreview) as? TextView)?.text?.toString() == text }
            }
            expectRound(start)
            repeat(25) {
                click("fanContinue")
                expectRound(start + more.repeat(it + 1))
            }
            click("fanApply")
            fun room(left: Int) {
                val title = captions.getString(R.string.writing_title) + "\n" +
                    captions.getQuantityString(R.plurals.writing_room, left, left)
                await("remaining capacity $left") { imeView("writingTitle")?.text?.toString() == title }
                expectUnclipped(R.id.writingTitle)
                check(bounds(R.id.keyboardRows) == keys)
                expect(screen.first, "")
            }
            expectWriting(almost)
            room(1)
            click("smartAction")
            await("accurate capacity feedback") {
                imeView("smartAction")?.contentDescription?.toString() == captions.getString(R.string.writing_no_room)
            }
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            expectUnclipped(R.id.smartText)
            captureKeyboard("writing-room")
            click("smartAction")
            await("only the fitting suggestion") { imeView("smartAction")?.contentDescription?.contains("好") == true }
            click("smartAction")
            expectRound(almost.takeLast(256) + "好")
            click("fanApply")
            val complete = almost + "好"
            expectWriting(complete)
            room(0)
            type("x")
            expectWriting(complete)
            key("Backspace")
            expectWriting(almost)
            room(1)
            click("writingUndo")
            expectWriting(complete)
            room(0)
            click("writingInsert")
            expect(screen.first, complete)
            check(calls.get() == 28)
        }
    }

    @Test
    fun writingSharesOnlyTheHighlightedPartAndTheChosenBranch() {
        val host = "outside the workspace "
        onMain {
            screen.first.setText(host)
            screen.first.setSelection(host.length)
        }
        val first = "明天的读书会，我们先用半小时交流最近读过的书。每个人可以挑一段喜欢的文字，" +
            "讲讲为什么想把它分享给大家。没有提前准备也没关系，带着一个问题来听就好。" +
            "不用做幻灯片，也不用带电脑，现场会有纸笔和一些空白书签。" +
            "如果时间充裕，我们就一起选下个月的书。请在周五前把书名发给我，我会把书单放进活动通知里。"
        val paragraph = first + "这次场地换到了图书馆二楼的小会议室，走楼梯上去，看到蓝色的指示牌再向左转。" +
            "一楼服务台可以借到临时通行证。大家尽量提前十分钟到，留点时间找位置、倒杯水。" +
            "结束以后想留下来聊的朋友，可以去旁边的咖啡馆。需要线上参加的同学，我会单独发会议链接。" +
            "最后，请大家再确认一下活动开始的"
        check(first.length <= 160 && paragraph.length - first.length <= 160 && paragraph.length > 256)
        val calls = java.util.concurrent.ConcurrentLinkedQueue<Triple<String, String, Boolean>>()
        withSmartModel({ language, spelling ->
            check(language == "zh")
            when (spelling) {
                "mingtian" -> arrayOf("ok", first)
                first -> arrayOf("ok", paragraph)
                "shijian" -> arrayOf("ok", "时间", "事件")
                "时间" -> arrayOf("ok", "时间。我们明天见！")
                else -> error("Unexpected writing suffix")
            }
        }, { _, spelling, before, full -> calls.add(Triple(spelling, before, full)) }) {
            chooseLanguage("languageChinese")
            click("composePreview")
            type("mingtian")
            click("smartAction")
            await("first writing choice") { imeView("smartAction")?.contentDescription?.contains("读书会") == true }
            click("smartAction")
            await("first paragraph") { imeView("fanPreview")?.text?.toString() == first }
            click("fanContinue")
            await("a longer paragraph") { imeView("fanPreview")?.text?.toString() == paragraph }
            click("fanApply")
            expectWriting(paragraph)
            type("shijian")
            val composed = paragraph + "shijian"
            expectWriting(composed)
            val keyboard = bounds(R.id.imePanel)
            click("writingExpand")
            fun selected(id: String, start: Int) {
                await("visible excerpt in the draft") {
                    imeView(id)?.isSelected == true && onMain {
                        val value = (activeView(R.id.writingText) as? TextView)?.text as? Spanned ?: return@onMain false
                        val color = value.getSpans(0, value.length, android.text.style.BackgroundColorSpan::class.java)
                            .singleOrNull() ?: return@onMain false
                        value.getSpanStart(color) == start && value.getSpanEnd(color) == value.length
                    }
                }
                expectUnclipped(R.id.writingRecent, R.id.writingWhole, R.id.writingShort,
                    R.id.writingUndo, R.id.writingClear, R.id.writingInsert)
                val expanded = bounds(R.id.imePanel)
                check(expanded == keyboard) { "Draft reader moved the keyboard from $keyboard to $expanded" }
            }
            selected("writingRecent", composed.length - 256)
            onMain {
                val reader = ownedPanel().findViewById<ScrollView>(R.id.writingScroll)
                check(reader.scrollY > 0)
                reader.scrollTo(0, 0)
            }
            instrumentation.waitForIdleSync()
            captureKeyboard("writing-recent")
            check(calls.size == 2)
            click("smartAction")
            await("recent preview") { imeView("smartAction")?.contentDescription?.contains("时间") == true }
            check(calls.last() == Triple("shijian", paragraph.takeLast(249), false))
            click("writingWhole")
            selected("writingWhole", 0)
            check(onMain { ownedPanel().findViewById<ScrollView>(R.id.writingScroll).scrollY == 0 })
            captureKeyboard("writing-whole")
            check(calls.size == 3)
            click("smartAction")
            await("full preview") { imeView("smartAction")?.contentDescription?.contains("时间") == true }
            check(calls.last() == Triple("shijian", paragraph, true))
            holdChoice("smartAction")
            await("full-context branch") { imeView("fanPreview")?.text?.toString() == "时间" }
            await("review includes full draft scope") {
                imeView("fanContinue")?.contentDescription?.toString() == captions.getString(R.string.round_reason_full, 2)
            }
            click("fanContinue")
            await("accepted branch in context") { imeView("fanPreview")?.text?.toString() == "时间。我们明天见！" }
            click("fanApply")
            check(calls.last() == Triple("时间", paragraph, true))
            check(calls.size == 5 && calls.none { it.first.contains(host) || it.second.contains(host) })
            expectWriting(paragraph + "时间。我们明天见！")
            expect(screen.first, host)
            focus(screen.second, R.string.smart_idle)
            click("composePreview")
            type("ni")
            click("writingExpand")
            selected("writingRecent", 0)
            check(calls.size == 5)
        }
    }

    @Test
    fun changingScopeRetiresTheOldRequestAndNeverCarriesConsentAcrossGrants() {
        val pending = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val returned = java.util.concurrent.CountDownLatch(1)
        val scopes = java.util.concurrent.ConcurrentLinkedQueue<Boolean>()
        withSmartModel({ _, text ->
            if (scopes.size == 1) {
                pending.countDown()
                release.await(4, TimeUnit.SECONDS)
                returned.countDown()
            }
            arrayOf("ok", "$text later")
        }, { _, _, _, full -> scopes.add(full) }) {
            try {
                click("composePreview")
                type("we can")
                expectWriting("we can")
                click("writingExpand")
                click("writingWhole")
                click("smartAction")
                check(pending.await(3, TimeUnit.SECONDS))
                click("writingRecent")
                release.countDown()
                check(returned.await(3, TimeUnit.SECONDS))
                await("recent excerpt after stale answer") {
                    imeView("smartAction")?.contentDescription?.toString() == captions.getQuantityString(R.plurals.writing_continue, 6, 6)
                }
                check(scopes.toList() == listOf(true))
                click("writingWhole")
                val app = context.applicationContext as ImePreviewApplication
                val entry = checkNotNull(ModelCredentialStore(app).entry())
                val access = AssistantAccess.smart(app)
                access.enable(entry, "second-fixture", "chat-completions", checkNotNull(access.read()))
                await("previous consent has expired") {
                    imeView("writingRecent")?.isSelected == true && imeView("writingWhole")?.isSelected == false &&
                        imeView("smartAction")?.contentDescription?.toString() == captions.getQuantityString(R.plurals.writing_continue, 6, 6)
                }
                expectWriting("we can")
                check(scopes.toList() == listOf(true))
                click("smartAction")
                await("explicit request in the new scope") {
                    imeView("smartAction")?.contentDescription?.contains("we can later") == true
                }
                check(scopes.toList() == listOf(true, false))
                expect(screen.first, "")
            } finally {
                release.countDown()
            }
        }
    }

    @Test
    fun returningToAnUneditedDraftKeepsItsSeparatePaidPreview() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ _, text ->
            calls.add(text)
            arrayOf("ok", text + if (calls.size == 1) " later" else " next week")
        }) {
            type("we can")
            expect(screen.first, "we can", 0)
            fun ready(ending: String) = await("an answer for the correct surface") {
                imeView("smartAction")?.contentDescription?.contains("we can $ending") == true
            }
            ready("later")
            click("composePreview")
            expectWriting("we can")
            click("smartAction")
            ready("next week")
            click("writingShort")
            ready("later")
            click("composePreview")
            ready("next week")
            check(calls.toList() == listOf("we can", "we can"))
            expect(screen.first, "we can", 0)
        }
    }

    @Test
    fun writingSurvivesRotationOnlyInItsOwnEditorWithNoImplicitRequest() {
        // Compact landscape folds the smart row and the writing actions.
        // Compare with the ordinary two-row dock, including on minimum keys.
        val quick = bounds(R.id.imePanel)
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ _, text -> calls.add(text); arrayOf("ok", text + " later") }) {
            click("composePreview")
            expectWriting("")
            expectShortDraftFits()
            type("meet here")
            expectWriting("meet here")
            val initial = bounds(R.id.imePanel)
            val landscape = landscapeFrom(quick)
            val old = onMain {
                val previous = ownedPanel().findViewById<View>(R.id.writingInsert)
                screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
                previous
            }
            awaitPanel("landscape writing keyboard") {
                !old.isAttachedToWindow && it.height() < initial.height() && landscape(it)
            }
            // The accessibility window follows the dock's first layout. Require
            // both the new view and its visible navigation controls, as in portrait.
            bounds(R.id.writingWorkspace)
            expectWriting("meet here")
            expectUnclipped(R.id.writingShort, R.id.writingUndo, R.id.writingInsert, R.id.writingTitle)
            onMain { old.performClick() }
            expect(screen.first, "")
            captureKeyboard("writing-landscape")
            expectShortDraftFits()
            val compact = bounds(R.id.imePanel)
            val row = bounds(R.id.writingPreview)
            check(row.right <= bounds(R.id.writingActions).left)
            click("writingExpand")
            expectUnclipped(R.id.writingRecent, R.id.writingWhole, R.id.writingClear, R.id.writingInsert)
            check(bounds(R.id.imePanel) == compact && bounds(R.id.writingPreview).height() > row.height())
            check(imeView("keyboardRows") == null)
            captureKeyboard("writing-landscape-expanded")
            click("writingExpand")
            bounds(R.id.keyboardRows)
            check(bounds(R.id.imePanel) == compact && bounds(R.id.writingPreview) == row)
            check(calls.isEmpty())
            type(" soon")
            expectWriting("meet here soon")
            click("smartAction")
            await("one explicit call after rotation") {
                imeView("smartAction")?.contentDescription?.contains("meet here soon later") == true
            }
            click("smartAction")
            await("landscape review") { imeView("fanPreview")?.text?.toString() == "meet here soon later" }
            check(imeView("keyboardRows") == null)
            click("fanApply")
            expectWriting("meet here soon later")
            expect(screen.first, "")
            click("writingUndo")
            expectWriting("meet here soon")
            onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
            awaitPanel("return to writing in portrait") {
                it.width() == initial.width() && screen.resources.configuration.orientation == Configuration.ORIENTATION_PORTRAIT
            }
            bounds(R.id.writingWorkspace)
            expectWriting("meet here soon")
            check(calls.toList() == listOf("meet here soon"))
            focus(screen.second, R.string.smart_idle)
            check(imeView("writingWorkspace") == null)
            expect(screen.first, "")
            expect(screen.second, "")
        }
    }

    @Test
    fun waitingWorkspaceCannotSendOrInsertIntoTheNextEditor() {
        val received = java.util.concurrent.CountDownLatch(1)
        val release = java.util.concurrent.CountDownLatch(1)
        val returned = java.util.concurrent.CountDownLatch(1)
        withSmartModel({ _, text ->
            received.countDown()
            release.await(3, TimeUnit.SECONDS)
            returned.countDown()
            arrayOf("ok", text + " tomorrow")
        }) {
            try {
                click("composePreview")
                type("see you")
                expectWriting("see you")
                val old = onMain { ownedPanel().findViewById<View>(R.id.writingInsert) }
                click("smartAction")
                check(received.await(2, TimeUnit.SECONDS))
                type(" soon")
                expectWriting("see you soon")
                expect(screen.first, "")
                focus(screen.second, R.string.smart_idle)
                release.countDown()
                check(returned.await(3, TimeUnit.SECONDS))
                onMain { old.performClick() }
                await("new editor with a clean keyboard") {
                    imeView("writingWorkspace") == null && imeView("fanArc") == null &&
                        imeView("smartAction")?.contentDescription?.contains("tomorrow") != true
                }
                expect(screen.first, "")
                expect(screen.second, "")
                focus(screen.password, R.string.candidate_secure_input)
                check(imeView("composePreview")?.isClickable == false && imeView("writingWorkspace") == null)
            } finally {
                release.countDown()
            }
        }
    }

    @Test
    fun wheelContinuesTheChosenBranchAndBackRestoresSelectionWithoutWritingOrResending() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        val release = java.util.concurrent.CountDownLatch(1)
        val selected = "明天下午有空吗？"
        val next = selected + "想一起去散步吗？"
        val finalText = next + "路上还能买杯热可可。"
        val late = next + "还有时间的话去书店吧。"
        withSmartModel({ language, text ->
            check(language == "zh")
            calls.add(text)
            when (text) {
                "mingtianxiawu" -> arrayOf("ok", "明天下午我想去散步。", selected, "明天下午一起吗？")
                selected -> arrayOf("ok", selected + "想去喝咖啡吗？", next, selected + "要不要一起看电影？")
                next -> arrayOf("ok", finalText, late)
                late -> {
                    release.await(2, TimeUnit.SECONDS)
                    arrayOf("ok", late + "这是迟到的回复。")
                }
                else -> error("unexpected continuation")
            }
        }) {
            try {
                chooseLanguage("languageChinese")
                val keys = bounds(R.id.keyboardRows)
                type("mingtianxiawu")
                await("first smart wheel") { imeView("smartAction")?.contentDescription?.contains("散步") == true }
                click("smartAction")
                scrub(0, 1, rail = true)
                await("selected first round") { imeView("fanPreview")?.text?.toString() == selected }
                val obsolete = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
                click("fanContinue")
                await("second round") { imeView("fanPrevious") != null &&
                    imeView("fanPreview")?.text?.contains("咖啡") == true }
                onMain { obsolete.performClick() }
                expect(screen.first, "mingtianxiawu", 0)
                scrub(0, 1, rail = true)
                check(imeView("fanPreview")?.text?.toString() == next)
                if (onMain { ownedPanel().findViewById<View>(R.id.smartText).isShown }) {
                    expectUnclipped(R.id.smartText)
                }
                captureKeyboard("smart-second")
                click("fanContinue")
                await("third round") { imeView("fanPreview")?.text?.toString() == finalText }
                check(bounds(R.id.keyboardRows) == keys)
                captureKeyboard("smart-third")
                click("fanPrevious")
                await("return to the chosen second sector") { imeView("fanPreview")?.text?.toString() == next }
                check(calls.toList() == listOf("mingtianxiawu", selected, next))
                click("fanContinue")
                await("third round after an explicit new request") { imeView("fanPreview")?.text?.toString() == finalText }
                scrub(0, 1, rail = true)
                click("fanContinue")
                await("waiting on the selected branch") { imeView("fanStop") != null && calls.last() == late }
                check(imeView("fanApply") == null)
                expect(screen.first, "mingtianxiawu", 0)
                click("fanStop")
                release.countDown()
                await("stop preserves the selected text") { imeView("fanPreview")?.text?.toString() == late }
                scrub(1, 0, rail = true)
                click("fanApply")
                expect(screen.first, finalText)
                check(imeView("fanPreview") == null)
                check(calls.toList() == listOf("mingtianxiawu", selected, next, next, late))
            } finally {
                release.countDown()
            }
        }
    }

    @Test
    fun singleLongContinuationHighlightsTheNewTextAndKeepsEarlierParagraphsLocal() {
        val prefix = "明天下午有空吗？🎄" + "我想给你讲讲那天的故事。".repeat(24)
        val ending = "如果不方便，改天也可以。"
        val next = prefix + ending
        val tail = prefix.takeLast(256)
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            check(language == "zh")
            calls.add(text)
            when (text) {
                "mingtianxiawu" -> arrayOf("ok", prefix)
                tail -> arrayOf("ok", tail + ending)
                else -> error("unexpected context")
            }
        }) {
            chooseLanguage("languageChinese")
            type("mingtianxiawu")
            await("one long option") { imeView("smartAction")?.contentDescription?.contains("故事") == true }
            click("smartAction")
            await("first line of original") { onMain {
                val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
                view.text.toString() == prefix && (view.parent as ScrollView).scrollY == 0
            } }
            click("fanContinue")
            await("show the new sentence, with the complete earlier text above it") { onMain {
                val view = activeView(R.id.fanPreview) as? TextView ?: return@onMain false
                val text = view.text as? Spanned ?: return@onMain false
                if (text.toString() != next || view.isLayoutRequested) return@onMain false
                val span = text.getSpans(prefix.length, text.length,
                    android.text.style.ForegroundColorSpan::class.java).singleOrNull() ?: return@onMain false
                val parent = view.parent as ScrollView
                val line = view.layout.getLineForOffset(prefix.length)
                text.getSpanStart(span) == prefix.length && parent.scrollY > 0 &&
                    view.layout.getLineTop(line) >= parent.scrollY &&
                    view.layout.getLineBottom(line) <= parent.scrollY + parent.height
            } }
            captureKeyboard("smart-tail")
            check(imeView("fanExpand") == null)
            expect(screen.first, "mingtianxiawu", 0)
            click("fanPrevious")
            await("original preserved") { imeView("fanPreview")?.text?.toString() == prefix }
            click("fanCancel")
            expect(screen.first, "mingtianxiawu", 0)
            check(calls.toList() == listOf("mingtianxiawu", tail))
        }
    }

    private fun expectMode(label: Int, level: Int? = null) {
        val expected = if (level == null) captions.getString(label)
            else captions.getString(label, captions.getString(level))
        await("effective keyboard mode $label") {
            imeView("toolPanel")?.contentDescription == captions.getString(
                R.string.keyboard_panel, expected.replace('\n', ' '),
            )
        }
        expectUnclipped(R.id.toolPanel)
    }

    /** A saved model suggestion without either task grant. Approval must come
     * from the actual keyboard control, never from this test fixture. */
    private fun withSavedTypingProfile(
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

    @Test
    fun visibleAiKeyEnablesTypingInPlaceWithoutSendingTheLocalSpelling() {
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

    @Test
    fun backDismissesOnlyTheOfferAndNewTypingAfterApprovalCanRunAutomatically() {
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

    @Test
    fun firstAiKeyWithOneSavedServiceProposesItsPresetWithoutAuthorizingChat() {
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

    @Test
    fun aNewModelOrMultipleServicesRequireAnExplicitSetupChoice() {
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

    @Test
    fun choosingTheFirstOfSeveralServicesLeadsToTypingWithoutGrantingIt() {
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

    @Test
    fun customServiceWithoutAModelGoesStraightToTheModelPage() {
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

    @Test
    fun firstAiActivationStaysManualForATapOnlyProfile() {
        withSavedTypingProfile(automatic = false) { _, calls ->
            click("smartPause")
            await("manual permission copy") {
                imeView("smartApprovalMessage")?.text?.contains(captions.getString(R.string.smart_start_manual)) == true
            }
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

    @Test
    fun aStaleTypingReviewCannotAuthorizeAReplacementOrFollowTheEditor() {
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

    private fun awaitApproval(): View {
        bounds(R.id.smartApprovalConfirm)
        return onMain { checkNotNull(activeView(R.id.smartApprovalConfirm)) }
    }

    @Test
    fun aiKeyWithoutAServiceKeepsTheEditorUntilSetupIsRequested() {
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

    private fun followTypingSetup(test: (ModelCredentialActivity) -> Unit) {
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
                onMain { setup.finish() }
            }
        } finally {
            instrumentation.removeMonitor(monitor)
        }
    }

    @Test
    fun localModeOpensTheControlPanelDirectlyWithoutPassingTheDraft() {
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
                await("control panel in front") { onMain { home.hasWindowFocus() } }
                onMain {
                    check(home.intent.data == null && home.intent.extras == null)
                    check(screen.first.text.toString() == "hello")
                }
            } finally {
                onMain { home.finish() }
            }
        } finally {
            instrumentation.removeMonitor(monitor)
        }
    }

    @Test
    fun typingGearOpensOnlyTheAppTypingTabAndReadsItBackOnReturn() {
        val original = bounds(R.id.imePanel)
        type("hi")
        expect(screen.first, "hi", 0)
        if (imeView("toolSettings") == null) click("toolMore")
        val monitor = instrumentation.addMonitor(SuzakuPanelActivity::class.java.name, null, false)
        try {
            click("toolSettings")
            val home = instrumentation.waitForMonitorWithTimeout(monitor, 10_000) as SuzakuPanelActivity
            try {
                await("launcher typing page") {
                    onMain { home.hasWindowFocus() && home.findViewById<View>(R.id.typingScroll).isShown }
                }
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
        awaitPanel("right hand set in the launcher") { it.left > original.left && it.right == original.right }
        await("launcher number row and haptics") {
            onMain {
                val rows = activeView(R.id.keyboardRows) as? LinearLayout ?: return@onMain false
                rows.childCount == 5 && !softButton("1").isHapticFeedbackEnabled
            }
        }
        key("1")
        expect(screen.second, "1", 0)
        // Android can supply Next instead of Enter on the middle editor.
        val action = onMain {
            val rows = ownedPanel().findViewById<ViewGroup>(R.id.keyboardRows)
            val row = rows.getChildAt(rows.childCount - 1) as ViewGroup
            row.getChildAt(row.childCount - 1).contentDescription.toString()
        }
        check(action in listOf("Enter", "Next", "Done"))
        key(action)
        expect(screen.second, "1")
        check(onMain { screen.second.hasFocus() })
    }

    @Test
    fun smartChoicesUseTheRailWithoutMovingLocalKeysOrCommittingEarly() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            arrayOf("ok", "$text review the notes.", "$text confirm the agenda.", "$text check the schedule.")
        }) {
            expectMode(R.string.keyboard_auto, R.string.tune_balanced)
            val button = bounds(R.id.toolPanel)
            val keys = bounds(R.id.keyboardRows)
            type("we can")
            expect(screen.first, "we can", 0)
            await("first English continuation") {
                imeView("smartAction")?.contentDescription?.contains("we can review") == true
            }
            check(calls.last() == "en/we can")
            check(bounds(R.id.toolPanel) == button)
            check(bounds(R.id.keyboardRows) == keys)
            captureKeyboard("smart-ready")
            click("smartAction")
            await("three alternatives") { imeView("fanArc") != null }
            scrub(0, 1, rail = true)
            check(imeView("fanPreview")?.text?.toString() == "we can confirm the agenda.")
            expect(screen.first, "we can", 0)
            captureKeyboard("smart-review")
            click("fanApply")
            expect(screen.first, "we can confirm the agenda.")
            await("ordinary keyboard after acceptance") { imeView("fanArc") == null }
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            val before = calls.size
            type("later")
            SystemClock.sleep(900)
            check(calls.size == before)
            click("smartPause")
            key("s")
            SystemClock.sleep(850)
            check(calls.size == before)
            check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual))
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            key("Backspace")
            click("smartAction")
            await("manual request after resuming") { calls.size == before + 1 }
            check(calls.last() == "en/later")
        }
    }

    @Test
    fun rawPinyinAndMisspellingsReachTheModelWithoutARequiredLocalMatch() {
        val samples = linkedMapOf(
            "yuanzeshangbuxing" to "原则上不行",
            "lilunshangbuxing" to "理论上不行",
            "nihoa" to "你好",
            "mingtianxiauw" to "明天下午",
        )
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            samples[text]?.let { arrayOf("ok", it) } ?: arrayOf("empty")
        }) {
            chooseLanguage("languageChinese")
            var committed = ""
            for ((input, choice) in samples) {
                type(input)
                await("unmodified provider conversion") {
                    imeView("smartAction")?.contentDescription?.contains(choice) == true
                }
                check(calls.last() == "zh/$input")
                expect(screen.first, committed + input, committed.length)
                if (committed.isEmpty()) captureKeyboard("smart-reading")
                click("smartAction")
                check(imeView("fanPreview") == null)
                committed += choice
                expect(screen.first, committed)
            }
        }
    }

    @Test
    fun shortAlternativesKeepModelOrderAndOpenTheSelectedWheelSlot() {
        withSmartModel({ _, text ->
            if (text == "shijian") arrayOf("ok", "事件", "时间", "事件", "实践") else arrayOf("empty")
        }) {
            chooseLanguage("languageChinese")
            val keys = bounds(R.id.keyboardRows)
            type("shijian")
            await("three short suggestions") { imeView("smartThird") != null }
            expectUnclipped(R.id.smartText, R.id.smartSecond, R.id.smartThird)
            val ids = listOf(R.id.smartText, R.id.smartSecond, R.id.smartThird)
            val labels = onMain { ids.map { ownedPanel().findViewById<TextView>(it).text.toString() } }
            check(labels == listOf("事件", "时间", "实践"))
            check(ids.map(::bounds).zipWithNext().all { (a, b) -> a.right <= b.left })
            check(bounds(R.id.keyboardRows) == keys)
            captureKeyboard("smart-ranked")
            holdChoice("smartSecond")
            await("second choice preselected") { imeView("fanPreview")?.text?.toString() == "时间" }
            expect(screen.first, "shijian", 0)
            click("smartAction")
            await("choices restored") { imeView("smartThird") != null }
            holdChoice("smartThird")
            await("third choice preselected") { imeView("fanPreview")?.text?.toString() == "实践" }
            expect(screen.first, "shijian", 0)
            click("fanApply")
            expect(screen.first, "实践")
            check(imeView("smartThird") == null)
        }
    }

    @Test
    fun oneCandidateLaneKeepsBothThumbsInPlaceAcrossSourceChangesAndMixedReplies() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        val spelling = "lilunshangbuxing"
        val short = "理论上不行"
        val long = "理论上不行，但可以试试"
        withSmartModel({ _, text ->
            calls.add(text)
            if (text == spelling) arrayOf("ok", short, long, "理论上不行，实际也不太可行")
            else arrayOf("empty")
        }) {
            chooseLanguage("languageChinese")
            val ids = listOf(R.id.toolPanel, R.id.candidateArea, R.id.smartPause,
                R.id.inputLanguage, R.id.toolAssistant, R.id.keyboardRows)
            fun geometry() = onMain {
                ids.map { id ->
                    val view = ownedPanel().findViewById<View>(id)
                    val location = IntArray(2)
                    view.getLocationOnScreen(location)
                    Rect(location[0], location[1], location[0] + view.width, location[1] + view.height)
                }
            }
            val anchor = geometry()
            type(spelling)
            await("one conversion plus a review control") {
                imeView("smartAction")?.contentDescription?.contains(short) == true && imeView("smartCount") != null
            }
            check(imeView("smartSecond") == null && imeView("candidateStrip") == null)
            onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount == 0) }
            expectUnclipped(R.id.smartText, R.id.smartPause, R.id.smartCount)
            check(geometry() == anchor)
            captureKeyboard("smart-mixed")
            click("smartCount")
            await("full page in the original order") { imeView("fanPreview")?.text?.toString() == short }
            scrub(0, 1, rail = true)
            check(imeView("fanPreview")?.text?.toString() == long)
            click("fanCancel")
            expect(screen.first, spelling, 0)
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            check(SmartRequests.localSelected(context))
            check(imeView("smartAction") == null && imeView("candidateStrip") != null)
            onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount > 0) }
            expectUnclipped(R.id.smartPause)
            check(geometry() == anchor)
            captureKeyboard("smart-local")
            expect(screen.first, spelling, 0)
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            check(!SmartRequests.localSelected(context))
            check(imeView("candidateStrip") == null && imeView("smartCount") == null)
            onMain { check(ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip).childCount == 0) }
            check(geometry() == anchor)
            SystemClock.sleep(850)
            check(calls.toList() == listOf(spelling))
            click("smartAction")
            await("fresh mixed page") { imeView("smartCount") != null }
            click("smartAction")
            expect(screen.first, short)
            check(calls.toList() == listOf(spelling, spelling))
        }
    }

    // Also run in a 320 x 480 dp or narrower portrait window. A small
    // height alone must not put the entire toolbar next to the spelling.
    @Test
    fun compactPortraitKeepsTheToolsAndTheFirstLocalChoiceUsable() {
        withSmartModel({ _, _ -> error("local paging must not send") }) {
            chooseLanguage("languageChinese")
            click("smartPause")
            type("ni")
            expect(screen.first, "ni", 0)
            captureKeyboard("compact-paging")
            expectUnclipped(R.id.composePreview, R.id.smartPause, R.id.toolAssistant, R.id.candidateNext)
            fun checkFirst() {
                bounds(R.id.candidateStrip)
                onMain {
                    val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
                    val first = strip.getChildAt(0)
                    val viewport = strip.parent as View
                    check(first.left >= viewport.scrollX && first.right <= viewport.scrollX + viewport.width) {
                        "First local candidate ends at ${first.right}, viewport width ${viewport.width}"
                    }
                }
            }
            checkFirst()
            click("candidateNext")
            await("second local page") { imeView("candidatePage")?.text?.toString() == "2/2" }
            checkFirst()
            click("toolMore")
            bounds(R.id.toolBar)
            captureKeyboard("compact-tools")
            onMain {
                val tools = ownedPanel().findViewById<LinearLayout>(R.id.toolBar)
                for (index in 0 until tools.childCount) {
                    val button = tools.getChildAt(index)
                    if (button.visibility != View.VISIBLE) continue
                    val iconSpace = button.width - button.paddingLeft - button.paddingRight
                    check(iconSpace >= 16 * tools.resources.displayMetrics.density - 1) {
                        "Tool ${tools.resources.getResourceEntryName(button.id)} only has ${iconSpace}px"
                    }
                }
            }
            click("toolMore")
            click("candidatePrevious")
            await("first local page") { imeView("candidatePage")?.text?.toString() == "1/2" }
            expect(screen.first, "ni", 0)
        }
    }

    @Test
    fun localPagingHasRoomForTwoChoicesWithTheSourceSwitchInEitherHand() {
        val calls = java.util.concurrent.atomic.AtomicInteger()
        withSmartModel({ _, _ ->
            calls.incrementAndGet()
            arrayOf("empty")
        }) {
            val full = bounds(R.id.imePanel)
            chooseLanguage("languageChinese")
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            click("toolHand")
            awaitPanel("local source at the left thumb") { it.left == full.left && it.right < full.right }
            type("ni")
            fun page(number: Int) {
                expectPage(number)
                await("source switch on local page $number") { imeView("smartPause")?.isEnabled == true }
                expectUnclipped(R.id.smartPause, R.id.candidatePage)
            }
            page(1)
            click("candidateNext")
            page(2)
            captureKeyboard("local-switch-left")
            onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
            click("toolHand")
            awaitPanel("local source at the right thumb") { it.right == full.right && it.left > full.left }
            page(2)
            captureKeyboard("local-switch-right")
            onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
            click("candidatePrevious")
            page(1)
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            expect(screen.first, "ni", 0)
            check(imeView("candidatePage") == null && calls.get() == 0)
        }
    }

    @Test
    fun switchingToInitialsKeepsTheDraftAndDropsLateModelChoices() {
        // Accessibility can click a partially visible choice. Check the
        // actual order and viewport before tapping, without scrolling.
        fun expectReadings(first: String, second: String) {
            await("both readings visible in the first two slots") {
                onMain {
                    val strip = activeView(R.id.candidateStrip) as? LinearLayout ?: return@onMain false
                    listOf(first, second).withIndex().all { (index, label) ->
                        val chip = strip.getChildAt(index * 2) as? TextView ?: return@all false
                        chip.text.toString().substringAfter(' ') == label && unclipped(chip)
                    }
                }
            }
            onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
        }

        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        val release = java.util.concurrent.CountDownLatch(1)
        val returned = java.util.concurrent.CountDownLatch(1)
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            release.await(8, TimeUnit.SECONDS)
            returned.countDown()
            arrayOf("ok", "我也在赶")
        }) {
            try {
                chooseLanguage("languageChinese")
                type("wyzg")
                await("one dispatch to the test provider") { calls.isNotEmpty() }
                expect(screen.first, "wyzg", 0)
                val keys = bounds(R.id.keyboardRows)
                click("smartPause")
                expectMode(R.string.keyboard_pause)
                expect(screen.first, "wyzg", 0)
                check(imeView("smartAction") == null && bounds(R.id.keyboardRows) == keys)
                release.countDown()
                check(returned.await(3, TimeUnit.SECONDS))
                instrumentation.waitForIdleSync()
                await("both local readings after model retirement") {
                    val strip = imeView("candidateStrip") ?: return@await false
                    listOf("我要这个", "无欲则刚").all { text ->
                        strip.findAccessibilityNodeInfosByText(text).any { it.isVisibleToUser }
                    }
                }
                expectReadings("我要这个", "无欲则刚")
                captureKeyboard("local-initials")
                click("smartPause")
                expectMode(R.string.keyboard_tap, R.string.tune_balanced)
                SystemClock.sleep(1_050)
                expect(screen.first, "wyzg", 0)
                check(imeView("candidateStrip") == null && imeView("smartCount") == null)
                check(imeView("smartAction")?.contentDescription == captions.getString(R.string.smart_manual))
                click("smartPause")
                click("candidateStrip", "无欲则刚")
                expect(screen.first, "无欲则刚")
                type("mtzj")
                expect(screen.first, "无欲则刚mtzj", 4)
                expectReadings("明天再见", "明天再交")
                captureKeyboard("local-initials-next")
                click("candidateStrip", "明天再交")
                expect(screen.first, "无欲则刚明天再交")
                check(calls.toList() == listOf("zh/wyzg"))
            } finally {
                release.countDown()
            }
        }
    }

    @Test
    fun shortReadingsWaitForTheFinalLetterAndShareOneTapSelection() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            when (language to text) {
                "zh" to "ni" -> arrayOf("ok", "你")
                "ja" to "hai" -> arrayOf("ok", "はい")
                else -> arrayOf("empty")
            }
        }) {
            chooseLanguage("languageChinese")
            type("ni")
            expect(screen.first, "ni", 0)
            await("single short Chinese conversion") { imeView("smartAction")?.contentDescription?.contains("你") == true }
            click("smartAction")
            expect(screen.first, "你")
            chooseLanguage("languageJapanese")
            type("hai")
            await("single short Japanese conversion") { imeView("smartAction")?.contentDescription?.contains("はい") == true }
            key("Done")
            expect(screen.first, "你はい")
            check(calls.toList() == listOf("zh/ni", "ja/hai"))
        }
    }

    @Test
    fun enterChoosesOnlyTheFullyDisplayedFirstConversionAndNeverSends() {
        val actions = java.util.concurrent.atomic.AtomicInteger()
        onMain { screen.first.setOnEditorActionListener { _, _, _ -> actions.incrementAndGet(); true } }
        withSmartModel({ _, text ->
            when (text) {
                "nihao" -> arrayOf("ok", "你好", "你号", "你好啊")
                "mingtianxiawu" -> arrayOf("ok", "明天下午我们去公园散步吧。")
                else -> arrayOf("empty")
            }
        }) {
            chooseLanguage("languageChinese")
            type("nihao")
            await("displayed short conversion") { imeView("smartThird") != null }
            key("Done")
            expect(screen.first, "你好")
            type("nihao")
            await("new display of short options") { imeView("smartSecond") != null }
            click("smartSecond")
            expect(screen.first, "你好你号")
            type("mingtianxiawu")
            await("long review only") { imeView("smartCount") != null }
            key("Done")
            expect(screen.first, "你好你号mingtianxiawu")
            type("ni")
            key("Done")
            expect(screen.first, "你好你号mingtianxiawuni")
            check(actions.get() == 0 && imeView("fanArc") == null)
        }
    }

    @Test
    fun aRetiredEnterCannotAdoptAnAnswerThatArrivedAfterPress() {
        val release = java.util.concurrent.CountDownLatch(1)
        val received = java.util.concurrent.CountDownLatch(1)
        withSmartModel({ _, _ ->
            received.countDown()
            release.await(4, TimeUnit.SECONDS)
            arrayOf("ok", "你好", "你号")
        }) {
            chooseLanguage("languageChinese")
            val stale = onMain { softButton("Done") }
            click("toolAssistant")
            expectChat(captions.getString(R.string.assistant_compose))
            click("toolAssistant")
            await("assistant closed") { imeView("assistantPanel") == null }
            type("nihao")
            check(received.await(3, TimeUnit.SECONDS))
            val enter = onMain {
                val current = softButton("Done")
                check(current !== stale && !stale.isAttachedToWindow)
                check(!ownedPanel().findViewById<View>(R.id.smartSecond).isShown)
                current.touch(MotionEvent.ACTION_DOWN)
                current
            }
            release.countDown()
            await("answer after press") { imeView("smartSecond") != null }
            onMain {
                // Neither event may replace the live Enter's snapshot.
                stale.touch(MotionEvent.ACTION_DOWN)
                stale.touch(MotionEvent.ACTION_CANCEL)
                enter.touch(MotionEvent.ACTION_UP)
            }
            expect(screen.first, "nihao")
            expect(screen.second, "")
        }
    }

    @Test
    fun heldEnterCannotFollowIdenticalAnswersAcrossSourcesOrEditors() {
        val calls = java.util.concurrent.atomic.AtomicInteger()
        withSmartModel({ _, spelling ->
            if (spelling == "nihao") {
                calls.incrementAndGet()
                arrayOf("ok", "你好", "你号")
            } else arrayOf("empty")
        }) {
            fun displayed(round: Int) {
                await("the same visible conversion on round $round") {
                    calls.get() == round && onMain {
                        (activeView(R.id.smartBar) as? SmartCandidateRail)
                            ?.firstDirect()?.labels?.firstOrNull() == "你好"
                    }
                }
            }
            chooseLanguage("languageChinese")
            type("nihao")
            displayed(1)
            val switch = onMain { softButton("Done").apply { touch(MotionEvent.ACTION_DOWN) } }
            click("smartPause")
            expectMode(R.string.keyboard_pause)
            click("smartPause")
            expectMode(R.string.keyboard_tap, R.string.tune_balanced)
            click("smartAction")
            displayed(2)
            onMain { switch.touch(MotionEvent.ACTION_UP) }
            expect(screen.first, "nihao", 0)
            displayed(2)

            val move = onMain { softButton("Done").apply { touch(MotionEvent.ACTION_DOWN) } }
            focus(screen.second, R.string.smart_idle)
            type("nihao")
            displayed(3)
            onMain { move.touch(MotionEvent.ACTION_UP) }
            expect(screen.second, "nihao", 0)
            check(onMain { screen.first.text.toString() == "nihao" })
            displayed(3)
            click("smartAction")
            expect(screen.second, "你好")
            check(calls.get() == 3)
        }
    }

    @Test
    fun lateAnswerBetweenPressAndReleaseCannotBecomeATapOrAnEnterChoice() {
        val release = java.util.concurrent.CountDownLatch(1)
        val received = java.util.concurrent.CountDownLatch(1)
        withSmartModel({ _, _ ->
            received.countDown()
            release.await(4, TimeUnit.SECONDS)
            arrayOf("ok", "你好", "你号")
        }) {
            chooseLanguage("languageChinese")
            type("nihao")
            check(received.await(3, TimeUnit.SECONDS))
            val (enter, stop) = onMain {
                val enter = softButton("Done")
                val stop = ownedPanel().findViewById<View>(R.id.smartAction)
                enter.touch(MotionEvent.ACTION_DOWN)
                stop.touch(MotionEvent.ACTION_DOWN)
                enter to stop
            }
            release.countDown()
            await("new answer while both thumbs are down") { imeView("smartSecond") != null }
            onMain { stop.touch(MotionEvent.ACTION_UP) }
            instrumentation.waitForIdleSync()
            expect(screen.first, "nihao", 0)
            check(imeView("fanArc") == null && imeView("smartSecond") != null)
            onMain { enter.touch(MotionEvent.ACTION_UP) }
            expect(screen.first, "nihao")
            check(imeView("smartSecond") == null)
        }
    }

    @Test
    fun smartPinyinAndRomajiUseOnlyThisDraftAndReviewBeforeReplacingTheSpelling() {
        val calls = java.util.concurrent.ConcurrentLinkedQueue<String>()
        withSmartModel({ language, text ->
            calls.add("$language/$text")
            when (language to text) {
                "zh" to "mingtianxiawu" ->
                    arrayOf("ok", "明天下午我们在图书馆见吧。", "明天下午我们去公园散步吧。", "明天下午我们开个短会吧。")
                "ja" to "ashitaha" ->
                    arrayOf("ok", "明日は駅の前で会いましょう。", "明日は午後から出かけます。")
                else -> arrayOf("empty")
            }
        }) {
            chooseLanguage("languageChinese")
            type("mingtianxiawu")
            await("Chinese prediction beside local spelling") {
                imeView("smartAction")?.contentDescription?.contains("图书馆") == true
            }
            expect(screen.first, "mingtianxiawu", 0)
            check(imeView("smartSecond") == null && imeView("smartThird") == null)
            val keyboard = bounds(R.id.keyboardRows)
            captureKeyboard("smart-zh")
            demoPause(900)
            click("smartAction")
            await("three Chinese continuations") { imeView("fanArc") != null }
            slideThroughThreeChoices()
            await("magnified cue spans whole lines and the original preview is replaced") { onMain {
                val ring = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
                val cue = ring.getChildAt(1) as TextView
                cue.scaleX > 1.14f && cue.layout != null &&
                    (0 until cue.lineCount).any { cue.layout.getLineBottom(it) == cue.height } &&
                    ownedPanel().findViewById<TextView>(R.id.smartText).text == captions.getString(R.string.smart_slide)
            } }
            check(bounds(R.id.keyboardRows) == keyboard)
            expect(screen.first, "mingtianxiawu", 0)
            check(imeView("fanPreview")?.text?.toString() == "明天下午我们去公园散步吧。")
            captureKeyboard("smart-zh-review")
            click("fanApply")
            expect(screen.first, "明天下午我们去公园散步吧。")
            demoPause(1_300)

            chooseLanguage("languageJapanese")
            type("ashitaha")
            await("Japanese prediction excludes the earlier Chinese text") {
                imeView("smartAction")?.contentDescription?.contains("駅") == true
            }
            check(calls.last() == "ja/ashitaha" && calls.all { it.all { c -> c.code < 128 } })
            click("smartAction")
            await("Japanese smart review") { imeView("fanArc") != null }
            scrub(0, 1, rail = true)
            check(imeView("fanPreview")?.text?.toString() == "明日は午後から出かけます。")
            await("magnified Japanese continuation") { onMain {
                ownedPanel().findViewById<ViewGroup>(R.id.fanArc).getChildAt(1).scaleX > 1.14f
            } }
            captureKeyboard("smart-ja-review")
            click("fanCancel")
            expect(screen.first, "明天下午我们去公园散步吧。ashitaha", "明天下午我们去公园散步吧。".length)
            click("smartAction")
            await("reopened review") { imeView("fanArc") != null }
            val oldUse = onMain { ownedPanel().findViewById<View>(R.id.fanApply) }
            AssistantAccess.smart(context).disable()
            await("closed on revocation") { imeView("smartAction") == null && imeView("fanArc") == null }
            onMain { oldUse.performClick() }
            expect(screen.first, "明天下午我们去公园散步吧。ashitaha", "明天下午我们去公园散步吧。".length)
        }
    }

    // Let a viewer read key states during an optional screen recording.
    // The ordinary suite has no extra waits or relaxed timeouts.
    private fun demoPause(ms: Long) {
        if (InstrumentationRegistry.getArguments().getString("demo") == "1") SystemClock.sleep(ms)
    }

    /** One pointer follows the inner rail across both sector boundaries,
     * reverses and releases on the middle choice. No tap on a chip. */
    private fun slideThroughThreeChoices() {
        val arc = onMain { ownedPanel().findViewById<ViewGroup>(R.id.fanArc) }
        demoPause(700)
        val start = SystemClock.uptimeMillis()
        val order = mutableListOf<Int>()
        val positions = (0..32).toList() + (31 downTo 16).toList()
        positions.forEachIndexed { step, position ->
            onMain {
                val cx = arc.width / 2f
                val cy = arc.height - 3 * arc.resources.displayMetrics.density
                val top = arc.getChildAt(1)
                val radius = (cy - top.y - top.height / 2f) * 0.71f
                val angle = kotlin.math.PI * (0.5 + position / 16.0) / 3
                val action = when (step) {
                    0 -> MotionEvent.ACTION_DOWN
                    positions.lastIndex -> MotionEvent.ACTION_UP
                    else -> MotionEvent.ACTION_MOVE
                }
                val event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action,
                    cx - radius * kotlin.math.cos(angle).toFloat(), cy - radius * kotlin.math.sin(angle).toFloat(), 0)
                try {
                    check(arc.dispatchTouchEvent(event))
                } finally {
                    event.recycle()
                }
                val selected = (0..2).single { arc.getChildAt(it).isSelected }
                if (order.lastOrNull() != selected) order.add(selected)
            }
            demoPause(if (position == 32) 700 else 46)
        }
        check(order == listOf(0, 1, 2, 1))
        demoPause(950)
    }

    @Test
    fun aTypingGrantNeverOverridesPrivateOrConversionOnlyEditors() {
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

    @Test
    fun unusableRepliesRetainTheSpellingAndNeverTriggerAnotherCallOrLocalSelection() {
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

    @Test
    fun smartDeadlineKeepsLocalCandidatesAndNeverReplaysOrAppliesTheLateReply() {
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

    @Test
    fun slowSmartCallCannotFollowEditsOrMoveToANewField() {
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

    private fun scrub(from: Int, to: Int, cancel: Boolean = false, rail: Boolean = false) = onMain {
        val arc = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
        val time = SystemClock.uptimeMillis()
        fun touch(action: Int, index: Int) {
            val chip = arc.getChildAt(index)
            val x = chip.x + chip.width / 2f
            val y = chip.y + chip.height / 2f
            // Inside the sector's inner edge, outside the scrolling preview.
            val cx = arc.width / 2f
            val cy = arc.height - 3 * arc.resources.displayMetrics.density
            val scale = if (rail) 0.71f else 1f
            val event = MotionEvent.obtain(time, SystemClock.uptimeMillis(), action,
                cx + (x - cx) * scale, cy + (y - cy) * scale, 0)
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
        scrub(0, 1, cancel = true, rail = true)
        check(onMain { ownedPanel().findViewById<TextView>(R.id.fanPreview).text.toString() } == "明天下午可以安排。")
        scrub(0, 1, rail = true)
        await("selected sector enlarges after scrubbing the inner guide") { onMain {
            val arc = ownedPanel().findViewById<ViewGroup>(R.id.fanArc)
            arc.getChildAt(1).scaleX > 1.14f && arc.getChildAt(0).scaleX < 1.02f
        } }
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
        val landscape = landscapeFrom(initial)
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
            !previous.isAttachedToWindow && landscape(it)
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

    private fun openVoiceTool() {
        if (imeView("toolVoice") == null) click("toolMore")
        click("toolVoice")
        await("dictation drawer") { imeView("voicePrivacyHint") != null }
    }

    private fun expectDictationActions(label: Int) {
        expectUnclipped(R.id.voiceClearButton, R.id.voiceUseTranscriptButton, R.id.voiceListenButton)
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

    @Test
    fun homeShortcutsOpenOnlyTheRequestedToolAndNeverRecordTheLocalExercise() {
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
            onMain { home.finish() }
            app.speech = null
        }
    }

    @Test
    fun dictationNeedsOneMicTapAndAnExplicitUseForTheCurrentField() {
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

    @Test
    fun dictationPreservesTheSpellingAndInsertsTheExactWordsOnce() {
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

    @Test
    fun longDictationScrollsWithoutMovingTheActionsOrWritingEarly() {
        val app = context.applicationContext as ImePreviewApplication
        val sample = SyntheticSpeech()
        val words = "第一句，" + "今天是个好天气，我们一起出去走走吧。".repeat(20) + "最后一句。"
        try {
            app.speech = sample
            openVoiceTool()
            expectUnclipped(R.id.voicePrivacyHint, R.id.voiceListenButton, R.id.voiceClearButton)
            val stop = bounds(R.id.voiceListenButton)
            val cancel = bounds(R.id.voiceClearButton)
            onMain { sample.partial(words) }
            await("partial preview") { imeView("voiceTranscriptInput") != null }
            check(imeView("voiceUseTranscriptButton")?.isEnabled == false)
            check(bounds(R.id.voiceListenButton) == stop && bounds(R.id.voiceClearButton) == cancel)
            onMain { sample.finishWith(words) }
            expectDictationActions(R.string.voice_use_transcript)
            await("scrollable transcript") { onMain {
                val preview = activeView(R.id.voiceTranscriptInput) as? EditText ?: return@onMain false
                preview.text.toString() == words && (preview.canScrollVertically(-1) || preview.canScrollVertically(1))
            } }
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
            check(bounds(R.id.voiceListenButton) == stop && bounds(R.id.voiceClearButton) == cancel)
            expect(screen.first, "")
            click("voiceUseTranscriptButton")
            expect(screen.first, words)
        } finally {
            app.speech = null
        }
    }

    @Test
    fun movingTheCaretOrCancellingInvalidatesTheVoicePreview() {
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

    @Test
    fun voiceWithoutPermissionLinksToTheActualSetupAndNeverRequestsOnOpen() {
        check(!context.canUseMicrophone())
        openVoiceTool()
        expectUnclipped(R.id.voicePrivacyHint, R.id.voiceListenButton, R.id.voiceClearButton)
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
            onMain { launcher()?.finish() }
        }
    }

    @Test
    fun localPracticeAiShortcutChangesFieldsWithoutCopyingTextOrGrantingAccess() {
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
            onMain { home.finish() }
        }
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
            onMain { setup.finish() }
        }
    }

    @Test
    fun keyboardHomeChatKeepsOriginalDraftAndLanguageUntilExplicitApply() {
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

    private fun openStickers() {
        if (imeView("toolStickers") == null) click("toolMore")
        click("toolStickers")
        await("sticker picker") { imeView("stickerGrid") != null }
        expectUnclipped(R.id.stickerPack, R.id.stickerEmoji, R.id.stickerGrid)
    }

    @Test
    fun stickersUseExplicitReviewAndTemporaryPngAccessOnlyInReceivingEditors() {
        val field = onMain { screen.imageField() }
        focus(field, R.string.candidate_empty)
        openStickers()
        captureKeyboard("stickers", field)
        click("stickerGrid", captions.getString(R.string.sticker_holiday))
        await("choose image or text") { imeView("stickerInsert") != null }
        expectUnclipped(R.id.stickerBack, R.id.stickerReview, R.id.stickerInsert, R.id.stickerFallback)
        captureKeyboard("sticker-confirm", field)
        check(screen.pictures.isEmpty())
        click("stickerInsert")
        await("one sticker") { screen.pictures.size == 1 }
        val (info, flags) = screen.pictures.single()
        check(flags == android.view.inputmethod.InputConnection.INPUT_CONTENT_GRANT_READ_URI_PERMISSION)
        check(info.contentUri == SuzakuSticker.HOLIDAY.uri && info.description.hasMimeType("image/png"))
        expect(field, "")
        for (item in SuzakuSticker.entries) {
            val resolver = context.contentResolver
            check(resolver.getType(item.uri) == "image/png")
            val size = checkNotNull(resolver.query(item.uri, null, null, null, null)).use {
                check(it.moveToFirst() && it.getString(0) == item.filename)
                it.getLong(1)
            }
            val png = checkNotNull(resolver.openInputStream(item.uri)).use { it.readBytes() }
            check(size == png.size.toLong() && size in 512L..524288L)
            val bitmap = android.graphics.BitmapFactory.decodeByteArray(png, 0, png.size)
            check(bitmap.width == 512 && bitmap.height == 512)
            check(bitmap.getPixel(0, 0) == 0 && bitmap.getPixel(256, 256) != 0)
            bitmap.recycle()
        }
        openStickers()
        click("stickerGrid", captions.getString(R.string.sticker_think))
        val obsolete = onMain { ownedPanel().findViewById<View>(R.id.stickerInsert) }
        focus(screen.password, R.string.candidate_secure_input)
        onMain { obsolete.performClick() }
        if (imeView("toolMore") != null) click("toolMore")
        check(imeView("toolStickers") == null && screen.pictures.size == 1)
        expect(screen.password, "")
    }

    @Test
    fun onlyBundledPngNamesAreReadableAndEditorsMustAcceptPng() {
        val info = EditorInfo()
        check(!SuzakuSticker.supported(info))
        for (type in listOf("text/plain", "image/jpeg", "image/gif", "")) {
            info.contentMimeTypes = arrayOf(type)
            check(!SuzakuSticker.supported(info))
        }
        for (type in listOf("image/png", "image/*", "*/*")) {
            info.contentMimeTypes = arrayOf("image/jpeg", type)
            check(SuzakuSticker.supported(info))
        }
        val resolver = context.contentResolver
        val wave = SuzakuSticker.WAVE.uri
        val provider = checkNotNull(context.packageManager.resolveContentProvider(checkNotNull(wave.authority), 0))
        check(!provider.exported && provider.grantUriPermissions)
        val unsupported = listOf(
            wave.buildUpon().appendPath("more").build(),
            wave.buildUpon().appendQueryParameter("size", "large").build(),
            wave.buildUpon().path("/v1/unavailable.png").build()
        )
        for (uri in unsupported) {
            check(resolver.getType(uri) == null)
            check(resolver.query(uri, null, null, null, null) == null)
            check(runCatching { resolver.openFileDescriptor(uri, "r")?.use {} }.exceptionOrNull()
                is java.io.FileNotFoundException)
        }
        check(runCatching { resolver.openFileDescriptor(wave, "rw")?.use {} }.exceptionOrNull()
            is java.io.FileNotFoundException)
    }

    @Test
    fun textOnlyStickerFallbackAndEmojiNeverOverwriteACompositionOrSendAChat() {
        type("hi")
        openStickers()
        click("stickerGrid", captions.getString(R.string.sticker_wave))
        check(imeView("stickerInsert") == null && imeView("stickerFallback") != null)
        expectUnclipped(R.id.stickerFallback)
        expect(screen.first, "hi", 0)
        click("stickerFallback")
        val draft = "hi" + SuzakuSticker.WAVE.fallback
        expect(screen.first, draft, 0)
        openStickers()
        click("stickerEmoji")
        expectUnclipped(R.id.stickerGrid)
        captureKeyboard("emoji")
        click("stickerGrid", "😂")
        expect(screen.first, draft + "😂", 0)
        click("toolAssistant")
        openStickers()
        click("stickerEmoji")
        click("stickerGrid", "🎄")
        expectChat("🎄")
        click("toolAssistant")
        expect(screen.first, draft + "😂", 0)
        check(screen.pictures.isEmpty())
    }

    @Test
    fun spokenFollowUpsAreSingleShotEditableAndBoundToTheCurrentChat() {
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

    @Test
    fun assistantCanReviewTypingLevelsWithoutTouchingTheEditorOrChangingRecipients() {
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

    // Exercise the same keys, slash parser and preview action a user has on
    // either build. Configuration selectors and guidance live in the app.
    private fun command(line: String) {
        check(line.startsWith('/'))
        click("toolAssistant")
        expectLastRow()
        key("Show numbers")
        key("/")
        key("Show letters")
        type(line.drop(1))
        expectChat(line)
        click("assistantPreview")
        await("review of $line") { imeView("assistantApply") != null }
    }

    private fun expectLastRow() {
        await("entire keyboard bottom row") {
            onMain {
                val rows = activeView(R.id.keyboardRows) as? ViewGroup ?: return@onMain false
                val row = rows.getChildAt(rows.childCount - 1) as? ViewGroup ?: return@onMain false
                (0 until row.childCount).all {
                    val key = row.getChildAt(it)
                    val rect = Rect()
                    key.getGlobalVisibleRect(rect) && rect.width() == key.width && rect.height() == key.height
                }
            }
        }
    }

    private fun reviewKeyboard(change: KeyboardChange) {
        val original = preferences.snapshot()
        command(change.command())
        val summary = onMain { ownedPanel().context.keyboardReview(original, change) }
        await("keyboard review for ${change.command()}") {
            imeView("assistantResult")?.text == summary &&
                imeView("assistantApply")?.isEnabled == (original != change.preview(original))
        }
        expectUnclipped(R.id.assistantResult, R.id.assistantApply, R.id.assistantDismissTuning)
        val scope = captions.getString(R.string.keyboard_change_scope)
        check(imeView("candidateStrip")?.findAccessibilityNodeInfosByText(scope)?.any { it.text == scope } == true)
        check(imeView("assistantTuningDetails") == null && imeView("assistantChoices") == null)
        check(preferences.snapshot() == original)
    }

    private fun changeKeyboard(change: KeyboardChange) {
        reviewKeyboard(change)
        click("assistantApply")
        try {
            await("back to keys after ${change.command()}") {
                imeView("assistantPanel") == null && imeView("keyboardRows") != null
            }
        } catch (failure: IllegalStateException) {
            val status = onMain {
                val panel = activePanel()
                val rows = panel?.findViewById<ViewGroup>(R.id.keyboardRows)
                val edit = Rect()
                focusedEditor.getGlobalVisibleRect(edit)
                "focus=${screen.currentFocus === focusedEditor}, window=${screen.hasWindowFocus()}, " +
                    "editor=$edit, keyboard=${panel?.height}, rows=${rows?.childCount}, " +
                    "assistant=${activeView(R.id.assistantPanel) != null}, " +
                    "applied=${change.preview(preferences.snapshot()) == preferences.snapshot()}"
            }
            error("${failure.message} · $status")
        }
    }

    @Test
    fun assistantKeyboardSettingsPreserveTheOriginalPageAndUpdateTheKeys() {
        val original = preferences.snapshot()
        val full = bounds(R.id.imePanel)
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        reviewKeyboard(KeyboardChange.Hand(SuzakuHand.FULL))
        click("assistantDismissTuning")
        click("toolAssistant")
        check(preferences.snapshot() == original)
        reviewKeyboard(KeyboardChange.Hand(SuzakuHand.RIGHT))
        captureKeyboard("lese-hand")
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

    @Test
    fun assistantThemePairIsOneChangeAndKeepsBothChoicesAcrossAFixedTheme() {
        val original = preferences.snapshot()
        click("inputLanguage")
        type("ni")
        click("candidateNext")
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

    @Test
    fun keyboardReviewsRetireOnRestoredSettingsAndChangedEditors() {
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

    @Test
    fun modelKeyboardChangeNeedsARealConfirmationAndLocalChoicesStayLocal() {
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

    @Test
    fun voiceCanRefineOneSettingsCardWithoutMovingTheOriginalComposition() {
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
            click("candidateNext")
            expectPage(2)
            val before = preferences.snapshot()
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
            val initial = ask(first, SuzakuHand.RIGHT)
            captureKeyboard("lese-voice-card")
            val last = ask(again, SuzakuHand.LEFT)
            onMain {
                check(initial !== last && !initial.isAttachedToWindow)
                initial.performClick()
            }
            check(preferences.snapshot() == before && calls.size == 2)
            check(calls.first() == listOf(first))
            check(calls.last().first() == first && calls.last().last() == again && calls.last().size == 3)
            check(speech.languages == listOf("zh-CN", "zh-CN"))
            captureKeyboard("lese-voice-revised")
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

    @Test
    fun fullKeyboardSettingsCardKeepsTheKeysAndAppliesOneRevision() {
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

    @Test
    fun keyboardReviewInLandscapeKeepsItsControlsVisibleAndLeavesNoStaleApply() {
        val portrait = bounds(R.id.imePanel)
        val landscape = landscapeFrom(portrait)
        val original = preferences.snapshot()
        click("inputLanguage")
        type("ni")
        click("candidateNext")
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

    @Test
    fun continuousRotationWithTheNumberRowKeepsTheSameSpellingPageAndEditor() {
        click("inputLanguage")
        expectLanguage("中")
        type("ni")
        click("candidateNext")
        expectPage(2)
        changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
        expectPage(2)
        val original = preferences.snapshot()
        val portrait = bounds(R.id.imePanel)
        // One live editor throughout. Repeatedly starting instrumentation
        // would restart the input service and miss this handoff entirely.
        repeat(3) { cycle ->
            for (wide in listOf(true, false)) {
                withSecondPageVisible {
                    val previous = onMain {
                        val old = ownedPanel()
                        screen.requestedOrientation = if (wide) ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
                            else ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
                        old
                    }
                    awaitPanel("number row after turn $cycle, landscape=$wide") { area ->
                        val matches = if (wide) area.width() > portrait.width() else area.width() == portrait.width()
                        matches && onMain {
                            !previous.isAttachedToWindow && screen.first.getGlobalVisibleRect(Rect()) &&
                                (activeView(R.id.keyboardRows) as? ViewGroup)?.childCount == 5
                        }
                    }
                    expect(screen.first, "ni", 0)
                    expectPage(2)
                }
                expectLastRow()
                check(preferences.snapshot() == original)
                // A visible label is insufficient. The live pager must
                // still belong to this spelling and the current editor.
                click("candidatePrevious")
                expectPage(1)
                click("candidateNext")
                expectPage(2)
            }
        }
        click("candidateStrip", "你们")
        expect(screen.first, "你们")
        expect(screen.second, "")
    }

    @Test
    fun landscapeAssistantCanTypeOnEitherSideWithFiveRows() {
        fun checkTools() {
            expectLastRow()
            expectUnclipped(R.id.assistantMic, R.id.assistantCommands, R.id.assistantClear, R.id.assistantPreview)
            onMain {
                for (label in listOf("1", "q", "y", "p", "g", "j")) {
                    check(unclipped(softButton(label))) { "Clipped five-row key $label" }
                }
            }
        }
        val portrait = bounds(R.id.imePanel)
        val landscape = landscapeFrom(portrait)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape keyboard before enabling numbers", landscape)
        changeKeyboard(KeyboardChange.Switch(KeyboardChange.Option.NUMBERS, true))
        expectLastRow()
        onMain {
            val line = Rect()
            val density = screen.resources.displayMetrics.density
            check(screen.first.hasFocus() && screen.first.getGlobalVisibleRect(line) &&
                line.height() >= (23 * density).toInt()) { "No room for the editor after enabling numbers: $line" }
        }
        click("toolAssistant")
        checkTools()
        click("toolHand")
        await("assistant opposite the left thumb") {
            val keys = visibleBounds(R.id.keyboardRows) ?: return@await false
            val assistant = visibleBounds(R.id.assistantPanel) ?: return@await false
            preferences.hand == SuzakuHand.LEFT && keys.right <= assistant.left
        }
        type("hi")
        expectChat("hi")
        checkTools()
        captureKeyboard("lese-side-left")
        click("toolHand")
        await("assistant opposite the right thumb") {
            val keys = visibleBounds(R.id.keyboardRows) ?: return@await false
            val assistant = visibleBounds(R.id.assistantPanel) ?: return@await false
            preferences.hand == SuzakuHand.RIGHT && keys.left >= assistant.right
        }
        key("1")
        expectChat("hi1")
        checkTools()
        click("composePreview")
        await("larger assistant view") { imeView("keyboardRows") == null && imeView("assistantPanel") != null }
        click("composePreview")
        expectLastRow()
        key("Backspace")
        expectChat("hi")
        // These hand changes happened inside one chat. A new local
        // request must review the current right-hand preference.
        click("assistantClear")
        key("Show numbers")
        key("/")
        key("Show letters")
        type("hand left")
        click("assistantPreview")
        val expected = onMain { ownedPanel().context.keyboardReview(preferences.snapshot(), KeyboardChange.Hand(SuzakuHand.LEFT)) }
        await("fresh hand after changing sides") {
            imeView("assistantApply")?.isEnabled == true && imeView("assistantResult")?.text == expected
        }
        click("assistantDismissTuning")
        click("toolAssistant")
        expectLastRow()
        expect(screen.first, "")
        check(preferences.hand == SuzakuHand.RIGHT)
    }

    @Test
    fun keyboardCommandsFromHandwritingReturnToUsableKeys() {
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

    @Test
    fun returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult() {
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

    @Test
    fun assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft() {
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

    private fun expectCommandHint(title: String) {
        val hint = captions.getString(R.string.assistant_command_hint, title)
        await("complete command hint with help available") {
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

    @Test
    fun assistantCommandsAndHandwritingAreReviewedBeforeInsertion() {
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
        expectChat(captions.getString(R.string.assistant_compose))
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

    private fun inputService() = generateSequence(ownedPanel().context) { (it as? ContextWrapper)?.baseContext }
        .filterIsInstance<SuzakuInputMethodService>().first()

    private fun restartFirstEditor(): SuzakuInputMethodService {
        val (service, before) = onMain {
            val ime = inputService()
            val info = checkNotNull(ime.currentInputEditorInfo)
            screen.getSystemService(InputMethodManager::class.java).restartInput(screen.first)
            ime to info
        }
        await("a new connection to the same field") { onMain {
            val info = service.currentInputEditorInfo
            info != null && info !== before && info.fieldId == screen.first.id && service.isInputViewShown
        } }
        instrumentation.waitForIdleSync()
        return service
    }

    @Test
    fun restartingTheSameEditorKeepsThePinyinAndCandidates() {
        click("inputLanguage")
        expectLanguage("中")
        type("ni")
        expect(screen.first, "ni", 0)
        restartFirstEditor()
        if (Build.VERSION.SDK_INT < 30) {
            // No initial spelling to verify. Never adopt or replay the old letters.
            expect(screen.first, "ni")
            check(onMain { SuzakuNativeBridge.nativeDisplayText().isEmpty() })
            return
        }
        expect(screen.first, "ni", 0)
        check(onMain { SuzakuNativeBridge.nativeDisplayText() == "ni" })
        type("hao")
        expect(screen.first, "nihao", 0)
        click("candidateStrip", "你好")
        expect(screen.first, "你好")
    }

    @Test
    fun theRetiringPageIsReadOnlyAndExpiresIfThereIsNoReplacement() = retiringPage(restartFirst = false)

    @Test
    fun aLateCloseKeepsTheReadOnlyPageUntilTheEditorIsVerified() = retiringPage(restartFirst = true)

    private fun retiringPage(restartFirst: Boolean) {
        click("inputLanguage")
        type("ni")
        click("candidateNext")
        expectPage(2)
        val canRestore = restartFirst && Build.VERSION.SDK_INT >= 30
        // Obtain real initial text for the restart case. Then deliver the
        // IME callbacks in a fixed order, leaving Android's display alone.
        val ime = if (canRestore) restartFirstEditor() else onMain { inputService() }
        expectPage(2)
        val original = Configuration(ime.resources.configuration)
        try {
            onMain {
                ime.onConfigurationChanged(Configuration(original).apply {
                    orientation = if (orientation == Configuration.ORIENTATION_PORTRAIT)
                        Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT
                })
                val root = checkNotNull(ime.window.window).decorView
                val page = root.findViewById<TextView>(R.id.candidatePage)
                check(page.isShown && page.text.toString() == "2/2")
                if (restartFirst) ime.onStartInput(ime.currentInputEditorInfo, true)
                ime.onUpdateSelection(2, 2, 2, 2, -1, -1)
                check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
                if (Build.VERSION.SDK_INT >= 30) {
                    check(page.isShown && page.text.toString() == "2/2")
                    val strip = root.findViewById<ViewGroup>(R.id.candidateStrip)
                    check(strip.getChildAt(0).performClick())
                    check(root.findViewById<View>(R.id.candidatePrevious).performClick())
                    checkNotNull((strip.parent as SuzakuCandidateScrollView).onPage)(-1)
                    check(page.isShown && page.text.toString() == "2/2")
                    check(SuzakuNativeBridge.nativeDisplayText().isEmpty())
                } else {
                    check(!page.isShown)
                }
            }
            if (canRestore) {
                instrumentation.waitForIdleSync()
                expectPage(2)
                click("candidateStrip", "你们")
                expect(screen.first, "你们")
            } else {
                expect(screen.first, "ni")
                await("retiring spelling and page cleared without another connection") { onMain {
                    val panel = activePanel() ?: return@onMain false
                    !panel.findViewById<View>(R.id.candidatePage).isShown &&
                        panel.findViewById<TextView>(R.id.composePreview).text.toString() != "ni"
                } }
                expect(screen.first, "ni")
            }
            expect(screen.second, "")
        } finally {
            onMain { ime.onConfigurationChanged(original) }
        }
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
            val landscape = landscapeFrom(portrait)
            onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
            awaitPanel("landscape Japanese keyboard", landscape)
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
        val landscape = landscapeFrom(initial)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape with a prefix", landscape)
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
    fun noSuggestionsKeepsPinyinAndRomajiConversionWithoutPrediction() {
        // Reproduce a multiline editor on the K50 without opening a real conversation.
        onMain {
            screen.second.inputType = 0x000ac001
            screen.second.imeOptions = 0x40000006
        }
        focus(screen.second, R.string.candidate_switch_to_convert)
        expectLanguage("EN")
        check(imeView("toolAssistant") == null)
        click("inputLanguage")
        expectLanguage("中")
        type("ni")
        expect(screen.second, "ni", 0)
        val labels = onMain {
            List(SuzakuNativeBridge.nativeCandidateCount()) { SuzakuNativeBridge.nativeCandidateLabel(it) }
        }
        check("你" in labels && "你好" !in labels && "你们" !in labels)
        type("hao")
        expect(screen.second, "nihao", 0)
        val portrait = bounds(R.id.imePanel)
        val landscape = landscapeFrom(portrait)
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE }
        awaitPanel("landscape Pinyin conversion", landscape)
        expect(screen.second, "nihao", 0)
        expectLanguage("中")
        onMain { screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT }
        awaitPanel("portrait Pinyin conversion") { it == portrait }
        expect(screen.second, "nihao", 0)
        repeat(5) { key("Backspace") }
        expect(screen.second, "")
        type("nihao")
        click("candidateStrip", "你好")
        expect(screen.second, "你好")
        check(onMain { SuzakuNativeBridge.nativeCandidateCount() } == 0)

        chooseLanguage("languageJapanese")
        expectLanguage("日")
        type("nihongo")
        expect(screen.second, "你好nihongo", 2)
        click("candidateStrip", "日本語")
        expect(screen.second, "你好日本語")
        chooseLanguage("languageEnglish")
        expectLanguage("EN")
        type("hel")
        expect(screen.second, "你好日本語hel")
        check(onMain { SuzakuNativeBridge.nativeCandidateCount() } == 0)
        focus(screen.password, R.string.candidate_secure_input)
        check(imeView("inputLanguage") == null)
        focus(screen.first, R.string.candidate_empty)
        type("hel")
        click("candidateStrip", "hello")
        expect(screen.first, "hello")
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
