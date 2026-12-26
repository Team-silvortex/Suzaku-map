package dev.suzaku.android.ime

import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration

// Android splits simultaneous pointers across the keyboard's child buttons.
// A drag off one key must not disarm a different key under the other thumb.
internal class SuzakuKeyPresses<K> {
    private val held = ArrayList<K>(2)

    fun begin(key: K) {
        if (key !in held) held.add(key)
    }

    fun cancel(key: K): Boolean = held.remove(key)

    fun clear(release: (K) -> Unit) {
        held.forEach(release)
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

internal class SuzakuKeyTouch<T : Any>(
    private val owns: (View) -> Boolean,
    private val startBackspace: (View) -> Unit,
    private val finishBackspace: (View) -> Boolean,
    private val visibleChoice: () -> T?,
) : View.OnTouchListener {
    private val presses = SuzakuKeyPresses<View>()
    private var slop = 0
    private var enter: View? = null
    private var atPress: T? = null

    // Accessibility clicks have no down event. A real touch must see the
    // same answer on both edges, even when a reply races the second thumb.
    fun enterChoice(): T? = visibleChoice()?.takeIf { enter == null || it === atPress }

    private fun releaseEnter() {
        enter = null
        atPress = null
    }

    fun clear() {
        presses.clear { it.isPressed = false }
        releaseEnter()
        slop = 0
    }

    fun cancel(view: View) {
        if (enter === view) releaseEnter()
        if (presses.cancel(view)) view.isPressed = false
    }

    override fun onTouch(view: View, event: MotionEvent): Boolean {
        val action = (view.tag as? SuzakuSoftKey)?.action
        val backspace = action == SuzakuSoftKeyAction.BACKSPACE
        // Treat an event from a retired key as a cancellation of that key only.
        // Waiting for click would already let it capture Enter or replace Backspace.
        when (if (owns(view)) event.actionMasked else MotionEvent.ACTION_CANCEL) {
            MotionEvent.ACTION_DOWN -> {
                if (slop == 0) slop = ViewConfiguration.get(view.context).scaledTouchSlop
                presses.begin(view)
                if (action == SuzakuSoftKeyAction.ENTER) {
                    enter = view
                    atPress = visibleChoice()
                }
                if (backspace) startBackspace(view)
                view.isPressed = true
            }
            MotionEvent.ACTION_MOVE, MotionEvent.ACTION_UP -> {
                val up = event.actionMasked == MotionEvent.ACTION_UP
                val inside = presses.track(view, event.x, event.y, view.width, view.height, slop, up)
                if (up || !inside) {
                    val click = up && inside && view.isPressed && view.isEnabled && view.isShown
                    view.isPressed = false
                    val tap = !backspace || finishBackspace(view)
                    // Dispatch all keys in release order, including backspace. Accessibility
                    // and hardware clicks use the same Button listener directly.
                    if (click && tap) view.performClick()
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
