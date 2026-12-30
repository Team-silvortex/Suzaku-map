package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.drawable.Drawable
import android.graphics.drawable.InsetDrawable
import android.graphics.drawable.LevelListDrawable
import android.os.Build
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.TextPaint
import android.text.style.ImageSpan
import android.util.AttributeSet
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewStub
import android.view.WindowInsets
import android.view.accessibility.AccessibilityManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.ceil
import kotlin.math.roundToInt

// The standard ImageSpan expands the ascent but leaves no descent. Give
// the extra height to both sides of the font so AI and the badge align.
private class GuardianSpan(symbol: Drawable) : ImageSpan(symbol, ALIGN_CENTER) {
    override fun getSize(paint: Paint, text: CharSequence, start: Int, end: Int,
                         fm: Paint.FontMetricsInt?): Int {
        val box = drawable.bounds
        if (fm != null) {
            paint.getFontMetricsInt(fm)
            val extra = (box.height() - (fm.descent - fm.ascent)).coerceAtLeast(0)
            fm.ascent -= extra / 2
            fm.descent += extra - extra / 2
            fm.top = minOf(fm.top, fm.ascent)
            fm.bottom = maxOf(fm.bottom, fm.descent)
        }
        return box.width()
    }
}

/** Sizes the entire keyboard, including suggestions, against the actual IME window. */
class SuzakuKeyboardDock(context: Context, attrs: AttributeSet?) : FrameLayout(context, attrs) {
    // Observe the original stream before Android splits pointers among keys.
    // Only a letter that actually received DOWN can arm this gesture.
    internal var hideKeyboard: (() -> Unit)? = null
    internal var maySwipeToHide: (() -> Boolean)? = null
    private val dismissSwipe = SuzakuDismissSwipe(
        resources.displayMetrics.density, ViewConfiguration.get(context).scaledTouchSlop,
    )
    private var letterRowWidth = 0
    private var dismissHint: TextView? = null
    private var releasing = false
    private var releasedWord: View? = null
    private var touching = false
    private var afterTouch: (() -> Unit)? = null

    // Observe the whole stream, including Enter on a second pointer. Only
    // defer presentation. Grant changes, cancellations and edits stay live.
    internal fun waitForRelease(refresh: () -> Unit): Boolean {
        if (!touching) return false
        afterTouch = refresh
        return true
    }

    private fun finishTouch() {
        touching = false
        val refresh = afterTouch ?: return
        afterTouch = null
        post { refresh() }
    }

    // The strip may remove its touched child when a word commits. Finish
    // Android's pointer split first, then select before the next input event.
    internal fun collectWord(view: View): Boolean {
        if (!releasing) return false
        releasedWord = view
        return true
    }

    internal fun letterPressed(width: Int) {
        letterRowWidth = width
    }

    internal fun cancelSwipe() {
        letterRowWidth = 0
        dismissSwipe.cancel()
        showDismissHint(false)
    }

    override fun onCancelPendingInputEvents() {
        finishTouch()
        releasedWord = null
        super.onCancelPendingInputEvents()
        // An editor handoff can reuse this whole dock. Android cancels
        // queued clicks and long presses, but a button still held down
        // could otherwise click the same control in the next editor.
        isPressed = false
        cancelSwipe()
    }

    // A temporary, non-interactive description over the toolbar. Never
    // move the keys, cover suggestions or replace the spelling itself.
    private fun showDismissHint(ready: Boolean) {
        if (ready == (dismissHint != null)) return
        if (!ready) {
            collapse.isActivated = false
            dismissHint = null
            invalidate()
            return
        }
        if (!compose.isShown || compose.width == 0 || compose.height == 0) return
        val rect = Rect()
        compose.getDrawingRect(rect)
        offsetDescendantRectToMyCoords(compose, rect)
        dismissHint = TextView(context).apply {
            setText(R.string.release_to_hide)
            setBackgroundColor(context.skinColor(R.attr.skinTint))
            setTextColor(context.skinColor(R.attr.skinStrong))
            gravity = Gravity.CENTER
            maxLines = 1
            importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
            setPadding(px(6), 0, px(6), 0)
            setAutoSizeTextTypeUniformWithConfiguration(px(10), px(16), 1, android.util.TypedValue.COMPLEX_UNIT_PX)
            measure(MeasureSpec.makeMeasureSpec(compose.width, MeasureSpec.EXACTLY),
                MeasureSpec.makeMeasureSpec(compose.height, MeasureSpec.EXACTLY))
            layout(rect.left, rect.top, rect.right, rect.bottom)
        }
        collapse.isActivated = true
        invalidate()
    }

