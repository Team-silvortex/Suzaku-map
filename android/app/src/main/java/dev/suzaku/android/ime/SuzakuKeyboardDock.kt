package dev.suzaku.android.ime

import android.content.Context
import android.util.AttributeSet
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import kotlin.math.roundToInt

/** Sizes the entire keyboard, including suggestions, against the actual IME window. */
class SuzakuKeyboardDock(context: Context, attrs: AttributeSet?) : FrameLayout(context, attrs) {
    internal val geometry = SuzakuKeyboardGeometry(
        resources.configuration.screenHeightDp,
        resources.configuration.smallestScreenWidthDp,
    )
    private lateinit var panel: View
    private lateinit var bubble: View
    private lateinit var tools: LinearLayout
    private lateinit var pager: View
    private lateinit var pagerBar: LinearLayout
    private lateinit var handButton: ImageButton
    private lateinit var handRail: LinearLayout
    private lateinit var swapHand: ImageButton
    private lateinit var more: ImageButton
    private var hand = SuzakuHand.FULL
    internal var onHandChange: ((View, SuzakuHand) -> Unit)? = null

    override fun onFinishInflate() {
        super.onFinishInflate()
        panel = findViewById(R.id.imePanel)
        bubble = findViewById(R.id.compactBubbleShell)
        tools = findViewById(R.id.toolBar)
        pager = findViewById(R.id.candidatePager)
        handButton = findViewById(R.id.toolHand)
        handButton.setOnClickListener { onHandChange?.invoke(it, hand.next()) }
        addHandShortcuts()
        val compose = findViewById<LinearLayout>(R.id.composeBar)
        more = findViewById(R.id.toolMore)
        val inline = geometry.compact || geometry.foldTools
        pagerBar = if (inline) findViewById(R.id.candidateBar) else compose
        if (inline) {
            // Two rows instead of three. Keep both candidate gestures and
            // explicit page controls available without a fullscreen editor.
            findViewById<View>(R.id.inputLanguage).layoutParams.width = px(44)
            compose.removeView(pager)
            pagerBar.addView(pager)
        }
        if (geometry.foldTools) {
            // Keep the width and fold controls within thumb reach, even
            // when the auxiliary actions are tucked away on a small phone.
            for (button in listOf(handButton, findViewById<ImageButton>(R.id.toolCollapse))) {
                tools.removeView(button)
                compose.addView(button, LinearLayout.LayoutParams(px(44), px(44)).apply {
                    marginStart = px(4)
                })
            }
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
        if ((pagerBar.indexOfChild(pager) == 0) != left) {
            pagerBar.removeView(pager)
            pagerBar.addView(pager, if (left) 0 else -1)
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
        if (geometry.compact) {
            tools.layoutParams.width = px((width - 96).coerceIn(0, 286))
        }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    private fun px(dp: Int) = (dp * resources.displayMetrics.density).roundToInt()
}
