package dev.suzaku.android.ime

import android.graphics.Rect
import android.text.Layout
import android.text.TextUtils
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.roundToInt

/** One dock's folded and expanded views share the same immutable offer.
 * The service owns the editor. The grid owns no draft, jobs or connections. */
internal class SuzakuCandidateGrid(
    private val dock: SuzakuKeyboardDock,
    private val read: (FanSource) -> List<ExpandedChoice>,
    private val choose: (FanSource, ExpandedChoice, Boolean) -> Unit,
    private val feedback: (View) -> Unit,
) {
    private class CandidateScroll(dock: SuzakuKeyboardDock) : ScrollView(dock.context) {
        private val slop = ViewConfiguration.get(context).scaledTouchSlop
        private var pressedY: Int? = null

        override fun shouldDelayChildPressedState() = false

        override fun onInterceptTouchEvent(event: MotionEvent): Boolean {
            val intercepted = super.onInterceptTouchEvent(event)
            when {
                event.pointerCount != 1 -> pressedY = null
                event.actionMasked == MotionEvent.ACTION_DOWN -> pressedY = if (intercepted) null else event.y.toInt()
                event.actionMasked != MotionEvent.ACTION_MOVE -> pressedY = null
                intercepted -> {
                    // ScrollView starts measuring from the move that cancels
                    // the tile. Android can deliver the entire drag in that
                    // one move. Account for the distance beyond touch slop
                    // once, then let ScrollView handle the rest and any fling.
                    val from = pressedY ?: return true
                    pressedY = null
                    val dy = from - event.y.toInt()
                    scrollBy(0, dy - dy.coerceIn(-slop, slop))
                }
                event.historySize > 0 -> {
                    // A finger may have crossed slop and come back inside the
                    // same tile in one batch. Cancel the tap as ScrollView does
                    // for separate moves, without adding any net travel.
                    val from = pressedY ?: return false
                    val crossed = (0 until event.historySize).any { abs(event.getHistoricalY(it).toInt() - from) > slop }
                    if (crossed && (canScrollVertically(-1) || canScrollVertically(1))) {
                        pressedY = null
                        return true
                    }
                }
            }
            return intercepted
        }
    }

    private val strip = dock.findViewById<SuzakuCandidateViewport>(R.id.candidateArea)
    private val back = dock.findViewById<Button>(R.id.candidateReturn)
    private val keys = dock.findViewById<View>(R.id.keyboardDrawer)
    private val drawer = dock.findViewById<FrameLayout>(R.id.drawerContainer)
    private val buttons = listOf(R.id.candidateExpand, R.id.candidateExpandMore)
        .map { dock.findViewById<ImageButton>(it) }
    private val actions = buttons + back
    private var offered: FanSource? = null
    private var board: ScrollView? = null
    val open get() = board != null

    private fun px(dp: Int) = (dp * dock.resources.displayMetrics.density).roundToInt()

    init {
        back.setOnClickListener {
            if (it.isShown && open) {
                feedback(it)
                close()
            }
        }
        for (button in buttons) button.setOnClickListener {
            if (it.isShown && it.isAttachedToWindow) {
                if (open) {
                    feedback(it)
                    close()
                } else expand()
            }
        }
    }

    fun offer(source: FanSource?) {
        if (offered === source) return
        dock.restoreCandidateRow()
        // Retire pending taps on each edit. Rebind the icons only when the
        // grid actually opens or closes, never once per typed character.
        if (open) close() else resetButtons(redraw = false)
        offered = source
        dock.hasExpandedChoices = source != null
        strip.onPull = if (source == null) null else { { if (source === offered) expand() } }
    }

    private fun resetButtons(redraw: Boolean = true) {
        for (view in actions) {
            view.cancelPendingInputEvents()
            view.isPressed = false
            view.requireContainedTap()
        }
        if (!redraw) return
        for (button in buttons) {
            button.contentDescription = dock.context.getString(
                if (open) R.string.candidate_return else R.string.candidate_expand,
            )
            button.setImageResource(if (open) R.drawable.ic_ime_keyboard else R.drawable.ic_ime_candidates)
        }
    }

    fun close() {
        val old = board ?: return
        board = null
        old.cancelPendingInputEvents()
        drawer.removeView(old)
        if (keys.visibility == View.INVISIBLE) keys.visibility = View.VISIBLE
        strip.visibility = View.VISIBLE
        back.visibility = View.GONE
        resetButtons()
    }

    private fun expand() {
        val source = offered ?: return
        dock.restoreCandidateRow()
        if (open || !strip.isShown || !keys.isShown || keys.width <= 0 || keys.height <= 0) return
        val entries = read(source)
        if (entries.isEmpty() || source !== offered || !keys.isShown) return
        val pane = CandidateScroll(dock).apply {
            id = R.id.candidateGrid
            // Edge feedback can intercept the next tap even after the
            // list has returned to rest. Keep normal drags and flings.
            overScrollMode = View.OVER_SCROLL_NEVER
            filterTouchesWhenObscured = true
            isSaveEnabled = false
            isMotionEventSplittingEnabled = false
            addView(tiles(source, entries, keys.width))
        }
        board = pane
        // INVISIBLE keeps the exact live key geometry, including a number
        // row, hand layout, large type, gesture insets and short landscape.
        keys.visibility = View.INVISIBLE
        strip.visibility = View.GONE
        back.visibility = View.VISIBLE
        drawer.addView(pane, FrameLayout.LayoutParams(MATCH_PARENT, keys.height))
        resetButtons()
        feedback(dock)
    }

    private fun tiles(source: FanSource, entries: List<ExpandedChoice>, width: Int): LinearLayout {
        val rows = LinearLayout(dock.context).apply { orientation = LinearLayout.VERTICAL }
        val gap = px(3)
        val target = px(48)
        val capacity = keys.height / target
        // Fit as many entire touch targets as the drawer can show before
        // scrolling. Never borrow space by shrinking a key.
        val rowGap = if (capacity < 2) gap else minOf(gap, (keys.height % target) / (capacity - 1))
        val contact = SuzakuCandidateTouch { it as TextView }
        var line = LinearLayout(dock.context)
        var used = 0
        for ((index, entry) in entries.withIndex()) {
            val word = object : TextView(dock.context) {
                override fun onCancelPendingInputEvents() {
                    super.onCancelPendingInputEvents()
                    isPressed = false
                }
            }.apply {
                text = entry.label
                sizeCandidateLabel(17f)
                includeFontPadding = false
                gravity = Gravity.CENTER
                maxLines = if (entry.preview) 2 else 1
                ellipsize = TextUtils.TruncateAt.END
                isFocusable = true
                isSaveEnabled = false
                // The strip tint has vertical insets. On large CJK fonts it
                // can leave less room than the first glyph's fallback descent.
                setBackgroundResource(if (index == 0) R.drawable.ime_control_key else R.drawable.gboard_key_bg)
                setPadding(px(7), 0, px(7), 0)
                setTextColor(context.skinColor(if (index == 0 || entry.step != null) R.attr.skinStrong else R.attr.skinInk))
                if (entry.step != null) {
                    contentDescription = resources.getString(R.string.candidate_segment, entry.label, entry.step.remaining)
                } else if (entry.preview) {
                    compoundDrawablePadding = px(5)
                    setCompoundDrawablesRelativeWithIntrinsicBounds(0, 0, R.drawable.ic_ime_fan, 0)
                    contentDescription = resources.getString(R.string.fan_preview, entry.label)
                }
                if (source is CandidateRenderState && entry.source is SmartChoices && entry.step == null) {
                    compoundDrawablePadding = px(4)
                    val star = checkNotNull(context.getDrawable(R.drawable.ic_smart_spark)).mutate()
                    star.setBounds(0, 0, px(15), px(15))
                    setCompoundDrawablesRelative(star, null, compoundDrawablesRelative[2], null)
                    contentDescription = resources.getString(R.string.hybrid_item, contentDescription ?: entry.label)
                }
                requireContainedTap(contact::observe)
                setOnClickListener {
                    if (offered !== source || !isShown || !isAttachedToWindow || board !== rows.parent) return@setOnClickListener
                    val clipped = contact.needsReview(this) || !showsWholeLine()
                    if (entry.step != null && clipped) {
                        requestRectangleOnScreen(Rect(0, 0, this.width, height), true)
                        return@setOnClickListener
                    }
                    close()
                    choose(source, entry, entry.preview || clipped)
                }
            }
            // Relative drawables are unresolved until attachment on older
            // Android. Count their actual bounds before packing the row.
            val icons = word.compoundDrawablesRelative.filterNotNull().sumOf {
                it.bounds.width() + word.compoundDrawablePadding
            }
            val desired = ceil(Layout.getDesiredWidth(word.text, word.paint)).toInt() +
                word.paddingLeft + word.paddingRight + icons + px(4)
            val size = maxOf(desired, px(52)).coerceAtMost(width)
            if (used == 0 || used + gap + size > width) {
                line = LinearLayout(dock.context).apply {
                    isBaselineAligned = false
                    isMotionEventSplittingEnabled = false
                }
                rows.addView(line, LinearLayout.LayoutParams(MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
                    if (used != 0) topMargin = rowGap
                })
                used = 0
            }
            if (entry.step != null && desired > width) {
                word.setAutoSizeTextTypeUniformWithConfiguration(px(12), word.textSize.roundToInt(), 1,
                    android.util.TypedValue.COMPLEX_UNIT_PX)
            }
            val lines = if (entry.preview && desired > width) 2 else 1
            // A full-width preview has its own row. Let TextView measure the
            // wrapped lines. Fallback glyphs can be taller than lineHeight.
            val height = if (lines == 2 && entry.step == null) {
                word.minimumHeight = target
                word.setPadding(word.paddingLeft, px(2), word.paddingRight, px(2))
                LinearLayout.LayoutParams.WRAP_CONTENT
            } else {
                maxOf(target, word.lineHeight * lines + px(4))
            }
            line.addView(word, LinearLayout.LayoutParams(size, height, 1f).apply {
                if (used != 0) marginStart = gap
            })
            used += size + if (used == 0) 0 else gap
        }
        return rows
    }
}
