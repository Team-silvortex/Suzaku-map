package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Paint
import android.graphics.drawable.Drawable
import android.os.Build
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.TextPaint
import android.text.style.ImageSpan
import android.util.AttributeSet
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.TextView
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
    internal val geometry = SuzakuKeyboardGeometry(
        resources.configuration.screenHeightDp,
        resources.configuration.smallestScreenWidthDp,
    )
    private lateinit var panel: View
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
    private lateinit var pager: View
    private lateinit var candidateBar: LinearLayout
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
    private lateinit var captions: Map<Int, CharSequence>
    private lateinit var plainBack: String
    private var badgedBackWidth = 0f
    private var badgedHomeWidth = 0f
    private var chatting = false
    private var hand = SuzakuHand.FULL
    private val baseBottom = paddingBottom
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
        removeCallbacks(remeasureInsets)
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
        bubble = findViewById(R.id.compactBubbleShell)
        tools = findViewById(R.id.toolBar)
        pager = findViewById(R.id.candidatePager)
        handButton = findViewById(R.id.toolHand)
        handButton.setOnClickListener { onHandChange?.invoke(it, hand.next()) }
        addHandShortcuts()
        compose = findViewById(R.id.composeBar)
        collapse = findViewById(R.id.toolCollapse)
        candidateBar = findViewById(R.id.candidateBar)
        control = findViewById(R.id.toolPanel)
        showMode(R.string.keyboard_local)
        more = findViewById(R.id.toolMore)
        assistant = findViewById(R.id.toolAssistant)
        // Keep the badge and caption centered as one unit on a wide button.
        // A skin rebuild inflates a new dock and retires these three labels.
        val symbol = checkNotNull(context.getDrawable(R.drawable.assistant_emblem)).apply {
            setBounds(0, 0, px(24), px(24))
        }
        captions = listOf(R.string.assistant_home, R.string.assistant_short, R.string.assistant_back)
            .associateWith { label ->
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
            // Two rows instead of three. Keep both candidate gestures and
            // explicit page controls available without a fullscreen editor.
            findViewById<View>(R.id.inputLanguage).layoutParams.width = px(44)
        }
        if (geometry.foldTools) {
            // Keep both paging buttons at full size. The noninteractive
            // counter can use the gap between them, growing for more digits.
            findViewById<TextView>(R.id.candidatePage).apply {
                minWidth = px(24)
                // XML minWidth also sets View's independent suggested minimum.
                minimumWidth = minWidth
                setPadding(0, 0, 0, 0)
            }
            (findViewById<View>(R.id.candidateStrip).parent as SuzakuCandidateScrollView)
                .setFadingEdgeLength(px(4))
            // Keep the width and fold controls within thumb reach, even
            // when the auxiliary actions are tucked away on a small phone.
            placeShortcuts(inTools = false)
            more.visibility = VISIBLE
            setToolsVisible(false)
        } else if (geometry.compact) {
            (tools.parent as LinearLayout).removeView(tools)
            (tools.layoutParams as LinearLayout.LayoutParams).topMargin = 0
            compose.addView(tools)
        }
        findViewById<View>(R.id.auxiliaryStub).layoutParams.height = px(geometry.drawerHeight)
    }

    private fun addHandShortcuts() {
        val size = px(geometry.handTarget)
        fun shortcut(viewId: Int, icon: Int) = ImageButton(context).apply {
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

    internal fun setToolsVisible(visible: Boolean) {
        if (!geometry.foldTools) return
        tools.visibility = if (visible) VISIBLE else GONE
        more.contentDescription = context.getString(if (visible) R.string.hide_tools else R.string.show_tools)
        more.isSelected = visible
        more.setImageResource(if (visible) R.drawable.ic_ime_fold else R.drawable.ic_ime_more)
        more.rotation = if (visible) 180f else 0f
    }

    internal fun dock(next: SuzakuHand) {
        hand = next
        val left = hand == SuzakuHand.LEFT
        (panel.layoutParams as LayoutParams).gravity = if (left) Gravity.LEFT else Gravity.RIGHT
        (bubble.layoutParams as LayoutParams).gravity = if (left) Gravity.LEFT else Gravity.RIGHT
        // The page controls follow the thumb. Never mirror the spelling, the
        // candidate order or the physical QWERTY rows with the system locale.
        if ((candidateBar.indexOfChild(pager) == 0) != left) {
            candidateBar.removeView(pager)
            candidateBar.addView(pager, if (left) 0 else -1)
            if (control.parent === candidateBar) {
                candidateBar.removeView(control)
                candidateBar.addView(control, if (left) -1 else 0)
            }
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
            (button.parent as LinearLayout).removeView(button)
            val params = if (inTools) LinearLayout.LayoutParams(0, px(40), 1f)
                else LinearLayout.LayoutParams(px(44), px(44))
            params.marginStart = px(4)
            (if (inTools) tools else compose).addView(button, params)
        }
    }

    // Share the smart rail when present, leaving the entire local candidate
    // row available. The control never moves when a response arrives.
    internal fun placeControl(smartRow: LinearLayout?) {
        val target = smartRow ?: candidateBar
        if (control.parent === target) return
        (control.parent as LinearLayout).removeView(control)
        target.addView(control, if (smartRow == null && hand == SuzakuHand.LEFT) -1 else 0)
    }

    internal fun showMode(label: Int, tier: Int = 0) {
        if (label == modeLabel && tier == modeTier) return
        modeLabel = label
        modeTier = tier
        val caption = if (tier == 0) context.getString(label) else context.getString(label, context.getString(tier))
        control.text = caption
        control.contentDescription = context.getString(R.string.keyboard_panel, caption.replace('\n', ' '))
        control.setBackgroundResource(when (label) {
            R.string.keyboard_request, R.string.keyboard_chat_busy -> R.drawable.candidate_chip_primary
            else -> R.drawable.tool_button_bg
        })
    }

    internal fun showCandidateBar(visible: Boolean) {
        candidateBar.visibility = if (visible) VISIBLE else GONE
    }

    internal fun showAssistant(available: Boolean, open: Boolean) {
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
        val width = geometry.panelWidth(dpWidth, hand)
        panel.layoutParams.width = if (width == dpWidth) LayoutParams.MATCH_PARENT else px(width)
        val railLeft = geometry.handRailLeft(dpWidth, hand)
        if (railLeft != null && panel.visibility == VISIBLE && bubble.visibility == GONE) {
            (handRail.layoutParams as LayoutParams).leftMargin = px(railLeft)
            handRail.visibility = VISIBLE
        } else {
            handRail.visibility = GONE
        }
        // The language and assistant keys are fixed. Only the preview gets
        // flexible space. Paging and spelling must never move a pressed key.
        val fullLabel = width >= 500 || (!geometry.compact && width >= 416)
        val buttonWidth = when {
            assistant.visibility == GONE -> 0
            fullLabel -> 130
            width >= 344 -> 72
            else -> 64
        }
        val buttonPixels = px(buttonWidth)
        assistant.layoutParams.width = buttonPixels
        // Keep the panel target fixed while the pager comes and goes.
        // The dedicated smart row needs the full width for its tier label.
        val narrowPanel = width < 344 && geometry.foldTools && control.parent === candidateBar
        control.layoutParams.width = px(if (narrowPanel) 60 else 72)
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
        if (geometry.compact) {
            tools.layoutParams.width = px((width - 100 - buttonWidth).coerceIn(0, 286))
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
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
