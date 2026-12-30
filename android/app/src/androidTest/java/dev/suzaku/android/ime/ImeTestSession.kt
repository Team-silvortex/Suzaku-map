package dev.suzaku.android.ime

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.ComponentName
import android.content.Context
import android.content.ContextWrapper
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import android.os.Build
import android.os.SystemClock
import android.provider.Settings
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.view.inspector.WindowInspector
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry

/** Shared editor, timing and window operations for one isolated Android test.
 * All IME interaction stays inside the selected synthetic activity. */
internal class ImeTestSession {
    private companion object {
        // Instrumentation force-stops the package that also owns this IME.
        // Only the very first synthetic editor may need a fresh system bind.
        var initialBinding = true

        // JUnit creates a new session per case. The debug files belong to
        // the whole instrumentation pass, including any shared scenario.
        val capturedScenes = mutableSetOf<String>()
    }

    val instrumentation = InstrumentationRegistry.getInstrumentation()
    val context = instrumentation.targetContext
    val automation = instrumentation.uiAutomation
    lateinit var screen: ImeTestActivity
        private set
    lateinit var focusedEditor: EditText
    var minEditorHeight = Int.MAX_VALUE
    var rotationStatus: (() -> String)? = null
    var editorReadyMs = 0L
        private set
    val preferences = SuzakuImeSettingsStore(context)
    private val initialLanguages = preferences.languages
    private val initialPosition = preferences.bubblePosition
    private val initialHand = preferences.hand
    private val initialAppearance = preferences.appearance
    private val initialSettings = preferences.load()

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
        val deferred = onMain { screen.deferredLayouts }
        if (deferred > 0) instrumentation.sendStatus(0, android.os.Bundle().apply {
            putString("stream", "Deferred empty editor viewports: $deferred\n")
        })
    }

    fun closeEditors() {
        try {
            if (::screen.isInitialized) instrumentation.finishTestWindows(screen, timeoutMs = 15_000)
        } finally {
            preferences.appearance = initialAppearance
            preferences.hand = initialHand
            preferences.save(initialSettings)
            preferences.languages = initialLanguages
            preferences.bubblePosition = initialPosition
        }
    }

    fun <T> onMain(block: () -> T): T = instrumentation.testUi(block)

    fun await(description: String, detail: (() -> String)? = null, ready: () -> Boolean) {
        val deadline = SystemClock.uptimeMillis() + 15_000
        do {
            if (ready()) return
            SystemClock.sleep(60)
        } while (SystemClock.uptimeMillis() < deadline)
        error("Timed out waiting for $description" + (detail?.let { " (${it()})" } ?: ""))
    }

    // Only labels for our synthetic controls. No editor text or system-window dumps.
    private fun editorFocus() = when (val view = screen.currentFocus) {
        screen.first -> "first"
        screen.second -> "second"
        screen.password -> "password"
        screen.number -> "number"
        null -> "none"
        else -> view.javaClass.simpleName
    }

    fun focus(field: EditText, expectedStrip: Int) {
        focusedEditor = field
        onMain { check(field.requestFocus()) }
        var requested = false
        var bindingNotice = false
        val started = SystemClock.uptimeMillis()
        val message = captions.getString(expectedStrip)
        fun bindingStatus() = onMain {
            val keyboard = field.context.getSystemService(InputMethodManager::class.java)
            val service = activePanel()?.let {
                generateSequence(it.context) { c -> (c as? ContextWrapper)?.baseContext }
                    .filterIsInstance<SuzakuInputMethodService>().firstOrNull()
            }
            "requested=$requested, shown=${field.isShown}, focus=${field.isFocused}, owner=${editorFocus()}, " +
                "window=${field.hasWindowFocus()}, active=${keyboard.isActive(field)}, " +
                "visible=${field.getGlobalVisibleRect(Rect())}, attached=${field.isAttachedToWindow}, " +
                "panel=${service?.isInputViewShown}, fieldMatch=${service?.currentInputEditorInfo?.fieldId == field.id}, " +
                "strip=${activeView(R.id.candidateStrip) != null}, viewport=${screen.hasEditorViewport}"
        }
        await("fresh candidate strip for focused field (${captions.configuration.locales})", ::bindingStatus) {
            val connected = onMain {
                if (!field.isShown || !field.isFocused || !field.hasWindowFocus()) return@onMain false
                if (field.rootView === screen.window.decorView && !screen.hasEditorViewport) return@onMain false
                val keyboard = checkNotNull(field.context.getSystemService(InputMethodManager::class.java))
                // On Q, repeating a rejected show every 60 ms can force
                // concurrent rebinds while instrumentation replaces the IME.
                // Wait for the window requested by stateAlwaysVisible. A
                // restartInput return alone does not mean the IME has bound.
                val binding = bindingNotice && activePanel() == null
                if (!requested && !binding) {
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
                    // The former service can remain selected but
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
                if (!requested) return@onMain false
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
    val captions by lazy {
        if (appLanguages.isEmpty) context.resources
        else context.createConfigurationContext(Configuration().apply { setLocales(appLanguages) }).resources
    }

    fun expect(field: EditText, value: String, composingStart: Int = -1) {
        fun editorStatus() = onMain {
            val text = field.text
            "editor length=${text.length}, caret=${field.selectionStart}, " +
                "span=${BaseInputConnection.getComposingSpanStart(text)}..${BaseInputConnection.getComposingSpanEnd(text)}"
        }
        await("editor length ${value.length}, composing start $composingStart", ::editorStatus) {
            onMain {
                val text = checkNotNull(field.text)
                val start = BaseInputConnection.getComposingSpanStart(text)
                val end = BaseInputConnection.getComposingSpanEnd(text)
                text.toString() == value && start == composingStart &&
                    end == (if (composingStart < 0) -1 else value.length)
            }
        }
    }

    fun imeView(id: String): AccessibilityNodeInfo? {
        val ownsFocus = onMain {
            focusedEditor.hasWindowFocus() && focusedEditor.isFocused &&
                (focusedEditor.rootView !== screen.window.decorView || screen.hasEditorViewport)
        }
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

    fun click(id: String, label: String? = null) {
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
    val finishTyping get() = captions.getString(R.string.confirm_spelling)

    // During rotation the accessibility window and the live toolbar can
    // describe different layouts. Never toggle More solely on a missing node.
    fun showTool(id: Int) {
        val name = context.resources.getResourceEntryName(id)
        var expanded = false
        fun status(): String {
            val node = imeView(name)
            val toggle = imeView("toolMore")
            return onMain {
                val dock = activePanel()?.parent as? SuzakuKeyboardDock
                "window=${focusedEditor.hasWindowFocus()}, focus=${editorFocus()}, " +
                    "viewport=${screen.hasEditorViewport}, folded=${dock?.geometry?.foldTools}, " +
                    "enabled=${activeView(id)?.isEnabled}, nodeEnabled=${node?.isEnabled}, " +
                    "more=${activeView(R.id.toolMore)?.isSelected}, nodeMore=${toggle?.isSelected}, " +
                    "requested=$expanded"
            }
        }
        await("visible keyboard tool $name", ::status) {
            if (imeView(name)?.isEnabled == true && onMain { activeView(id)?.isEnabled == true }) {
                return@await true
            }
            if (expanded) return@await false
            val toggle = imeView("toolMore") ?: return@await false
            if (!toggle.isEnabled || toggle.isSelected) return@await false
            val canExpand = onMain {
                val more = activeView(R.id.toolMore) ?: return@onMain false
                activeView(id) == null && more.isEnabled && !more.isSelected && !more.isLayoutRequested
            }
            if (canExpand) expanded = toggle.performAction(AccessibilityNodeInfo.ACTION_CLICK)
            false
        }
    }

    fun keyCaption(label: String) = when (label) {
        "Space" -> captions.getString(R.string.ime_key_space)
        "Enter" -> captions.getString(R.string.ime_key_enter)
        "Go" -> captions.getString(R.string.ime_key_go)
        "Search" -> captions.getString(R.string.ime_key_search)
        "Send" -> captions.getString(R.string.ime_key_send)
        "Next" -> captions.getString(R.string.ime_key_next)
        "Done" -> captions.getString(R.string.ime_key_done)
        "Previous" -> captions.getString(R.string.ime_key_previous)
        "Backspace" -> captions.getString(R.string.ime_key_backspace)
        "Show letters" -> captions.getString(R.string.ime_key_letters)
        "Show numbers" -> captions.getString(R.string.ime_key_numbers)
        "Show symbols" -> captions.getString(R.string.ime_key_symbols)
        "Shift" -> captions.getString(R.string.ime_key_shift)
        "Shift once" -> captions.getString(R.string.ime_key_once)
        "Caps lock" -> captions.getString(R.string.ime_key_caps)
        else -> label
    }

    fun key(label: String) = click("keyboardRows", keyCaption(label))

    fun holdChoice(id: String) {
        await("long press on $id") {
            imeView(id)?.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK) == true
        }
        instrumentation.waitForIdleSync()
    }

    // The accessibility window can still be translating onto the display.
    // Measure the actual laid-out IME under the focused test editor. A strip
    // can be wider than its viewport, so use its full, unclipped dimensions.
    fun visibleBounds(id: Int): Rect? = onMain {
        if (!screen.hasEditorViewport || !screen.hasWindowFocus() || screen.currentFocus !== focusedEditor) return@onMain null
        val view = activeView(id)?.takeUnless { it.isLayoutRequested } ?: return@onMain null
        val position = IntArray(2)
        view.getLocationOnScreen(position)
        Rect(position[0], position[1], position[0] + view.width, position[1] + view.height)
    }

    fun bounds(id: Int): Rect {
        val name = context.resources.getResourceEntryName(id)
        var measured: Rect? = null
        fun status() = onMain {
            val view = activeView(id)
            "bounds=$measured, window=${screen.hasWindowFocus()}, focus=${editorFocus()}, " +
                "layoutRequested=${view?.isLayoutRequested}, panel=${activePanel() != null}"
        }
        await("visible, laid-out IME control $name", ::status) {
            measured = visibleBounds(id)
            measured != null && imeView(name) != null
        }
        return checkNotNull(measured)
    }

    // An accessibility click can succeed even if most of the target has
    // scrolled out of the drawer. Check the actual rendered bounds and labels.
    fun unclipped(view: View): Boolean {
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

    fun expectUnclipped(vararg ids: Int) {
        for (id in ids) await("fully visible ${context.resources.getResourceEntryName(id)}", { onMain {
            val view = activeView(id) ?: return@onMain "missing"
            val rect = Rect()
            view.getGlobalVisibleRect(rect)
            val text = view as? TextView
            "size=${view.width}x${view.height} visible=$rect lines=${text?.lineCount} " +
                "body=${text?.layout?.height} viewport=${(view.parent as? View)?.height}"
        } }) {
            onMain { activeView(id)?.let(::unclipped) == true }
        }
    }

    fun checkCandidateTarget(view: View) {
        val target = view.resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
        val rect = Rect()
        check(view.isClickable && view.getGlobalVisibleRect(rect) &&
            rect.width() >= target && rect.height() >= target) {
            "Clipped candidate action $rect, expected at least ${target}px on both axes"
        }
    }

    fun expectLanguage(label: String) {
        await("language $label") { imeView("inputLanguage")?.text?.toString() == label }
    }

    fun openLanguages() {
        await("long press to choose the language") {
            imeView("inputLanguage")?.performAction(AccessibilityNodeInfo.ACTION_LONG_CLICK) == true
        }
        instrumentation.waitForIdleSync()
        await("three language options") {
            listOf("languageEnglish", "languageChinese", "languageJapanese").all { imeView(it) != null }
        }
    }

    fun chooseLanguage(id: String) {
        openLanguages()
        click(id)
        await("language bar restored") { imeView("inputLanguage") != null && imeView("languagePicker") == null }
    }

    fun type(text: String) {
        text.forEach { key(if (it == ' ') "Space" else it.toString()) }
    }

    // Page actions are the non-touch alternative to swiping at a strip edge.
    // Invoke the actual accessibility action on the currently rendered surface.
    fun turnCandidatePage(forward: Boolean) {
        val action = if (forward) R.id.candidateNext else R.id.candidatePrevious
        await("candidate strip action $forward") {
            val node = imeView("candidateScroll") ?: return@await false
            node.actionList.any { it.id == action } && node.performAction(action)
        }
        instrumentation.waitForIdleSync()
    }

    fun hasPageActions() = imeView("candidateScroll")?.actionList?.any {
        it.id == R.id.candidateNext || it.id == R.id.candidatePrevious
    } == true

    fun expectPage(number: Int, field: EditText = screen.first) =
        expectLocalPage(number, "ni", if (number == 1) "你" else "你们", field)

    fun expectLocalPage(number: Int, spelling: String, expected: String, field: EditText = screen.first) {
        require(number in 1..2)
        val active = if (number == 1) R.id.candidateNext else R.id.candidatePrevious
        val inactive = if (number == 1) R.id.candidatePrevious else R.id.candidateNext
        await("candidate page $number of 2", {
            val node = imeView("candidateScroll")
            val actions = node?.actionList?.map { it.id }.orEmpty()
            val status = if (Build.VERSION.SDK_INT >= 30) node?.stateDescription else node?.contentDescription
            onMain {
                val area = activeView(R.id.candidateArea) as? SuzakuCandidateViewport
                val scroll = activeView(R.id.candidateScroll)
                val first = (activeView(R.id.candidateStrip) as? ViewGroup)?.getChildAt(0) as? TextView
                "present=${node != null} status=${status?.toString() == captions.getString(R.string.candidate_page_description, number, 2)} " +
                    "active=${active in actions} inactive=${inactive in actions} pull=${area?.onPull != null} " +
                    "width=${scroll?.width}/${area?.width} whole=${area?.let(::unclipped)} " +
                    "hasFirst=${first?.isClickable} letters=${field.text.length} focus=${editorFocus()}"
            }
        }) {
            val scroll = imeView("candidateScroll") ?: return@await false
            val status = if (Build.VERSION.SDK_INT >= 30) scroll.stateDescription else scroll.contentDescription
            if (status?.toString() != captions.getString(R.string.candidate_page_description, number, 2) ||
                !scroll.isEnabled || scroll.actionList.none { it.id == active && !it.label.isNullOrBlank() } ||
                scroll.actionList.any { it.id == inactive }
            ) return@await false
            onMain {
                val panel = activePanel() ?: return@onMain false
                val viewport = panel.findViewById<SuzakuCandidateViewport>(R.id.candidateArea)
                val words = panel.findViewById<LinearLayout>(R.id.candidateStrip)
                val first = words.getChildAt(0) as? TextView ?: return@onMain false
                !panel.findViewById<View>(R.id.candidatePager).isShown &&
                    viewport.onPull != null && unclipped(viewport) &&
                    (words.parent as View).width == viewport.width && first.isShown &&
                    first.text.toString().endsWith(expected) && first.isClickable
            }
        }
        expect(field, spelling, 0)
    }

    fun checkShortChoicesFit(strip: LinearLayout) {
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

    fun awaitPanel(description: String, matches: (Rect) -> Boolean) {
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

    fun activePanel(): View? = activeView(R.id.imePanel)

    // A 320 dp phone already uses the minimum 30 dp keys and 3 dp gap in
    // portrait. Check the new dock and actual rows rather than waiting for
    // smaller keys than the keyboard permits.
    fun landscapeFrom(portrait: Rect): (Rect) -> Boolean {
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

    fun activeView(id: Int): View? = WindowInspector.getGlobalWindowViews()
        .mapNotNull { it.findViewById<View>(id) }
        .singleOrNull { it.isShown && it.isLaidOut && it.getGlobalVisibleRect(Rect()) }

    // Draw only our process's keyboard. Never capture the display or a host editor.
    fun ownedPanel(): View = checkNotNull(activePanel())

    fun softButtonOrNull(label: String): View? {
        val expected = keyCaption(label)
        val panel = activePanel() ?: return null
        return ArrayList<View>().also {
            panel.findViewById<View>(R.id.keyboardRows)
                .findViewsWithText(it, expected, View.FIND_VIEWS_WITH_CONTENT_DESCRIPTION)
        }.singleOrNull { it.contentDescription == expected }
    }

    fun softButton(label: String): View = checkNotNull(softButtonOrNull(label)) { "Missing or duplicate key: $label" }

    fun captureKeyboard(name: String, expectedField: EditText = screen.first) {
        if (InstrumentationRegistry.getArguments().getString("capture") != "1") return
        check(name.matches(Regex("[a-z][a-z0-9-]{0,62}"))) { "Invalid keyboard frame name" }
        check(capturedScenes.add(name)) { "Repeated keyboard frame name: $name" }
        // Surface rotation can drop window focus between the layout check
        // and this frame. Verify ownership and draw in one main-thread turn.
        var capture: Bitmap? = null
        var fontScale = 0f
        await("keyboard under the expected editor for $name") {
            capture = onMain {
                if (!screen.hasWindowFocus() || screen.currentFocus !== expectedField) return@onMain null
                val content = activePanel() ?: activeView(R.id.smartApproval) ?: return@onMain null
                val keyboard = content.parent as? SuzakuKeyboardDock ?: return@onMain null
                if (keyboard.isLayoutRequested) return@onMain null
                fontScale = keyboard.resources.configuration.fontScale
                Bitmap.createBitmap(keyboard.width, keyboard.height, Bitmap.Config.ARGB_8888).also {
                    keyboard.draw(Canvas(it))
                }
            }
            capture != null
        }
        val bitmap = checkNotNull(capture)
        try {
            context.openFileOutput("$name.png", Context.MODE_PRIVATE).use {
                check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, it))
            }
            instrumentation.sendStatus(0, android.os.Bundle().apply {
                putString("imeFrame", "$name ${bitmap.width}x${bitmap.height} fontScale=$fontScale")
            })
        } finally {
            bitmap.recycle()
        }
    }

    fun swipeFromEdge(forward: Boolean) {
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

    fun View.touch(action: Int, x: Float = width / 2f, pressTime: Long = SystemClock.uptimeMillis()) {
        val time = SystemClock.uptimeMillis()
        val event = MotionEvent.obtain(pressTime, time, action, x, height / 2f, 0)
        try {
            check(dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }

    fun withSmartModel(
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

    // A fast slide can leave the button between the last move and release.
    // Some devices also deliver the excursion as history in one move.
    fun leaveAction(id: Int, returnInside: Boolean) {
        bounds(id)
        onMain {
            val view = checkNotNull(activeView(id))
            val start = SystemClock.uptimeMillis()
            view.touch(MotionEvent.ACTION_DOWN, pressTime = start)
            if (returnInside) {
                val path = MotionEvent.obtain(start, start, MotionEvent.ACTION_MOVE,
                    -view.width.toFloat(), view.height / 2f, 0)
                try {
                    path.addBatch(start + 1, view.width / 2f, view.height / 2f, 1f, 1f, 0)
                    view.dispatchTouchEvent(path)
                } finally {
                    path.recycle()
                }
            }
            view.touch(MotionEvent.ACTION_UP, if (returnInside) view.width / 2f else -view.width.toFloat(), start)
        }
        instrumentation.waitForIdleSync()
    }

    fun inputService() = generateSequence(ownedPanel().context) { (it as? ContextWrapper)?.baseContext }
        .filterIsInstance<SuzakuInputMethodService>().first()

    private var restartNumber = 0

    fun restartFirstEditor(beforeRestart: () -> Unit = {}): SuzakuInputMethodService {
        // Changing inputType may already have requested another connection.
        // Its EditorInfo is new too, but the app can have retired it before
        // the first key lands. Match our specific explicit restart.
        val marker = "dev.suzaku.test.restart.${++restartNumber}"
        val (service, before) = onMain {
            val ime = inputService()
            val info = checkNotNull(ime.currentInputEditorInfo)
            screen.first.privateImeOptions = marker
            beforeRestart()
            screen.getSystemService(InputMethodManager::class.java).restartInput(screen.first)
            ime to info
        }
        await("a new connection to the same field") { onMain {
            val info = service.currentInputEditorInfo
            info != null && info !== before && info.privateImeOptions == marker &&
                info.fieldId == screen.first.id && service.currentInputConnection != null && service.isInputViewShown
        } }
        instrumentation.waitForIdleSync()
        return service
    }
}
