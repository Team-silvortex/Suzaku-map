package dev.suzaku.android.ime

import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import android.graphics.drawable.Drawable
import android.graphics.drawable.LayerDrawable
import android.os.Build
import android.os.ParcelFileDescriptor
import android.text.Spanned
import android.text.style.ImageSpan
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inputmethod.EditorInfo
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assume.assumeTrue

// The new dock may draw before Android attaches the replacement editor.
// Observe every drawn page, including frames where a tap is not legal.
private fun ImeTestSession.withSecondPageVisible(turn: () -> Unit) {
    val root = onMain { ownedPanel().rootView }
    var frames = 0
    var missing = 0
    val observer = ViewTreeObserver.OnDrawListener {
        val panel = root.findViewById<View>(R.id.imePanel) ?: return@OnDrawListener
        if (!panel.isShown || !panel.isLaidOut) return@OnDrawListener
        frames++
        val first = panel.findViewById<ViewGroup>(R.id.candidateStrip).getChildAt(0) as? TextView
        if (first?.isShown != true || !first.text.toString().endsWith("你们") ||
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

internal fun ImeTestSession.everyGuardianFollowsTheKeyboardAndCollapsedBubble() {
    fun render(drawable: Drawable, pixels: Int): Bitmap {
        // Downscaling a previously drawn vector can reuse a larger cache.
        // Rasterize both copies at least as large as the intrinsic icon.
        val copy = checkNotNull(drawable.constantState).newDrawable(context.resources).mutate()
        return Bitmap.createBitmap(pixels, pixels, Bitmap.Config.ARGB_8888).also {
            copy.setBounds(0, 0, pixels, pixels)
            copy.draw(Canvas(it))
        }
    }
    fun TextView.visibleIcon(): Drawable {
        val title = text as Spanned
        return title.getSpans(0, 1, ImageSpan::class.java).single().drawable.current
    }
    fun sameIcon(actual: Drawable, expected: Int, source: android.content.Context = context) {
        val reference = checkNotNull(source.getDrawable(expected))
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
        val original = bounds(R.id.toolAssistant)
        if (skin != SuzakuSkin.SUZAKU) {
            onMain {
                val key = ownedPanel().findViewById<TextView>(R.id.toolAssistant)
                sameIcon(key.visibleIcon(), R.drawable.ic_ime_confirm, key.context)
                check(key.layout.getEllipsisCount(0) == 0)
            }
            await("assistant emblem after the saved check") {
                imeView("toolAssistant")?.contentDescription == captions.getString(R.string.assistant_home)
            }
            check(bounds(R.id.toolAssistant) == original)
        }
        onMain {
            val dock = ownedPanel().parent as View
            val button = dock.findViewById<TextView>(R.id.toolAssistant)
            val badge = button.visibleIcon() as LayerDrawable
            check(button.layout.getEllipsisCount(0) == 0)
            sameIcon(badge.getDrawable(1), small)
            sameIcon(dock.findViewById<ImageButton>(R.id.compactBubbleButton).drawable, full)
        }
        captureKeyboard("home-${skin.code}")
    }
    holdChoice("toolCollapse")
    await("Xuanwu badge expands the keyboard") { imeView("compactBubbleButton") != null }
    click("compactBubbleButton")
    expectSkin(SuzakuSkin.XUANWU)
}

internal fun ImeTestSession.keyboardSkinControlsPreserveTheDraftAndTheOtherTwoChoices() {
    expectSkin(SuzakuSkin.SUZAKU)
    click("inputLanguage")
    type("ni")
    turnCandidatePage(forward = true)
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
internal fun ImeTestSession.systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor() {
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
    turnCandidatePage(forward = true)
    expectPage(2)
    try {
        for ((setting, skin, scene) in listOf(
            Triple("no", SuzakuSkin.BAIHU, "skin-baihu"),
            Triple("yes", SuzakuSkin.XUANWU, "skin-xuanwu"),
            Triple("no", SuzakuSkin.BAIHU, "skin-baihu-return"),
        )) {
            switchTo(setting)
            expectSkin(skin)
            expectLanguage("中")
            awaitPanel("left after ${skin.code}") { it.left == full.left && it.width() < full.width() }
            expectPage(2)
            captureKeyboard(scene)
        }
        click("candidateStrip", "你们")
        expect(screen.first, "你们")
    } finally {
        switchTo(initial)
    }
}

// Also exercise a 280dp window at 130% and a 320dp window at 150%.
// Height alone must not put the entire toolbar next to the spelling.
internal fun ImeTestSession.compactPortraitKeepsTheToolsAndTheFirstLocalChoiceUsable() {
    withSmartModel({ _, _ -> error("local paging must not send") }) {
        chooseLanguage("languageChinese")
        click("smartPause")
        type("ni")
        expect(screen.first, "ni", 0)
        captureKeyboard("compact-paging")
        expectUnclipped(R.id.composePreview, R.id.smartPause, R.id.toolAssistant, R.id.candidateScroll)
        fun checkFirst() {
            bounds(R.id.candidateStrip)
            onMain {
                val strip = ownedPanel().findViewById<LinearLayout>(R.id.candidateStrip)
                val first = strip.getChildAt(0)
                val viewport = strip.parent as View
                checkCandidateTarget(first)
                check(first is TextView && first.showsWholeLine()) {
                    "First local conversion is clipped at ${first.width}x${first.height}, " +
                        "line=${(first as? TextView)?.layout?.height} viewport=${viewport.width}x${viewport.height}"
                }
                checkCandidateTarget(ownedPanel().findViewById(R.id.toolPanel))
                checkCandidateTarget(ownedPanel().findViewById(R.id.smartPause))
                check(first.left >= viewport.scrollX && first.right <= viewport.scrollX + viewport.width) {
                    "First local candidate ends at ${first.right}, viewport width ${viewport.width}"
                }
            }
        }
        checkFirst()
        turnCandidatePage(forward = true)
        expectPage(2)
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
        turnCandidatePage(forward = false)
        expectPage(1)
        expect(screen.first, "ni", 0)
    }
}

internal fun ImeTestSession.localPagingHasRoomForTwoChoicesWithTheSourceSwitchInEitherHand() {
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
            expectUnclipped(R.id.smartPause, R.id.candidateScroll)
        }
        page(1)
        turnCandidatePage(forward = true)
        page(2)
        captureKeyboard("local-switch-left")
        onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
        click("toolHand")
        awaitPanel("local source at the right thumb") { it.right == full.right && it.left > full.left }
        page(2)
        captureKeyboard("local-switch-right")
        onMain { checkShortChoicesFit(ownedPanel().findViewById(R.id.candidateStrip)) }
        turnCandidatePage(forward = false)
        page(1)
        click("smartPause")
        expectMode(R.string.keyboard_tap, R.string.tune_balanced)
        expect(screen.first, "ni", 0)
        check(!hasPageActions() && imeView("candidatePage") == null && calls.get() == 0)
    }
}

internal fun ImeTestSession.continuousRotationWithTheNumberRowKeepsTheSameSpellingPageAndEditor() {
    click("inputLanguage")
    expectLanguage("中")
    type("ni")
    turnCandidatePage(forward = true)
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
            turnCandidatePage(forward = false)
            expectPage(1)
            turnCandidatePage(forward = true)
            expectPage(2)
        }
    }
    click("candidateStrip", "你们")
    expect(screen.first, "你们")
    expect(screen.second, "")
}

