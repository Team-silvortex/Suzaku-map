package dev.suzaku.android.ime

import android.annotation.SuppressLint
import android.graphics.drawable.InsetDrawable
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.roundToInt

/**
 * Owns the reusable key views and their pending touches, never the draft.
 * A replacement keyboard retires the old views even when their labels match.
 */
internal class SuzakuKeyboardRows(
    private val onPress: (View, SuzakuSoftKey) -> Unit,
    private val onRepeat: (View) -> Unit,
    private val onRepeatEnd: () -> Unit,
    private val onRebuild: () -> Unit,
    private val showPicker: () -> Unit,
    visibleChoice: () -> SmartChoices?,
) {
    private lateinit var dock: SuzakuKeyboardDock
    private lateinit var container: LinearLayout
    private val resources get() = dock.resources
    private var keyRowHeight = 0
    private var hapticFeedback = false
    val bound get() = ::container.isInitialized
    val repeating get() = backspaceRepeatState.isActive

    private var lastKeyboardRows: List<List<SuzakuSoftKey>>? = null
    private val backspaceRepeatState = SuzakuKeyRepeatState()
    private var backspaceRepeatView: View? = null
    private val keyTouch = SuzakuKeyTouch(::owns, ::startBackspaceRepeat, ::finishBackspaceTouch, visibleChoice)
    private val backspaceRepeatRunnable = object : Runnable {
        override fun run() {
            val view = backspaceRepeatView ?: return
            val active = owns(view)
            if (!view.isPressed || !active) {
                stopBackspaceRepeat(updateAutomaticShift = active)
                return
            }
            val nextDelay = backspaceRepeatState.tick() ?: return
            onRepeat(view)
            if (backspaceRepeatView === view) view.postDelayed(this, nextDelay)
        }
    }
    private val softKeyClickListener = View.OnClickListener { view ->
        if (!owns(view)) return@OnClickListener
        val key = view.tag as? SuzakuSoftKey ?: return@OnClickListener
        onPress(view, key)
    }

    private fun owns(view: View) = view.isEnabled && view.isShown && view.isAttachedToWindow &&
        (view.parent as? View)?.parent === container

    private fun cancelKey(view: View) {
        if (backspaceRepeatView === view) stopBackspaceRepeat(updateAutomaticShift = false)
        keyTouch.cancel(view)
    }

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    fun bind(root: SuzakuKeyboardDock, haptics: Boolean) {
        cancelPresses(updateAutomaticShift = false)
        dock = root
        container = root.findViewById(R.id.keyboardRows)
        lastKeyboardRows = null
        hapticFeedback = haptics
    }

    fun clear() {
        cancelPresses(updateAutomaticShift = false)
        container.removeAllViews()
        lastKeyboardRows = null
    }

    fun enterChoice() = keyTouch.enterChoice()

    fun updateHaptics(enabled: Boolean) {
        hapticFeedback = enabled
        for (i in 0 until container.childCount) {
            val row = container.getChildAt(i) as LinearLayout
            for (j in 0 until row.childCount) {
                row.getChildAt(j).isHapticFeedbackEnabled = enabled
            }
        }
    }

    fun render(rows: List<List<SuzakuSoftKey>>) {
        if (rows == lastKeyboardRows) {
            return
        }

        keyRowHeight = dock.geometry.rowHeight(rows.size)
        container.suppressLayout(true)
        try {
            if (canReuseKeyboardRows(rows)) {
                rows.forEachIndexed { rowIndex, keys ->
                    val row = container.getChildAt(rowIndex) as LinearLayout
                    keys.forEachIndexed { keyIndex, key ->
                        bindKeyboardButton(row.getChildAt(keyIndex) as Button, key)
                    }
                }
            } else {
                onRebuild()
                cancelPresses(updateAutomaticShift = false)
                container.removeAllViews()
                rows.forEach { row -> container.addView(buildKeyboardRow(row)) }
            }
            lastKeyboardRows = rows
        } finally {
            container.suppressLayout(false)
            container.requestLayout()
        }
    }

    private fun canReuseKeyboardRows(rows: List<List<SuzakuSoftKey>>): Boolean {
        if (container.childCount != rows.size) {
            return false
        }
        return rows.indices.all { rowIndex ->
            val row = container.getChildAt(rowIndex) as? LinearLayout ?: return@all false
            row.childCount == rows[rowIndex].size &&
                (0 until row.childCount).all { row.getChildAt(it) is Button }
        }
    }

    private fun buildKeyboardRow(keys: List<SuzakuSoftKey>): View {
        val row = LinearLayout(dock.context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            )
        }

        keys.forEach { key ->
            row.addView(Button(dock.context).also { bindKeyboardButton(it, key) })
        }

        return row
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun bindKeyboardButton(button: Button, key: SuzakuSoftKey) {
        val previousKey = button.tag as? SuzakuSoftKey
        val params = button.layoutParams as? LinearLayout.LayoutParams
        if (params == null) {
            button.layoutParams = LinearLayout.LayoutParams(0, dp(keyRowHeight), key.weight)
        } else if (params.weight != key.weight) {
            params.weight = key.weight
            button.layoutParams = params
        }
        if (button.text.toString() != key.label) button.text = key.label
        val description = if (key.action == SuzakuSoftKeyAction.SWITCH_INPUT_METHOD)
            resources.getString(R.string.globe_hint) else key.accessibilityLabel
        if (button.contentDescription != description) {
            button.contentDescription = description
        }
        // Preserve a second thumb's letter across one-shot shift, never across a new action.
        if (previousKey != null &&
            (previousKey.action != key.action || previousKey.weight != key.weight ||
                !previousKey.value.equals(key.value, ignoreCase = true))
        ) {
            cancelKey(button)
        }
        button.tag = key
        if (previousKey == null) {
            // Single-line scrolling gives auto-size an unbounded width.
            button.maxLines = 1
            button.setHorizontallyScrolling(false)
            button.stateListAnimator = null
            button.elevation = 0f
            button.minWidth = 0
            button.isAllCaps = false
            button.minHeight = 0
            button.isHapticFeedbackEnabled = hapticFeedback
            button.setOnClickListener(softKeyClickListener)
        }
        if (previousKey == null || previousKey.active != key.active) {
            // Let adjacent hit targets meet. Only the painted key cap is inset.
            val background = if (key.active) R.drawable.candidate_chip_selected else R.drawable.gboard_key_bg
            val horizontal = dp(3)
            val vertical = dp(minOf(dock.geometry.gap, keyRowHeight - 28))
            button.background = InsetDrawable(
                button.context.getDrawable(background), horizontal / 2, vertical / 2,
                horizontal - horizontal / 2, vertical - vertical / 2,
            )
            button.setTextColor(button.context.skinColor(if (key.active) R.attr.skinStrong else R.attr.skinInk))
        }
        if (previousKey == null || previousKey.action != key.action ||
            previousKey.active != key.active || previousKey.label.length != key.label.length
        ) {
            // On a short fifth row a large system font can put the tail
            // of g or y over the cap border. Fit the glyph, never the hit
            // target. Ordinary single letters still use a fixed size.
            val size = when (key.action) {
                SuzakuSoftKeyAction.INSERT, SuzakuSoftKeyAction.COMMIT_LITERAL -> 19f
                SuzakuSoftKeyAction.SHIFT, SuzakuSoftKeyAction.BACKSPACE -> 18f
                else -> 14f
            }
            val word = key.label.codePointCount(0, key.label.length) > 1
            val max = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, size, resources.displayMetrics)
            if (word || max * 1.4f > dp(keyRowHeight - dock.geometry.gap)) {
                val inset = if (word) dp(4) else 0
                val vertical = if (word) 0 else dp(2)
                button.setPadding(inset, vertical, inset, vertical)
                button.setAutoSizeTextTypeUniformWithConfiguration(dp(10), max.roundToInt().coerceAtLeast(dp(10) + 1),
                    1, TypedValue.COMPLEX_UNIT_PX)
            } else {
                if (button.autoSizeTextType != TextView.AUTO_SIZE_TEXT_TYPE_NONE) {
                    button.setAutoSizeTextTypeWithDefaults(TextView.AUTO_SIZE_TEXT_TYPE_NONE)
                }
                button.setPadding(0, 0, 0, 0)
                button.textSize = size
            }
        }
        if (previousKey?.action != key.action) {
            if (key.action == SuzakuSoftKeyAction.SWITCH_INPUT_METHOD) {
                button.setOnTouchListener(null)
                button.setOnLongClickListener { source ->
                    if (owns(source)) showPicker()
                    true
                }
            } else {
                button.setOnLongClickListener(null)
                button.isLongClickable = false
                button.setOnTouchListener(keyTouch)
            }
        }
    }

    private fun finishBackspaceTouch(view: View): Boolean {
        if (backspaceRepeatView !== view || !backspaceRepeatState.isActive) return false
        return !stopBackspaceRepeat(updateAutomaticShift = owns(view))
    }

    fun cancelPresses(updateAutomaticShift: Boolean) {
        keyTouch.clear()
        stopBackspaceRepeat(updateAutomaticShift)
    }

    private fun startBackspaceRepeat(view: View) {
        stopBackspaceRepeat(updateAutomaticShift = false)
        backspaceRepeatView = view
        view.postDelayed(backspaceRepeatRunnable, backspaceRepeatState.begin())
    }

    private fun stopBackspaceRepeat(updateAutomaticShift: Boolean = true): Boolean {
        backspaceRepeatView?.isPressed = false
        backspaceRepeatView?.removeCallbacks(backspaceRepeatRunnable)
        backspaceRepeatView = null
        val repeated = backspaceRepeatState.finish()
        if (repeated && updateAutomaticShift) {
            onRepeatEnd()
        }
        return repeated
    }
}
