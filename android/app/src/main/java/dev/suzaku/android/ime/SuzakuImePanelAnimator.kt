package dev.suzaku.android.ime

import android.view.View
import android.view.animation.PathInterpolator

class SuzakuImePanelAnimator(
    private val panel: View,
    private val bubble: View,
) {
    private val motionInterpolator = PathInterpolator(0.2f, 0f, 0f, 1f)

    fun sync(expanded: Boolean) {
        panel.animate().cancel()
        bubble.animate().cancel()
        // The dock uses the full drag area only when the panel is gone.
        // Give the incoming view its final bounds before its first frame.
        panel.visibility = if (expanded) View.VISIBLE else View.GONE
        bubble.visibility = if (expanded) View.GONE else View.VISIBLE
        panel.alpha = 1f
        panel.translationY = 0f
        bubble.alpha = 1f
    }

    fun expand() {
        sync(true)
        panel.alpha = 0f
        panel.translationY = 18f
        panel.animate()
            .alpha(1f)
            .translationY(0f)
            .setDuration(140L)
            .setInterpolator(motionInterpolator)
            .withLayer()
            .start()
    }

    fun collapse() {
        sync(false)
        bubble.alpha = 0.65f
        bubble.animate()
            .alpha(1f)
            .setDuration(120L)
            .setInterpolator(motionInterpolator)
            .withLayer()
            .start()
    }
}