internal fun ImeTestSession.landscapeAssistantCanTypeOnEitherSideWithFiveRows() {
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

// The IME's own clipping rectangle can include a system navigation
// bar. Compare actual screen positions with the editor window's insets.
internal fun ImeTestSession.bottomKeysStayClearOfSystemNavigationInBothLandscapeDirections() {
    val settled = onMain { trackImeMotion() }
    val rotations = mutableSetOf<Int>()
    fun verify(name: String, landscape: Boolean) {
        var detail = "awaiting editor"
        val expected = if (landscape) Configuration.ORIENTATION_LANDSCAPE else Configuration.ORIENTATION_PORTRAIT
        await("usable bottom row in $name", { detail }) {
            onMain {
                val rows = activeView(R.id.keyboardRows) as? ViewGroup ?: return@onMain false
                if (rows.isLayoutRequested || !screen.hasWindowFocus() ||
                    rows.resources.configuration.orientation != expected ||
                    screen.resources.configuration.orientation != expected ||
                    screen.currentFocus !== screen.first || !settled(true)) return@onMain false
                val display = screen.window.decorView.display ?: return@onMain false
                val metrics = screen.resources.displayMetrics
                val usable = if (Build.VERSION.SDK_INT >= 30) {
                    val window = screen.windowManager.currentWindowMetrics
                    val bars = window.windowInsets.getInsetsIgnoringVisibility(WindowInsets.Type.navigationBars())
                    Rect(window.bounds).apply { inset(bars) }
                } else Rect(0, 0, metrics.widthPixels, metrics.heightPixels)
                val row = rows.getChildAt(rows.childCount - 1) as? ViewGroup ?: return@onMain false
                val at = IntArray(2)
                row.getLocationOnScreen(at)
                val bottom = Rect(at[0], at[1], at[0] + row.width, at[1] + row.height)
                val rotation = display.rotation
                detail = "rotation=$rotation usable=$usable bottom=$bottom"
                if (landscape != (usable.width() > usable.height()) || bottom.isEmpty || !usable.contains(bottom) ||
                    (landscape && rotation in rotations)) return@onMain false
                rotations.add(rotation)
                true
            }
        }
        expectLastRow()
        if (InstrumentationRegistry.getArguments().getString("capture") == "1") {
            instrumentation.sendStatus(0, android.os.Bundle().apply { putString("imeEdge", "$name $detail") })
        }
        captureKeyboard("navigation-$name")
    }
    fun turn(orientation: Int) = onMain { screen.requestedOrientation = orientation }
    try {
        verify("portrait", false)
        turn(ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE)
        verify("landscape", true)
        turn(ActivityInfo.SCREEN_ORIENTATION_REVERSE_LANDSCAPE)
        verify("reverse", true)
        turn(ActivityInfo.SCREEN_ORIENTATION_PORTRAIT)
        verify("returned", false)
        expect(screen.first, "")
    } finally {
        onMain {
            if (Build.VERSION.SDK_INT >= 30) screen.window.decorView.setWindowInsetsAnimationCallback(null)
            screen.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
        }
    }
}

internal fun ImeTestSession.staggeredLettersKeepTheOuterHitsAndTheSameBottomRow() {
    fun verify() = onMain {
        val first = softButton("q")
        val width = (first.parent as View).width
        val pitch = width / 10f
        val maxError = 2f
        fun center(letter: Char): Float {
            val key = softButton(letter.toString())
            return (key.left + key.paddingLeft + key.right - key.paddingRight) / 2f
        }
        for ((i, letter) in "asdfghjkl".withIndex()) {
            check(kotlin.math.abs(center(letter) - (i + 1) * pitch) <= maxError) {
                "$letter at ${center(letter)} expected ${(i + 1) * pitch} within a row of $width pixels"
            }
        }
        check(softButton("a").left == 0 && softButton("l").right == width)
        val bottom = softButton("Show numbers").parent as LinearLayout
        check(bottom.getChildAt(0) === softButton("Show numbers"))
        check(bottom.getChildAt(1) === softButton(captions.getString(R.string.globe_hint)))
        check(softButton(",").right == softButton("Space").left && softButton(".").left == softButton("Space").right)
        check(softButton("Space").width >= width * .39f)
        (0 until bottom.childCount).map { bottom.getChildAt(it).right }
    }
    bounds(R.id.keyboardRows)
    expectUnclipped(R.id.inputLanguage, R.id.toolAssistant, R.id.toolPanel, R.id.smartPause)
    onMain {
        val panel = ownedPanel()
        val language = panel.findViewById<TextView>(R.id.inputLanguage)
        val source = panel.findViewById<TextView>(R.id.smartPause)
        val space = softButton("Space") as TextView
        val letter = softButton("q") as TextView
        checkCandidateTarget(language)
        checkCandidateTarget(source)
        checkCandidateTarget(panel.findViewById(R.id.toolAssistant))
        // Spare width on the space bar or a short language code must
        // not make either caption dwarf the letters at large font scales.
        check(language.textSize * 2 <= language.height + 1 && space.textSize <= letter.textSize + 1)
        check(unclipped(space) && space.textSize * 2 <= space.height + 1)
        check(source.textSize >= 11 * source.resources.displayMetrics.density - 1)
    }
    captureKeyboard("letters-grid")
    val original = verify()
    key("Show numbers")
    captureKeyboard("letters-symbols")
    onMain {
        val bottom = softButton("Show letters").parent as LinearLayout
        check((0 until bottom.childCount).map { bottom.getChildAt(it).right } == original)
    }
    key("Show letters")
    onMain {
        val a = softButton("a")
        val l = softButton("l")
        a.touch(MotionEvent.ACTION_DOWN, 1f)
        a.touch(MotionEvent.ACTION_UP, 1f)
        l.touch(MotionEvent.ACTION_DOWN, l.width - 1f)
        l.touch(MotionEvent.ACTION_UP, l.width - 1f)
    }
    expect(screen.first, "al", 0)
    click("toolHand")
    await("left hand layout") { preferences.hand == SuzakuHand.LEFT && visibleBounds(R.id.keyboardRows) != null }
    captureKeyboard("letters-side")
    verify()
    expect(screen.first, "al", 0)
}

internal fun ImeTestSession.hostActionsRemainLegibleAtOneHandWidthAndNeverMoveTheSpaceBar() {
    click("toolHand")
    await("one hand") { preferences.hand == SuzakuHand.LEFT }
    val actions = listOf(
        EditorInfo.IME_ACTION_GO to R.string.ime_key_go,
        EditorInfo.IME_ACTION_NEXT to R.string.ime_key_next,
        EditorInfo.IME_ACTION_PREVIOUS to R.string.ime_key_previous,
        EditorInfo.IME_ACTION_SEARCH to R.string.ime_key_search,
        EditorInfo.IME_ACTION_SEND to R.string.ime_key_send,
        EditorInfo.IME_ACTION_DONE to R.string.ime_key_done,
    )
    var space: Rect? = null
    for ((action, caption) in actions) {
        onMain { screen.first.imeOptions = action }
        restartFirstEditor()
        val description = captions.getString(caption)
        await("laid out $description key") {
            onMain {
                val container = activeView(R.id.keyboardRows) as? LinearLayout ?: return@onMain false
                val bottom = container.getChildAt(container.childCount - 1) as? LinearLayout ?: return@onMain false
                val enter = bottom.getChildAt(bottom.childCount - 1) as? TextView ?: return@onMain false
                enter.contentDescription == description && !enter.isLayoutRequested && enter.layout != null
            }
        }
        onMain {
            val enter = softButton(description) as TextView
            val visual = if (action == EditorInfo.IME_ACTION_PREVIOUS) captions.getString(R.string.ime_key_prev)
                else description
            val layout = enter.layout
            check(enter.text.toString() == visual && layout.lineCount == 1 &&
                layout.getLineEnd(0) == visual.length && layout.getEllipsisCount(0) == 0 &&
                layout.getLineWidth(0) <= enter.width - enter.paddingLeft - enter.paddingRight + 1) {
                "$description clipped at ${enter.width} px"
            }
            val key = softButton("Space") as TextView
            check(key.text.toString() == keyCaption("Space"))
            val rect = Rect(key.left, key.top, key.right, key.bottom)
            check(space == null || space == rect) { "Space moved when the app changed its action" }
            space = rect
        }
    }
    expect(screen.first, "")
}
