package dev.suzaku.android.ime

import android.annotation.SuppressLint
import android.graphics.drawable.InsetDrawable
import android.graphics.drawable.LayerDrawable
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
    visibleChoice: () -> FanSource?,
    enterDraft: () -> String?,
) {
    private lateinit var dock: SuzakuKeyboardDock
    private lateinit var container: LinearLayout
    private val resources get() = dock.resources
    private var keyRowHeight = 0
    var confirming = false
        private set
    private var hapticFeedback = false
    val bound get() = ::container.isInitialized
    val repeating get() = backspaceRepeatState.isActive

    private var lastKeyboardRows: List<List<SuzakuSoftKey>>? = null
    private val backspaceRepeatState = SuzakuKeyRepeatState()
    private var backspaceRepeatView: View? = null
    private val keyTouch = SuzakuKeyTouch(
        ::canActivate,
        ::startBackspaceRepeat, ::finishBackspaceTouch, visibleChoice, enterDraft,
        { dock.letterPressed(container.width) },
    )
    private val backspaceRepeatRunnable = object : Runnable {
        override fun run() {
            val view = backspaceRepeatView ?: return
            val active = owns(view)
            if (!view.isPressed || !active) {
                stopBackspaceRepeat(updateAutomaticShift = active)
                return
            }
            val nextDelay = backspaceRepeatState.tick() ?: return
            cancelEditorAction()
            onRepeat(view)
            if (backspaceRepeatView === view) view.postDelayed(this, nextDelay)
        }
    }
    private val softKeyClickListener = View.OnClickListener { view ->
        // Accessibility and hardware clicks can arrive without a down event.
        if (!canActivate(view)) return@OnClickListener
        val key = view.tag as? SuzakuSoftKey ?: return@OnClickListener
        // The other thumb can release before the app reports its new caret.
        when (key.action) {
            SuzakuSoftKeyAction.INSERT, SuzakuSoftKeyAction.COMMIT_LITERAL,
            SuzakuSoftKeyAction.SPACE, SuzakuSoftKeyAction.BACKSPACE -> cancelEditorAction()
            else -> Unit
        }
        onPress(view, keyTouch.clickedKey(view, key))
    }

    private fun owns(view: View) = view.isEnabled && view.isShown && view.isAttachedToWindow &&
        (view.parent as? View)?.parent === container

    private fun canActivate(view: View) = owns(view) && !(view is SuzakuActionButton && view.awaitingActionFrame)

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

    fun cancelEditorAction() {
        if (!confirming) keyTouch.cancelEditorAction()
    }

    fun expectHostDeletion() = backspaceRepeatState.expectHostDeletion()

    fun hostCaretMoved(old: Int, new: Int, priorDeletion: Boolean) {
        // The previous tap can land while the next one is down. After
        // auto-repeat begins only deletions from this hold may keep it going.
        if (priorDeletion && !backspaceRepeatState.hasRepeated) return
        if (repeating && !backspaceRepeatState.acknowledgesDeletion(old, new)) finishDraftPresses()
    }

    // A press belongs to just one draft. End it at the edit boundary,
    // even if the next render is deferred or the spelling will be reused.
    fun finishDraftPresses() {
        keyTouch.cancelEnter()
        backspaceRepeatView?.let { view ->
            keyTouch.cancel(view)
            stopBackspaceRepeat(updateAutomaticShift = owns(view))
        }
    }

    fun showDraftConfirmation(show: Boolean) {
        if (confirming == show) return
        if (!show) finishDraftPresses()
        confirming = show
        if (!bound || container.childCount == 0) return
        val row = container.getChildAt(container.childCount - 1) as LinearLayout
        val button = row.getChildAt(row.childCount - 1) as Button
        val key = button.tag as SuzakuSoftKey
        if (key.action != SuzakuSoftKeyAction.ENTER) return
        keyTouch.cancel(button)
        paintKey(button, key)
    }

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
        val row = object : LinearLayout(dock.context) {
            override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
                // Rounding each weight individually can shift the middle
                // letters several pixels left. Round the boundaries instead.
                val width = MeasureSpec.getSize(widthMeasureSpec)
                if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY && width > 0) {
                    var total = 0f
                    for (i in 0 until childCount) {
                        total += (getChildAt(i).layoutParams as LinearLayout.LayoutParams).weight
                    }
                    var used = 0f
                    var left = 0
                    for (i in 0 until childCount) {
                        val params = getChildAt(i).layoutParams as LinearLayout.LayoutParams
                        used += params.weight
                        val right = (width * used / total).roundToInt()
                        params.width = right - left
                        left = right
                    }
                }
                super.onMeasure(widthMeasureSpec, heightMeasureSpec)
            }
        }.apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            // When the editor gives the IME less than the preferred height,
            // share the shortage across rows. Otherwise Android can give the
            // last row only a fraction of a key and crop the space bar.
            layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(keyRowHeight), 1f)
        }

        keys.forEachIndexed { index, key ->
            val button = if (key.action == SuzakuSoftKeyAction.ENTER) SuzakuActionButton(dock.context) else Button(dock.context)
            bindKeyboardButton(button, key)
            if (key.action == SuzakuSoftKeyAction.INSERT && key.weight > 1f) {
                // The half-key gutter belongs to the edge letter. Only inset
                // the face and glyph, never the touch area.
                button.addOnLayoutChangeListener { _, l, _, r, _, oldL, _, oldR, _ ->
                    if (r - l != oldR - oldL) {
                        val extra = ((r - l) * (key.weight - 1f) / key.weight).roundToInt()
                        val left = if (index == 0) extra else 0
                        val right = extra - left
                        button.setPadding(left, button.paddingTop, right, button.paddingBottom)
                        button.background = cap(R.drawable.gboard_key_bg, left, right)
                    }
                }
            }
            row.addView(button)
        }

        return row
    }

    private fun cap(background: Int, left: Int = 0, right: Int = 0): InsetDrawable {
        val horizontal = dp(3)
        val vertical = dp(minOf(dock.geometry.gap, keyRowHeight - 28))
        return InsetDrawable(
            dock.context.getDrawable(background), left + horizontal / 2, vertical / 2,
            right + horizontal - horizontal / 2, vertical - vertical / 2,
        )
    }

    private fun paintKey(button: Button, key: SuzakuSoftKey) {
        val finish = key.action == SuzakuSoftKeyAction.ENTER && confirming
        if (button is SuzakuActionButton) button.awaitingActionFrame = !finish
        val caps = key.label == "⇪"
        val icon = when {
            finish -> R.drawable.ic_ime_confirm
            key.editorAction == SuzakuEnterKey.ENTER -> R.drawable.ic_ime_return
            key.action == SuzakuSoftKeyAction.BACKSPACE -> R.drawable.ic_ime_backspace
            key.action == SuzakuSoftKeyAction.SWITCH_INPUT_METHOD -> R.drawable.ic_ime_switch
            key.action == SuzakuSoftKeyAction.SHIFT ->
                if (caps) R.drawable.ic_ime_caps else R.drawable.ic_ime_shift
            else -> 0
        }
        val plain = key.action == SuzakuSoftKeyAction.INSERT || key.action == SuzakuSoftKeyAction.COMMIT_LITERAL ||
            key.action == SuzakuSoftKeyAction.SPACE
        val background = when {
            finish -> R.drawable.assistant_button
            key.active -> R.drawable.candidate_chip_selected
            plain -> R.drawable.gboard_key_bg
            else -> R.drawable.ime_control_key
        }
        val face = cap(background)
        button.background = if (icon == 0) face else {
            val size = dp(if (dock.geometry.compact) 20 else 23)
            LayerDrawable(arrayOf(face, checkNotNull(dock.context.getDrawable(icon)))).apply {
                setLayerSize(1, size, size)
                setLayerGravity(1, Gravity.CENTER)
            }
        }
        button.setTextColor(button.context.skinColor(if (plain) R.attr.skinInk else R.attr.skinStrong))
        val caption = when (key.action) {
            SuzakuSoftKeyAction.ENTER -> if (finish) R.string.confirm_spelling else when (key.editorAction) {
                SuzakuEnterKey.GO -> R.string.ime_key_go
                SuzakuEnterKey.SEARCH -> R.string.ime_key_search
                SuzakuEnterKey.SEND -> R.string.ime_key_send
                SuzakuEnterKey.NEXT -> R.string.ime_key_next
                SuzakuEnterKey.DONE -> R.string.ime_key_done
                SuzakuEnterKey.PREVIOUS -> R.string.ime_key_previous
                else -> R.string.ime_key_enter
            }
            SuzakuSoftKeyAction.SPACE -> R.string.ime_key_space
            SuzakuSoftKeyAction.SHIFT -> when {
                caps -> R.string.ime_key_caps
                key.active -> R.string.ime_key_once
                else -> R.string.ime_key_shift
            }
            SuzakuSoftKeyAction.BACKSPACE -> R.string.ime_key_backspace
            SuzakuSoftKeyAction.SWITCH_INPUT_METHOD -> R.string.globe_hint
            SuzakuSoftKeyAction.SHOW_LETTERS -> R.string.ime_key_letters
            SuzakuSoftKeyAction.SHOW_NUMBERS -> R.string.ime_key_numbers
            SuzakuSoftKeyAction.SHOW_SYMBOLS -> R.string.ime_key_symbols
            else -> 0
        }
        val description = if (caption == 0) key.accessibilityLabel else resources.getString(caption)
        button.text = when {
            icon != 0 -> ""
            key.editorAction == SuzakuEnterKey.PREVIOUS -> resources.getString(R.string.ime_key_prev)
            key.editorAction != null || key.action == SuzakuSoftKeyAction.SPACE -> description
            else -> key.label
        }
        button.contentDescription = description
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun bindKeyboardButton(button: Button, key: SuzakuSoftKey) {
        val previousKey = button.tag as? SuzakuSoftKey
        val params = button.layoutParams as? LinearLayout.LayoutParams
        if (params == null) {
            button.layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, key.weight)
        } else if (params.weight != key.weight) {
            params.weight = key.weight
            button.layoutParams = params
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
            button.setOnTouchListener(keyTouch)
        }
        if (previousKey?.action == SuzakuSoftKeyAction.INSERT && key.action == previousKey.action) {
            if (previousKey.label != key.label) {
                button.text = key.label
                button.contentDescription = key.accessibilityLabel
            }
        } else if (previousKey != key) {
            paintKey(button, key)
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
            // Leave the space-bar and editor captions at the same scale
            // even when one has much more horizontal room than the other.
            val requested = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, size, resources.displayMetrics)
            val max = if (word) minOf(requested, dp(minOf(20, keyRowHeight / 2)).toFloat()) else requested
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
                button.setOnLongClickListener { source ->
                    if (owns(source)) showPicker()
                    true
                }
            } else {
                button.setOnLongClickListener(null)
                button.isLongClickable = false
            }
        }
    }

    private fun finishBackspaceTouch(view: View): Boolean {
        if (backspaceRepeatView !== view || !backspaceRepeatState.isActive) return false
        return !stopBackspaceRepeat(updateAutomaticShift = owns(view))
    }

    fun cancelPresses(updateAutomaticShift: Boolean) {
        if (bound) dock.cancelSwipe()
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
