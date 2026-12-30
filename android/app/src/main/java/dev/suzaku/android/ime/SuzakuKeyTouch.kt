package dev.suzaku.android.ime

import android.content.Context
import android.graphics.Canvas
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.widget.Button

/** A new action in the old key's rectangle must be drawn before it
 * can be invoked. No fixed delay for a deliberate next tap. */
internal class SuzakuActionButton @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
) : Button(context, attrs) {
    var awaitingActionFrame = false

    // Stop may become Redo under a finger, or after UP but before
    // Android runs the queued click. Retire both kinds of input.
    fun changeAction() {
        cancelPendingInputEvents()
        isPressed = false
        requireContainedTap()
        awaitingActionFrame = true
        invalidate()
    }

    override fun performClick(): Boolean = !awaitingActionFrame && super.performClick()

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        awaitingActionFrame = false
    }
}

/**
 * Keep Android's ordinary click, keyboard and accessibility paths. Actions
 * that insert, approve or request content need an unbroken press inside
 * the button. A fast exit may arrive only in a batched move or on release.
 */
internal fun View.requireContainedTap(
    wordContact: ((View, Int) -> Boolean)? = null,
    actionReady: () -> Boolean = { true },
) {
    var pressedAt = -1L
    setOnTouchListener { view, event ->
        val action = event.actionMasked
        if (action == MotionEvent.ACTION_DOWN) {
            pressedAt = if (view is SuzakuActionButton && view.awaitingActionFrame) -1L else event.downTime
        }
        if (pressedAt < 0 || event.downTime < pressedAt) return@setOnTouchListener true
        if (action == MotionEvent.ACTION_CANCEL) {
            pressedAt = -1L
            wordContact?.invoke(view, action)
            return@setOnTouchListener false
        }
        fun inside(x: Float, y: Float) = x >= 0 && y >= 0 && x < view.width && y < view.height
        // A second thumb can replace this word with an inactive request
        // button. Consume the old gesture even if the view stopped handling taps.
        val cancelled = !actionReady() || event.pointerCount != 1 ||
            action == MotionEvent.ACTION_OUTSIDE || !inside(event.x, event.y) ||
            (0 until event.historySize).any { !inside(event.getHistoricalX(it), event.getHistoricalY(it)) }
        val word = wordContact?.invoke(view, if (cancelled) MotionEvent.ACTION_CANCEL else action) == true
        if (cancelled || action == MotionEvent.ACTION_UP) pressedAt = -1L
        if (cancelled || word && action == MotionEvent.ACTION_UP) {
            // A posted Android click would lose a race to the next letter.
            // End native press/long-press tracking before delivering one click.
            val choose = !cancelled && view.isPressed && view.isEnabled && view.isClickable
            val cancel = MotionEvent.obtain(event)
            try {
                cancel.action = MotionEvent.ACTION_CANCEL
                view.onTouchEvent(cancel)
            } finally {
                cancel.recycle()
            }
            if (choose && view.isAttachedToWindow && view.isShown) {
                var owner = view.parent
                while (owner is View && owner !is SuzakuKeyboardDock) owner = owner.parent
                if ((owner as? SuzakuKeyboardDock)?.collectWord(view) != true) view.performClick()
            }
            return@setOnTouchListener true
        }
        false
    }
}

// Android splits simultaneous pointers across the keyboard's child buttons.
// A drag off one key must not disarm a different key under the other thumb.
internal class SuzakuKeyPresses<K> {
    private val held = LinkedHashMap<K, Long>(3)

    fun begin(key: K, downTime: Long = 0L) {
        held[key] = downTime
    }

    fun predatesPress(key: K, downTime: Long) = downTime < (held[key] ?: 0L)

    fun cancel(key: K): Boolean = held.remove(key) != null

    fun clear(release: (K) -> Unit) {
        held.keys.forEach(release)
        held.clear()
    }

    fun track(key: K, x: Float, y: Float, width: Int, height: Int, slop: Int, up: Boolean): Boolean {
        if (key !in held) return false
        // Narrow one-handed keys must not accept a release near the next key's center.
        val margin = minOf(slop, minOf(width, height) / 6)
        val inside = width > 0 && height > 0 &&
            x >= -margin && x < width + margin && y >= -margin && y < height + margin
        if (!inside || up) held.remove(key)
        return inside
    }
}

/** A letter pressed with Shift belongs to that contact in either release
 * order. Tapping Shift on its own still goes through the keyboard state. */
internal class SuzakuShiftChord<K : Any> {
    private class Hold<K>(val key: K, val uppercase: Boolean) {
        var used = false
    }

    private var held: Hold<K>? = null
    private val letters = mutableMapOf<K, Hold<K>>()

    fun start(key: K, uppercase: Boolean) {
        held = Hold(key, uppercase)
    }

    fun join(letter: K) {
        val shift = held ?: return
        shift.used = true
        letters[letter] = shift
    }

    fun isModifier(key: K) = held?.let { it.key == key && it.used } == true

    fun applyCase(key: K, letter: String): String = when (letters[key]?.uppercase) {
        true -> letter.uppercase()
        false -> letter.lowercase()
        null -> letter
    }

    fun finish(key: K, released: Boolean) {
        letters.remove(key)
        val shift = held ?: return
        if (shift.key != key) return
        if (!released) letters.values.removeAll { it === shift }
        held = null
    }