    override fun dispatchDraw(canvas: Canvas) {
        super.dispatchDraw(canvas)
        val hint = dismissHint ?: return
        val checkpoint = canvas.save()
        canvas.translate(hint.left.toFloat(), hint.top.toFloat())
        hint.draw(canvas)
        canvas.restoreToCount(checkpoint)
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        val action = event.actionMasked
        if (action == MotionEvent.ACTION_DOWN) touching = true
        if (event.pointerCount != 1 || action != MotionEvent.ACTION_MOVE && action != MotionEvent.ACTION_UP) {
            cancelSwipe()
        }
        if (dismissSwipe.tracking) {
            for (i in 0 until event.historySize) {
                dismissSwipe.move(event.getHistoricalX(i), event.getHistoricalY(i))
            }
            if (action == MotionEvent.ACTION_UP) {
                showDismissHint(false)
                if (dismissSwipe.release(event.x, event.y)) {
                    val cancel = MotionEvent.obtain(event)
                    try {
                        cancel.action = MotionEvent.ACTION_CANCEL
                        super.dispatchTouchEvent(cancel)
                    } finally {
                        cancel.recycle()
                    }
                    hideKeyboard?.invoke()
                    finishTouch()
                    return true
                }
            } else {
                dismissSwipe.move(event.x, event.y)
                showDismissHint(dismissSwipe.ready)
            }
        }
        releasing = action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP
        val handled = try {
            super.dispatchTouchEvent(event)
        } finally {
            releasing = false
        }
        releasedWord?.let { word ->
            releasedWord = null
            if (word.isAttachedToWindow && word.isShown && word.isEnabled && word.isClickable) word.performClick()
        }
        if (handled && action == MotionEvent.ACTION_DOWN && letterRowWidth > 0 && maySwipeToHide?.invoke() == true) {
            dismissSwipe.begin(event.x, event.y, letterRowWidth)
        }
        if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL ||
            action == MotionEvent.ACTION_DOWN && !handled
        ) finishTouch()
        return handled
    }

    internal val geometry = SuzakuKeyboardGeometry(
        resources.configuration.screenHeightDp,
        resources.configuration.smallestScreenWidthDp,
        resources.configuration.screenWidthDp,
    )
    // Keep the word and both actions at the requested size. Visual slot
    // numbers and the decorative settings icon can give up space first.
    internal val wordsFirst = geometry.foldTools &&
        (geometry.handInTools || resources.configuration.fontScale >= 1.2f)
    private var plainControl = false
    private lateinit var panel: LinearLayout
    private lateinit var drawerContainer: View
    private var toolViewport: SuzakuDrawerViewport? = null
    private var split: LinearLayout? = null
    private var assistantView: View? = null
    private lateinit var bubble: View
    internal var foldedPosition: BubblePosition? = null
        set(value) {
            if (field == value) return
            field = value
            requestLayout()
        }

    internal val foldedBounds: BubbleBounds get() = BubbleBounds(
        width - paddingLeft - paddingRight - bubble.width,
        height - paddingTop - paddingBottom - bubble.height,
    )
    private lateinit var tools: LinearLayout
    private val toolsInCandidateRow get() = tools.parent === candidateBar
    private var canSwitchSource = false
    private lateinit var expand: View
    private lateinit var expandMore: View
    internal var hasExpandedChoices = false
        set(value) {
            if (field == value) return
            field = value
            updatePageLayout()
            requestLayout()
        }
    private lateinit var pager: View
    private lateinit var previousPage: ImageButton
    private lateinit var nextPage: ImageButton
    private lateinit var pageNumber: TextView
    private var pageCount = 0
    private var stackedPage = false
    private lateinit var candidateBar: LinearLayout
    private lateinit var localCandidates: LinearLayout
    private lateinit var sourceSwitch: SuzakuActionButton
    private lateinit var control: Button
    private var modeLabel = 0
    private var modeTier = 0
    private lateinit var compose: LinearLayout
    private lateinit var collapse: ImageButton
    private lateinit var handButton: ImageButton
    private lateinit var handRail: LinearLayout
    private lateinit var swapHand: ImageButton
    private lateinit var more: ImageButton
    private lateinit var assistant: Button
    private enum class Badge(val icon: Int) {
        HOME(R.drawable.assistant_emblem),
        SAVED(R.drawable.ic_ime_confirm),
        CHECK_LEVEL(R.drawable.ic_ime_attention),
    }

    private val assistantBadges = ArrayList<LevelListDrawable>(2)
    private var badge = Badge.HOME
    internal val checkLevelOnOpen get() = badge == Badge.CHECK_LEVEL
    private var noticeRevision = 0L
    private val restoreBadge = Runnable { clearSettingsNotice() }
    private lateinit var captions: Map<Int, CharSequence>
    private lateinit var plainBack: String
    private var badgedBackWidth = 0f
    private var badgedHomeWidth = 0f
    private var chatting = false
    private var hand = SuzakuHand.FULL
    private val baseBottom = if (geometry.trimEdges) 0 else paddingBottom
    internal val occupiedHeight get() = (height - (paddingBottom - baseBottom)).coerceAtLeast(0)
    internal var onHandChange: ((View, SuzakuHand) -> Unit)? = null
    private val remeasureInsets = Runnable { if (isAttachedToWindow) requestLayout() }

    private fun reserveNavigationBar(inset: Int) {
        val bottom = baseBottom + inset
        if (paddingBottom == bottom) return
        setPadding(paddingLeft, paddingTop, paddingRight, bottom)
        // The IME may already have been measured with a hidden navigation bar
        // this traversal. A padding change in that pass can shrink the last
        // row instead of growing the window. Reconcile once after the change.
        if (measuredHeight > 0) {
            removeCallbacks(remeasureInsets)
            postOnAnimation(remeasureInsets)
        }
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        // On Android 15 an edge-to-edge IME can be measured before the
        // first local inset dispatch. Size the window correctly on that
        // first pass or the bottom row stays clipped until the first key.
        if (Build.VERSION.SDK_INT >= 35) {
            rootWindowInsets?.let {
                reserveNavigationBar(it.getInsetsIgnoringVisibility(WindowInsets.Type.navigationBars()).bottom)
            }
        }
    }

    override fun onDetachedFromWindow() {
        releasedWord = null
        touching = false
        afterTouch = null
        cancelSwipe()
        removeCallbacks(remeasureInsets)
        clearSettingsNotice()
        super.onDetachedFromWindow()
    }

    override fun onFinishInflate() {
        super.onFinishInflate()
        // Include dynamically attached previews, the writing reader and the assistant.
        excludeContentCapture()
        if (Build.VERSION.SDK_INT >= 30) {
            // Edge-to-edge IME windows can extend underneath the gesture
            // handle and keyboard switcher. Only use unconsumed local insets.
            setOnApplyWindowInsetsListener { _, insets ->
                reserveNavigationBar(insets.getInsets(WindowInsets.Type.navigationBars()).bottom)
                insets
            }
        }
        panel = findViewById(R.id.imePanel)
        drawerContainer = findViewById(R.id.drawerContainer)
        if (geometry.trimEdges) {
            setPadding(paddingLeft, 0, paddingRight, baseBottom)
            drawerContainer.apply {
                setPadding(paddingLeft, 0, paddingRight, 0)
            }
        }
        bubble = findViewById(R.id.compactBubbleShell)
        tools = findViewById(R.id.toolBar)
        expand = findViewById(R.id.candidateExpand)
        expandMore = findViewById(R.id.candidateExpandMore)
        pager = findViewById(R.id.candidatePager)
        previousPage = findViewById(R.id.candidatePrevious)
        nextPage = findViewById(R.id.candidateNext)
        pageNumber = findViewById(R.id.candidatePage)
        handButton = findViewById(R.id.toolHand)
        handButton.setOnClickListener { onHandChange?.invoke(it, hand.next()) }
        handButton.requireContainedTap()
        addHandShortcuts()
        compose = findViewById(R.id.composeBar)
        collapse = findViewById(R.id.toolCollapse)
        candidateBar = findViewById(R.id.candidateBar)
        localCandidates = findViewById(R.id.localCandidates)
        sourceSwitch = findViewById(R.id.smartPause)
        control = findViewById(R.id.toolPanel)
        // The language, assistant and source keys share a 36dp face
        // inside their full-height targets. Candidate ink has its own budget.
        findViewById<Button>(R.id.inputLanguage).apply {
            background = InsetDrawable(context.getDrawable(R.drawable.ime_control_key), px(1), px(6), px(1), px(6))
            setPadding(0, 0, 0, 0)
        }
        control.fitControlLabel(12, minDp = 9, maxDp = 14)
        sourceSwitch.fitControlLabel(13, maxDp = 14)
        findViewById<Button>(R.id.candidateReturn).fitControlLabel(14, minDp = 12, maxDp = 18)
        showMode(R.string.keyboard_local)
        more = findViewById(R.id.toolMore)
        assistant = findViewById(R.id.toolAssistant)
        assistant.fitControlLabel(15, maxDp = 17)
        // Keep the badge and caption centered as one unit on a wide button.
        // A skin rebuild inflates a new dock and retires these three labels.
        captions = listOf(R.string.assistant_home, R.string.assistant_short, R.string.assistant_back)
            .associateWith { label ->
                // A 64dp key still needs a readable action beside the badge.
                val edge = px(if (label == R.string.assistant_short) 19 else 24)
                val symbol = if (label == R.string.assistant_back) {
                    checkNotNull(context.getDrawable(Badge.HOME.icon))
                } else LevelListDrawable().apply {
                    for (kind in Badge.entries) {
                        addLevel(kind.ordinal, kind.ordinal, checkNotNull(context.getDrawable(kind.icon)))
                    }
                    assistantBadges.add(this)
                }
                symbol.setBounds(0, 0, edge, edge)
                SpannableString("\uFFFC " + context.getString(label)).apply {
                    setSpan(GuardianSpan(symbol), 0, 1, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
            }
        // A single-line TextView may wrap the caption off-screen after the
        // badge without reporting an ellipsis. Measure once at the smallest
        // permitted font, including the span and the actual button padding.
        val smallest = TextPaint(assistant.paint).apply { textSize = assistant.autoSizeMinTextSize.toFloat() }
        fun requiredWidth(label: Int) = Layout.getDesiredWidth(captions.getValue(label), smallest) +
            assistant.compoundPaddingLeft + assistant.compoundPaddingRight
        plainBack = context.getString(R.string.assistant_back)
        badgedBackWidth = requiredWidth(R.string.assistant_back)
        badgedHomeWidth = requiredWidth(R.string.assistant_home)
        val inline = geometry.compact || geometry.foldTools
        if (inline) {
            // Leave room for the spelling and suggestion disclosure.
            findViewById<View>(R.id.inputLanguage).layoutParams.width = px(48)
        }
        if (geometry.foldTools) {
            // Keep both paging buttons at full size. The noninteractive
            // counter can use the gap between them, growing for more digits.
            pageNumber.apply {
                minWidth = px(24)
                // XML minWidth also sets View's independent suggested minimum.
                minimumWidth = minWidth
                setPadding(0, 0, 0, 0)
            }
            (findViewById<View>(R.id.candidateStrip).parent as SuzakuCandidateScrollView)
                .setFadingEdgeLength(px(4))
            // A width switch cannot shrink the panel below its minimum.
            // Keep it in More there so the spelling still has room.
            placeShortcuts(inTools = false)
            // Reserve the full grid target. On small screens use the
            // padding between icons as part of each touch area.
            (expandMore.layoutParams as LinearLayout.LayoutParams).apply {
                width = px(48)
                weight = 0f
            }
            for (index in 0 until tools.childCount) {
                val tool = tools.getChildAt(index)
                (tool.layoutParams as LinearLayout.LayoutParams).marginStart = 0
                if (tool !== expandMore) {
                    tool.setPadding(px(6), tool.paddingTop, px(6), tool.paddingBottom)
                }
            }
            more.visibility = VISIBLE
            setToolsVisible(false)
        } else if (geometry.compact) {
            (tools.parent as LinearLayout).removeView(tools)
            (tools.layoutParams as LinearLayout.LayoutParams).topMargin = 0
            compose.addView(tools)
            // In one-handed landscape the inline tools can already share
            // barely 210 dp. Use the candidate row for the fallback action
            // instead of shrinking every toolbar target as letters arrive.
            tools.removeView(expandMore)
            candidateBar.addView(expandMore, candidateBar.indexOfChild(sourceSwitch),
                LinearLayout.LayoutParams(px(48), px(48)))
        }
        if (geometry.sideAssistant) {
            // Install before the first key is bound. Never reparent a live
            // drawer, gesture or InputConnection as the assistant opens.
            panel.removeView(drawerContainer)
            split = LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                isBaselineAligned = false
                addView(drawerContainer, LinearLayout.LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f))
                panel.addView(this, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
            }
        }
    }

    // Keep the preferred height when there is room. After insets and
    // helper rows the parent may offer less. Fit the writing area to that
    // viewport so the bottom of a stroke stays under the writer's finger.
    internal fun inflateDrawers(): SuzakuDrawerViewport =
        (findViewById<ViewStub>(R.id.auxiliaryStub).inflate() as SuzakuDrawerViewport).apply {
            minimumHeight = px(geometry.drawerHeight)
            toolViewport = this
        }

    internal fun mountAssistant(view: View) {
        assistantView = view
        val row = split
        if (row == null) panel.addView(view, 0, LinearLayout.LayoutParams(-1, -2))
        else row.addView(view, if (hand == SuzakuHand.LEFT) -1 else 0, LinearLayout.LayoutParams(0, -1))
    }

    internal fun unmountAssistant(view: View) {
        view.cancelPendingInputEvents()
        (split ?: panel).removeView(view)
        if (assistantView === view) assistantView = null
    }

    private fun addHandShortcuts() {
        val size = px(geometry.handTarget)
        fun shortcut(viewId: Int, icon: Int) = ImageButton(context).apply {
            requireContainedTap()
            id = viewId
            setBackgroundResource(R.drawable.tool_button_bg)
            setImageResource(icon)
            val inset = px(12)
            setPadding(inset, inset, inset, inset)
            layoutParams = LinearLayout.LayoutParams(size, size)
        }
        swapHand = shortcut(R.id.dockSwapHand, R.drawable.ic_ime_left).apply {
            setOnClickListener { source ->
                hand.opposite()?.let { onHandChange?.invoke(source, it) }
            }
        }
        val expand = shortcut(R.id.dockFullWidth, R.drawable.ic_ime_full).apply {
            contentDescription = context.getString(R.string.dock_full_width)
            setOnClickListener { onHandChange?.invoke(it, SuzakuHand.FULL) }
            (layoutParams as LinearLayout.LayoutParams).topMargin = px(8)
        }
        handRail = LinearLayout(context).apply {
            visibility = GONE
            orientation = LinearLayout.VERTICAL
            addView(swapHand)
            addView(expand)
        }
        addView(handRail, LayoutParams(size, LayoutParams.WRAP_CONTENT, Gravity.LEFT or Gravity.CENTER_VERTICAL))
    }

    internal fun setToolsVisible(visible: Boolean, fromMore: Boolean = false) {
        if (!geometry.foldTools) return
        // More can borrow the words, never the mode / panel button.
        // Move only the tools, keeping the live candidate views attached.
        val replace = visible && fromMore &&
            hasExpandedChoices && expandMore.visibility == VISIBLE && candidateBar.isShown
        if (toolsInCandidateRow != replace) {
            val area = findViewById<View>(R.id.candidateArea)
            area.cancelPendingInputEvents()
            tools.cancelPendingInputEvents()
            area.visibility = if (replace) GONE else VISIBLE
            if (replace) {
                panel.removeView(tools)
                candidateBar.addView(tools, candidateBar.indexOfChild(area),
                    LinearLayout.LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))
            } else {
                candidateBar.removeView(tools)
                panel.addView(tools, panel.indexOfChild(candidateBar) + 1,
                    LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
            }
            updateSourceSwitch()
        }
        tools.visibility = if (visible) VISIBLE else GONE
        more.contentDescription = context.getString(if (visible) R.string.hide_tools else R.string.show_tools)
        more.isSelected = visible
        more.setImageResource(if (visible) R.drawable.ic_ime_fold else R.drawable.ic_ime_more)
        more.rotation = if (visible) 180f else 0f
    }

    internal fun restoreCandidateRow() {
        if (toolsInCandidateRow) setToolsVisible(false)
    }

    private fun updateSourceSwitch() {
        // Under 300 dp the extra hand key needs the source switch's space
        // while browsing tools. Closing More must honor the live grant.
        val show = canSwitchSource && !(geometry.handInTools && toolsInCandidateRow)
        if (!show && sourceSwitch.visibility == VISIBLE) sourceSwitch.changeAction()
        setVisibilityIfChanged(sourceSwitch, if (show) VISIBLE else GONE)
    }

    internal fun dock(next: SuzakuHand) {
        hand = next
        val left = hand == SuzakuHand.LEFT
        val surface = assistantView
        if (surface != null) split?.let { row ->
            row.bringChildToFront(if (left) surface else drawerContainer)
        }
        (panel.layoutParams as LayoutParams).gravity = if (left) Gravity.LEFT else Gravity.RIGHT
        (bubble.layoutParams as LayoutParams).gravity = if (left) Gravity.LEFT else Gravity.RIGHT
        // The page controls follow the thumb. Never mirror the spelling, the
        // candidate order or the physical QWERTY rows with the system locale.
        if ((localCandidates.indexOfChild(pager) == 0) != left) {
            localCandidates.removeView(pager)
            localCandidates.addView(pager, if (left) 0 else -1)
            candidateBar.removeView(control)
            candidateBar.removeView(sourceSwitch)
            candidateBar.addView(control, if (left) -1 else 0)
            candidateBar.addView(sourceSwitch, if (left) 0 else -1)
        }
        handButton.setImageResource(if (hand == SuzakuHand.FULL) R.drawable.ic_ime_full else R.drawable.ic_ime_left)
        handButton.scaleX = if (hand == SuzakuHand.RIGHT) -1f else 1f
        handButton.contentDescription = context.getString(when (hand) {
            SuzakuHand.FULL -> R.string.hand_full
            SuzakuHand.LEFT -> R.string.hand_left
            SuzakuHand.RIGHT -> R.string.hand_right
        })
        swapHand.scaleX = if (left) -1f else 1f
        swapHand.contentDescription = context.getString(if (left) R.string.dock_right else R.string.dock_left)
        requestLayout()
    }

    private fun placeShortcuts(inTools: Boolean) {
        for (button in listOf(handButton, collapse)) {
            if (button === handButton && geometry.handInTools) continue
            (button.parent as LinearLayout).removeView(button)
            val params = if (inTools) LinearLayout.LayoutParams(0, px(48), 1f)
                else LinearLayout.LayoutParams(px(48), px(48))
            (if (inTools) tools else compose).addView(button, params)
        }
    }

    // Both sources use the same viewport, with the two controls anchored to
    // its edges. A reply, a retry or a source change never grows the keyboard.
    internal fun showCandidateSource(ai: Boolean, canSwitch: Boolean, action: Int, hybrid: Boolean) {
        localCandidates.visibility = if (ai && !hybrid) GONE else VISIBLE
        canSwitchSource = canSwitch
        updateSourceSwitch()
        if (!canSwitch) return
        val notice = action == R.string.smart_start_protected || action == R.string.smart_write_local
        sourceSwitch.isClickable = !notice
        if (sourceSwitch.tag != action) {
            sourceSwitch.changeAction()
            sourceSwitch.tag = action
            // The mode can still be active with no eligible AI text yet.
            val offersLocal = ai || action == R.string.smart_pause
            sourceSwitch.setText(when {
                action == R.string.smart_start_protected -> R.string.smart_next_spelling
                action == R.string.smart_write_local -> R.string.smart_local_now
                offersLocal -> R.string.smart_switch_local
                action == R.string.hybrid_resume -> R.string.hybrid_short
                action == R.string.smart_try_description -> R.string.smart_try_short
                else -> R.string.smart_switch_ai
            })
            sourceSwitch.accessibilityLiveRegion = if (notice) ACCESSIBILITY_LIVE_REGION_POLITE
                else ACCESSIBILITY_LIVE_REGION_NONE
            sourceSwitch.contentDescription = context.getString(action)
            when {
                notice -> sourceSwitch.background = null
                offersLocal -> sourceSwitch.setBackgroundResource(R.drawable.ime_tool)
                else -> sourceSwitch.background = InsetDrawable(context.getDrawable(R.drawable.candidate_chip_selected),
                    px(1), px(6), px(1), px(6))
            }
            // Give a two-line localized action the space of the decorative icon.
            val twoLines = '\n' in sourceSwitch.text
            sourceSwitch.maxLines = if (twoLines) 2 else 1
            val icon = if (twoLines) null else context.getDrawable(
                if (offersLocal) R.drawable.ic_ime_source else R.drawable.ic_smart_spark,
            )?.apply { setBounds(0, 0, px(12), px(12)) }
            sourceSwitch.setCompoundDrawables(null, icon, null, null)
            // At double text size the two CJK lines can need 32 dp.
            val vertical = px(if (notice) 6 else 9)
            sourceSwitch.setPadding(px(5), vertical, px(5), vertical)
        }
    }

    internal fun showPageCount(pages: Int) {
        pageCount = pages
        updatePageLayout()
    }

    // Two pages have exactly one legal direction. Give it the whole
    // square with the counter inside, leaving the row for the words.
    private fun updatePageLayout() {
        // A pull or a tap already opens all suggestions. Keep explicit page
        // controls only in surfaces without a grid, such as the inline editor.
        val visible = pageCount > 1 && !hasExpandedChoices
        setVisibilityIfChanged(pager, if (visible) VISIBLE else GONE)
        if (!visible) return
        val stack = pageCount == 2
        if (!stack && !stackedPage) return
        previousPage.visibility = if (stack && !previousPage.isEnabled) GONE else VISIBLE
        nextPage.visibility = if (stack && !nextPage.isEnabled) GONE else VISIBLE
        if (stackedPage == stack) return
        stackedPage = stack
        val width = resources.getDimensionPixelSize(R.dimen.candidate_touch_height)
        // Shift both faces up together if the counter needs more than
        // the usual 28 dp at large text sizes. Keep one 48 dp hit area.
        val normal = if (stack) px(20) else 0
        val lift = if (stack) (pageNumber.lineHeight + px(1) - (width - normal)).coerceIn(0, px(4)) else 0
        val offset = normal + lift
        // The previous arrow is the same drawable rotated by 180 degrees.
        previousPage.setPadding(0, offset, 0, 0)
        nextPage.setPadding(0, 0, 0, offset)
        val side = if (stack) 0 else width
        (pageNumber.layoutParams as LayoutParams).setMargins(side, 0, side, 0)
        pageNumber.setPadding(0, normal - lift, 0, 0)
        pager.requestLayout()
    }

    internal fun showMode(label: Int, tier: Int = 0) {
        if (label == modeLabel && tier == modeTier) return
        modeLabel = label
        modeTier = tier
        val caption = if (tier == 0) context.getString(label) else context.getString(label, context.getString(tier))
        control.text = caption
        control.contentDescription = context.getString(R.string.keyboard_panel, caption.replace('\n', ' '))
        control.setBackgroundResource(when (label) {
            R.string.keyboard_request, R.string.keyboard_chat_busy -> R.drawable.ime_choice
            else -> R.drawable.ime_tool
        })
    }

    internal fun showCandidateBar(visible: Boolean) {
        candidateBar.visibility = if (visible) VISIBLE else GONE
    }

    // The settings write may finish after the same dock was used for a
    // different field or a new visit to the assistant. Typing is fine.
    internal fun pendingLevelNotice(label: Int): (Boolean) -> Unit {
        val visit = ++noticeRevision
        return { saved ->
            if (visit == noticeRevision && isAttachedToWindow && isShown) {
                // The keyboard can have a different locale from the service.
                val message = if (saved) R.string.tune_applied else R.string.tune_unconfirmed
                showSettingsNotice(if (saved) Badge.SAVED else Badge.CHECK_LEVEL,
                    context.getString(message, context.getString(label)))
            }
        }
    }

    // A floating notice can obscure the first swipe over the next word.
    // Swap just the existing emblem, keeping the action, label and bounds.
    internal fun showSettingsSaved() =
        showSettingsNotice(Badge.SAVED, context.getString(R.string.keyboard_change_saved))

    private fun setAssistantBadge(value: Badge) {
        badge = value
        assistantBadges.forEach { it.level = value.ordinal }
        assistant.invalidate()
    }

    private fun showSettingsNotice(value: Badge, detail: String) {
        noticeRevision++
        if (chatting || assistant.visibility != VISIBLE) return
        setAssistantBadge(value)
        assistant.accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
        assistant.contentDescription = context.getString(R.string.assistant_home) + " · " + detail
        removeCallbacks(restoreBadge)
        // After a conflict the user can finish typing first. Opening the
        // assistant in this field checks the latest level and clears the badge.
        if (checkLevelOnOpen) return
        val duration = context.getSystemService(AccessibilityManager::class.java)
            ?.getRecommendedTimeoutMillis(2000, AccessibilityManager.FLAG_CONTENT_ICONS) ?: 2000
        postDelayed(restoreBadge, duration.toLong())
    }

    internal fun clearSettingsNotice() {
        noticeRevision++ // Also retire a save that has not drawn its check yet.
        if (badge == Badge.HOME) return
        removeCallbacks(restoreBadge)
        setAssistantBadge(Badge.HOME)
        assistant.accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_NONE
        assistant.contentDescription = context.getString(R.string.assistant_home)
    }

    internal fun showAssistant(available: Boolean, open: Boolean) {
        if (!available || open) clearSettingsNotice()
        if (chatting != open && geometry.foldTools) placeShortcuts(inTools = open)
        assistant.visibility = if (available) VISIBLE else GONE
        if (chatting != open) {
            chatting = open
            assistant.contentDescription = context.getString(if (open) R.string.assistant_close else R.string.assistant_home)
            requestLayout()
        }
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val available = (MeasureSpec.getSize(widthMeasureSpec) - paddingLeft - paddingRight).coerceAtLeast(0)
        val dpWidth = (available / resources.displayMetrics.density).roundToInt()
        val alongside = split != null && assistantView?.visibility == VISIBLE
        val width = if (alongside) dpWidth else geometry.panelWidth(dpWidth, hand)
        if (alongside) {
            val view = checkNotNull(assistantView)
            val typing = drawerContainer.visibility == VISIBLE
            view.layoutParams.width = if (typing) px(geometry.assistantWidth(width, hand)) else LayoutParams.MATCH_PARENT
            view.layoutParams.height = if (typing) LayoutParams.MATCH_PARENT else px(geometry.drawerHeight)
        }
        panel.layoutParams.width = if (width == dpWidth) LayoutParams.MATCH_PARENT else px(width)
        val railLeft = if (alongside) null else geometry.handRailLeft(dpWidth, hand)
        if (railLeft != null && panel.visibility == VISIBLE && bubble.visibility == GONE) {
            (handRail.layoutParams as LayoutParams).leftMargin = px(railLeft)
            handRail.visibility = VISIBLE
        } else {
            handRail.visibility = GONE
        }
        // The language and assistant keys are fixed. Only the preview gets
        // flexible space. Paging and spelling must never move a pressed key.
        // A 1080 px phone at 420 dpi has about 411 dp. Keep a readable
        // assistant name there without paying the full tablet width.
        val phoneLabel = !geometry.compact && width in 390..415 && badgedHomeWidth <= px(110)
        val fullLabel = phoneLabel || width >= 500 || (!geometry.compact && width >= 416)
        val preferred = when {
            assistant.visibility == GONE -> 0
            phoneLabel -> if (badgedHomeWidth <= px(88)) 94 else 110
            fullLabel -> 130
            width >= 344 -> 72
            else -> 64
        }
        val minimum = if (fullLabel) ceil(badgedHomeWidth / resources.displayMetrics.density).toInt() else 64
        val buttonWidth = geometry.assistantKeyWidth(width, preferred, minimum)
        val buttonPixels = px(buttonWidth)
        assistant.layoutParams.width = buttonPixels
        // Never crowd the draft or move the controls at either end. A pull
        // on the strip works even when the icon lives inside More.
        val besideDraft = hasExpandedChoices && geometry.inlineExpansion(width, buttonWidth)
        setVisibilityIfChanged(expand, if (besideDraft) VISIBLE else GONE)
        setVisibilityIfChanged(expandMore, if (hasExpandedChoices && !besideDraft) VISIBLE else GONE)
        // Keep the panel target fixed while the pager comes and goes.
        val shortLandscape = geometry.compact && !geometry.foldTools && width < 400
        val narrowPanel = width < 356 && geometry.foldTools || shortLandscape
        // Both targets stay at least 48dp. Use only the mode and tier
        // labels on very narrow strips, independent of the current answer.
        val plain = narrowPanel && (wordsFirst || width < 336 || shortLandscape)
        if (plainControl != plain) {
            plainControl = plain
            control.setCompoundDrawablesRelativeWithIntrinsicBounds(if (plain) 0 else R.drawable.ic_ime_panel, 0, 0, 0)
            val margin = if (plain) 0 else px(2)
            (control.layoutParams as LinearLayout.LayoutParams).setMargins(margin, 0, margin, 0)
        }
        val inset = px(when {
            plain -> 0
            narrowPanel -> 1
            else -> 3
        })
        if (candidateBar.paddingLeft != inset) candidateBar.setPadding(inset, 0, inset, 0)
        control.layoutParams.width = px(when {
            plain -> 48
            narrowPanel -> 60
            else -> 72
        })
        sourceSwitch.layoutParams.width = px(if (narrowPanel) 48 else 52)
        val caption = when {
            chatting && buttonPixels < badgedBackWidth -> plainBack
            chatting -> captions.getValue(R.string.assistant_back)
            fullLabel && buttonPixels >= badgedHomeWidth -> captions.getValue(R.string.assistant_home)
            else -> captions.getValue(R.string.assistant_short)
        }
        if (assistant.tag !== caption) {
            assistant.tag = caption
            assistant.text = caption
        }
        if (geometry.compact && !geometry.foldTools) {
            tools.layoutParams.width = px((width - 100 - buttonWidth).coerceIn(0, 286))
        }
        // The framework may offer the previous IME height again. Reserve
        // the editor line against the window once, never against that offer.
        val stacked = !alongside && assistantView?.visibility == VISIBLE && panel.visibility == VISIBLE &&
            drawerContainer.visibility == VISIBLE &&
            findViewById<View>(R.id.keyboardDrawer).visibility == VISIBLE
        val dictating = toolViewport?.pinnedDrawer != null && panel.visibility == VISIBLE &&
            drawerContainer.visibility == VISIBLE
        val heightSpec = if ((stacked || dictating) && MeasureSpec.getMode(heightMeasureSpec) == MeasureSpec.AT_MOST) {
            val config = resources.configuration
            // Edge-to-edge includes the status bar in screenHeightDp.
            // This bottom window can report no top inset while the editor
            // still starts below that bar. Keep a standard bar in reserve.
            val top = if (Build.VERSION.SDK_INT >= 35) {
                val bars = WindowInsets.Type.statusBars() or WindowInsets.Type.displayCutout()
                maxOf(px(24), rootWindowInsets?.getInsetsIgnoringVisibility(bars)?.top ?: 0)
            } else 0
            val budget = px(config.screenHeightDp - geometry.editorReserve(config.fontScale, dictating)) - top
            // Keep the command row and five short key rows, or the expanded
            // toolbar and enough space for dictation with its actions.
            val minimum = if (dictating) geometry.dictationFloor else 200 + 5 * 30
            val cap = maxOf(budget, px(minimum) + paddingBottom)
            MeasureSpec.makeMeasureSpec(minOf(MeasureSpec.getSize(heightMeasureSpec), cap), MeasureSpec.AT_MOST)
        } else heightMeasureSpec
        super.onMeasure(widthMeasureSpec, heightSpec)
        if (foldedPosition != null && panel.visibility == GONE) {
            // Keep a stable coordinate space as the thumb moves. The IME
            // exposes only the bubble rectangle to Android's touch dispatcher.
            val room = px((resources.configuration.screenHeightDp - 32).coerceAtLeast(64))
            setMeasuredDimension(measuredWidth, resolveSize(room, heightMeasureSpec))
        }
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        val anchor = foldedPosition ?: return
        if (panel.visibility != GONE || bubble.visibility != VISIBLE) return
        val bounds = foldedBounds
        val x = paddingLeft + bounds.left(anchor)
        val y = paddingTop + bounds.top(anchor)
        bubble.layout(x, y, x + bubble.measuredWidth, y + bubble.measuredHeight)
    }

    private fun px(dp: Int) = (dp * resources.displayMetrics.density).roundToInt()
}
