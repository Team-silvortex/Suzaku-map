package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Paint
import android.graphics.drawable.Drawable
import android.os.Build
import android.text.SpannableString
import android.text.Spanned
import android.text.style.ImageSpan
import android.util.AttributeSet
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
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
    private lateinit var compose: LinearLayout
    private lateinit var collapse: ImageButton
    private lateinit var handButton: ImageButton
    private lateinit var handRail: LinearLayout
    private lateinit var swapHand: ImageButton
    private lateinit var more: ImageButton
    private lateinit var assistant: Button
    private lateinit var captions: Map<Int, CharSequence>
    private var chatting = false
    private var hand = SuzakuHand.FULL
    private val baseBottom = paddingBottom
    internal val occupiedHeight get() = (height - (paddingBottom - baseBottom)).coerceAtLeast(0)
    internal var onHandChange: ((View, SuzakuHand) -> Unit)? = null

    private fun reserveNavigationBar(inset: Int) {
        val bottom = baseBottom + inset
        if (paddingBottom != bottom) setPadding(paddingLeft, paddingTop, paddingRight, bottom)
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        // On Android 15 an edge-to-edge IME can be measured before the
        // first local inset dispatch. Size the window correctly on that
        // first pass or the bottom row stays clipped until the first key.
        if (Build.VERSION.SDK_INT >= 35) {
            rootWindowInsets?.let { reserveNavigationBar(it.getInsets(WindowInsets.Type.navigationBars()).bottom) }
        }
    }

    override fun onFinishInflate() {
        super.onFinishInflate()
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
        val inline = geometry.compact || geometry.foldTools
        if (inline) {
            // Two rows instead of three. Keep both candidate gestures and
            // explicit page controls available without a fullscreen editor.
            findViewById<View>(R.id.inputLanguage).layoutParams.width = px(44)
        }
        if (geometry.foldTools) {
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
        val label = when {
            chatting -> R.string.assistant_back
            fullLabel -> R.string.assistant_home
            else -> R.string.assistant_short
        }
        if (assistant.tag != label) {
            assistant.tag = label
            assistant.text = captions.getValue(label)
        }
        val buttonWidth = when {
            assistant.visibility == GONE -> 0
            fullLabel -> 130
            width >= 344 -> 72
            else -> 64
        }
        assistant.layoutParams.width = px(buttonWidth)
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