    fun clear() {
        held = null
        letters.clear()
    }
}

internal class SuzakuKeyTouch<T : Any>(
    private val owns: (View) -> Boolean,
    private val startBackspace: (View) -> Unit,
    private val finishBackspace: (View) -> Boolean,
    private val visibleChoice: () -> T?,
    private val enterDraft: () -> String?,
    private val letterPressed: () -> Unit,
) : View.OnTouchListener {
    private val presses = SuzakuKeyPresses<View>()
    private val shift = SuzakuShiftChord<View>()
    private var slop = 0
    private var enter: View? = null
    private var atPress: T? = null
    private var draftAtPress: String? = null
    private var globe: View? = null
    private val openPicker = Runnable {
        val view = globe ?: return@Runnable
        val show = owns(view) && view.isPressed && view.isLongClickable
        cancel(view)
        if (show) view.performLongClick()
    }

    // Accessibility clicks have no down event. A real touch must see the
    // same answer on both edges, even when a reply races the second thumb.
    fun enterChoice(): T? = visibleChoice()?.takeIf { enter == null || it === atPress }

    fun clickedKey(view: View, key: SuzakuSoftKey): SuzakuSoftKey {
        val value = shift.applyCase(view, key.value)
        return if (key.value == value) key else key.copy(value = value)
    }

    private fun releaseEnter() {
        enter = null
        atPress = null
        draftAtPress = null
    }

    fun cancelEnter() {
        enter?.let(::cancel)
    }

    fun cancelEditorAction() {
        val view = enter ?: return
        // A plain line break is an edit and follows normal release order.
        if ((view.tag as? SuzakuSoftKey)?.editorAction != SuzakuEnterKey.ENTER) cancel(view)
    }

    private fun stopPicker() {
        globe?.removeCallbacks(openPicker)
        globe = null
    }

    fun clear() {
        presses.clear { it.isPressed = false }
        shift.clear()
        releaseEnter()
        stopPicker()
        slop = 0
    }

    fun cancel(view: View) {
        shift.finish(view, released = false)
        if (enter === view) releaseEnter()
        if (globe === view) stopPicker()
        if (presses.cancel(view)) view.isPressed = false
    }

    override fun onTouch(view: View, event: MotionEvent): Boolean {
        // A language or editor change can reuse the same Button. An old
        // release must neither click it nor end a newer press on that key.
        if (presses.predatesPress(view, event.downTime)) return true
        val key = view.tag as? SuzakuSoftKey
        val action = key?.action
        val backspace = action == SuzakuSoftKeyAction.BACKSPACE
        // Treat an event from a retired key as a cancellation of that key only.
        // Waiting for click would already let it capture Enter or replace Backspace.
        when (if (owns(view)) event.actionMasked else MotionEvent.ACTION_CANCEL) {
            MotionEvent.ACTION_DOWN -> {
                if (slop == 0) slop = ViewConfiguration.get(view.context).scaledTouchSlop
                presses.begin(view, event.downTime)
                if (action == SuzakuSoftKeyAction.SHIFT) shift.start(view, uppercase = !key.active)
                if (action == SuzakuSoftKeyAction.INSERT && key.value.singleOrNull()?.isLetter() == true) {
                    shift.join(view)
                    letterPressed()
                }
                if (action == SuzakuSoftKeyAction.ENTER) {
                    enter = view
                    atPress = visibleChoice()
                    draftAtPress = enterDraft()
                }
                if (action == SuzakuSoftKeyAction.SWITCH_INPUT_METHOD) {
                    stopPicker()
                    globe = view
                    view.postDelayed(openPicker, ViewConfiguration.getLongPressTimeout().toLong())
                }
                if (backspace) startBackspace(view)
                view.isPressed = true
            }
            MotionEvent.ACTION_MOVE, MotionEvent.ACTION_UP -> {
                val up = event.actionMasked == MotionEvent.ACTION_UP
                // Android may batch an excursion outside the key and the return
                // into one MOVE. Never re-arm a destructive action on return.
                val margin = if (backspace || enter === view || globe === view) 0 else slop
                for (i in 0 until event.historySize) {
                    if (!presses.track(view, event.getHistoricalX(i), event.getHistoricalY(i),
                            view.width, view.height, margin, false)) break
                }
                val inside = presses.track(view, event.x, event.y, view.width, view.height, margin, up)
                if (up || !inside) {
                    if (globe === view) stopPicker()
                    val click = up && inside && view.isPressed && view.isEnabled && view.isShown
                    view.isPressed = false
                    val tap = !backspace || finishBackspace(view)
                    // Dispatch all keys in release order, including backspace. Accessibility
                    // and hardware clicks use the same Button listener directly.
                    // Choosing a word or deleting the last letter with the other
                    // thumb must never turn "finish spelling" into the app's Send.
                    if (click && tap && !shift.isModifier(view) && (enter !== view || draftAtPress == enterDraft())) {
                        view.performClick()
                    }
                    shift.finish(view, released = click)
                    if (enter === view) releaseEnter()
                }
            }
            MotionEvent.ACTION_CANCEL, MotionEvent.ACTION_OUTSIDE, MotionEvent.ACTION_POINTER_DOWN -> {
                cancel(view)
                if (backspace) finishBackspace(view)
            }
        }
        return true
    }
}
